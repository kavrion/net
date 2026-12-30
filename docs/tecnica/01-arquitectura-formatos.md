# Arquitectura y formatos base

Parte de la [documentación técnica](../tecnica.md) de kernel-net.

## 1. Arquitectura

La capa de red se divide en dos niveles: los módulos de formato y la pila que
los conecta sobre un `NetDevice`.

```text
repos/services/src/net.rs (reexportado como kernel::net) y
repos/abi-linux/src/dispatch/net.rs (syscalls Linux, fd y proceso)
  └── pila global, UdpSocket/TcpSocket/IcmpSocket, Pending::NetRead
        └── NetStack<Nic>  (pila neutral en repos/net/src/stack.rs; Nic = VirtioNet o E1000eNet)
              ├── IPv4 + ICMP echo + UDP + TCP activo/pasivo
              ├── ARP + Ethernet
              └── NetDevice  (repos/services/src/virtio_net.rs,
                               repos/services/src/e1000e.rs,
                               loopback en este crate)

módulos independientes: addr, checksum, ethernet, arp, ipv4, udp, tcp,
dhcp (códec/estado puro), socket (SocketTable), netdev, loopback, unix
(AF_UNIX), netlink (transporte neutral + registro)
```

`NetStack<D>` es el pipeline real de este repositorio (`repos/net`): recibe
frames de `D::recv` en `poll`, los clasifica por Ethernet/IPv4 y los entrega a
ICMP, UDP o TCP (activo o pasivo); en transmisión construye ARP/IPv4/UDP/TCP y
llama a `D::send`. No conoce procesos, scheduler ni syscalls: el bloqueo y la
traducción a `poll` viven en `repos/services/src/net.rs` y en la capa ABI. El
cliente DHCP no está conectado al pipeline: es lógica pura que el llamador
alimenta con payloads UDP.

`SocketTable` no participa en `NetStack`: sigue siendo una tabla de descriptores
independiente para experimentos y tests. La integración con descriptores Linux
la hace `repos/services/src/net.rs` con sus propios puertos UDP/TCP y
`FdObject::Socket`; las syscalls están en `repos/abi-linux/src/dispatch/net.rs`.

## 2. Módulos

| Módulo | Contenido |
|---|---|
| `addr` | `Ipv4Addr`, `MacAddr`, parseo estricto, `Display` y clasificación |
| `checksum` | Checksum de Internet RFC 1071 |
| `ethernet` | Cabecera Ethernet II de 14 bytes y EtherTypes |
| `arp` | Paquete ARP Ethernet/IPv4 y caché con expiración |
| `ipv4` | Cabecera IPv4, longitudes, checksum y detección de fragmentos |
| `udp` | Cabecera UDP de 8 bytes |
| `tcp` | Cabecera TCP, estados y eventos |
| `dhcp` | Cabecera BOOTP/DHCP, opciones, tipos y máquina de estados del cliente |
| `stack` | Pila IPv4/ARP/ICMP/UDP/TCP (activo y pasivo) sobre `NetDevice` |
| `stack/tcp` | Estado por conexión, demultiplexado, handshake y cierre TCP |
| `stack/tcp/segment` | Constructores de segmento, MSS, checksum y secuencias |
| `stack/tcp/server` | Listeners, `SYN_RECEIVED`, backlogs y handles aceptados |
| `socket` | Trait `Socket`, direcciones y tabla de descriptores |
| `netdev` | Trait `NetDevice` y flags neutrales (`NetdevFlags` con bits internos propios, sin valores Linux); la traducción a `IFF_*` Linux vive en `abi-linux` |
| `network` | API pública neutral de inventario (`IpFamily`, `LinkFlags`/`NetdevFlags` con bits internos, `RouteFlags`/`NeighborState` semánticos, `RouteTable`, `OperState`, `DeviceType`, `Route*`, `RouteProvider`) y `network/model.rs`; el estado de rutas y el provider viven en `netlink/route.rs` + `route/{apply,inventory}.rs`, y la traducción Linux en `repos/abi-linux/src/dispatch/net/netlink/route/linux.rs`. |
| `loopback` | Interfaz `lo` en memoria |
| `unix` | `UnixAddr` pathname/abstract neutral, registro, sockets stream/datagram/seqpacket y credenciales/derechos por segmento o mensaje; sin layout `sockaddr_un` (codec Linux y direcciones pendientes en `abi-linux/src/dispatch/net.rs`) |
| `unix/seqpacket` | Canal bidireccional acotado de mensajes para `SOCK_SEQPACKET`: límites, truncado, backpressure, shutdown/cierre y readiness |
| `netlink` | Transporte neutral de mensajes (`MessageSocket`/`MessageProtocol`/`MessageOption`, cola/registro, bind/membresía, envío unicast/multicast, hooks) y estado neutral de rutas (`netlink/route.rs` + `route/{apply,inventory}.rs`); la uAPI Linux (`nlmsghdr`/`nlattr`/`sockaddr_nl`/`SOL_NETLINK`/`KOBJECT_UEVENT`/`ROUTE`/`GENERIC`), tablas wire y `route/linux.rs` viven en `repos/abi-linux/src/dispatch/net/`. |

`lib.rs` solo declara módulos y reexporta la API pública; no contiene lógica.

## 3. Direcciones

`Ipv4Addr` es `repr(transparent)` sobre `[u8; 4]` en orden de red.
`parse` acepta exactamente cuatro componentes decimales de 1 a 3 dígitos y rango
0..=255; `"1.2.3"`, `"1.2.3.4.5"`, `"256.1.1.1"` y caracteres no numéricos se
rechazan con `InvalidArgument`. `to_u32`/`from_u32` usan big-endian.

`MacAddr` es `repr(transparent)` sobre `[u8; 6]`. `parse` exige exactamente
`xx:xx:xx:xx:xx:xx` o `xx-xx-...` con separador consistente y hexadecimal de
dos dígitos. `Display` siempre usa minúsculas y `:`. `is_unicast` mira el bit
menos significativo del primer octeto e `is_local` el bit U/L.

## 4. Checksum

`internet_checksum` suma palabras de 16 bits en big-endian, pliega acarreos y
devuelve el complemento a uno. `verify_checksum` comprueba que el resultado
sobre datos que ya incluyen el campo checksum sea 0. Las longitudes impares se
rellenan con un byte cero. Vector de referencia: cabecera IPv4
`4500 0073 ...` sin checksum produce `0xb861`.

`carry_fold` pliega un acumulador de 32 bits. Se reutiliza en las sumas con
pseudo-cabecera de UDP (validación) y TCP (envío y recepción).
