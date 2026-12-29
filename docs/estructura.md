# kernel-net — estructura

Referencia de organización del crate `kernel-net` (repositorio `repos/net`).
`repos/net` expone la pila IPv4 neutral y sus módulos; la integración de
servicios y la NIC viven en `repos/services/src/` y la uAPI Linux en
`repos/abi-linux/src/dispatch/net/`.

## Árbol

```text
repos/net/
├── Cargo.toml            # crate no_std; deps kavrion-abi y kernel-core
├── LICENSE
├── NOTICE
├── README.md             # índice de documentación
├── rust-toolchain.toml   # toolchain del workspace (1.100.0)
├── src/
│   ├── lib.rs            # módulos, docs de crate y reexports neutros
│   ├── addr.rs           # Ipv4Addr, MacAddr
│   ├── checksum.rs       # RFC 1071
│   ├── ethernet.rs       # cabecera Ethernet II
│   ├── arp.rs            # paquete ARP y ArpCache
│   ├── ipv4.rs           # cabecera IPv4, IPPROTO IANA y detección de fragmentos
│   ├── icmp.rs           # cabecera ICMP echo, checksum y helpers de ping socket
│   ├── udp.rs            # cabecera UDP
│   ├── tcp.rs            # cabecera TCP y máquina de estados
│   ├── dhcp.rs           # códec BOOTP/DHCP y máquina de estados del cliente
│   ├── stack.rs          # NetStack: ARP, IPv4, ICMP, loopback, UDP y demux TCP
│   ├── stack/
│   │   ├── icmp.rs       # tabla de sockets ICMP ping/raw, entrega y colas acotadas
│   │   ├── tcp.rs        # estado por conexión, demux, handshake, cierre y errores
│   │   └── tcp/
│   │       ├── segment.rs # constructores, MSS/window scale, checksum y secuencias
│   │       ├── server.rs  # listeners, SYN_RECV, SYN|ACK, backlogs y handles
│   │       ├── icmp_error.rs # ICMP unreachable/time exceeded a TCP/UDP
│   │       └── state/     # mod.rs (conexión), receive.rs (OOO), send.rs (RTO/cwnd/keepalive)
│   ├── socket.rs         # trait Socket, ShutdownHow y SocketTable
│   ├── netdev.rs         # trait NetDevice y flags
│   ├── loopback.rs       # LoopbackDevice
│   ├── unix.rs           # sockets locales: registro, canales, colas, credenciales
│   ├── unix/
│   │   ├── groups_tests.rs # tests de grupos suplementarios del peer
│   │   └── seqpacket.rs  # canal secuencial de mensajes acotado y sus tests
│   ├── network.rs        # fachada pública neutral de inventario de red (model)
│   ├── network/
│   │   └── model.rs      # tipos neutrales: familias, flags con bits internos, links, direcciones, rutas y vecinos
│   ├── netlink.rs        # transporte neutral de mensajes (MessageSocket/Protocol/Option y alias Netlink*)
│   └── netlink/
│       ├── hooks.rs      # set_request_handler/set_bind_hook/set_group_validator
│       ├── socket.rs     # registro, bind, envío/recepción, multicast, opciones
│       ├── queue.rs      # cola acotada de datagramas con peek y metadatos
│       ├── options.rs    # opciones booleanas neutrales compartidas
│       ├── route.rs      # estado neutral de rutas, provider y reexports del modelo network/
│       └── route/
│           ├── inventory.rs  # hooks neutrales de broadcast, snapshot y provider
│           └── apply.rs      # estado global, provider y mutaciones con broadcast
├── tests/
│   ├── support/
│   │   └── mod.rs        # NetDevice fake y helpers de frames
│   ├── stack.rs          # ARP, ICMP, UDP y API de NetStack
│   ├── stack_icmp.rs     # sockets ICMP ping/raw, loopback y filtrado
│   ├── stack_ipv4.rs     # IPv4, checksum, gateway y broadcast
│   ├── tcp_stack.rs      # handshake, datos, FIN/RST y checksum TCP
│   ├── tcp_stream.rs     # flujo > 64 KiB, ventana dinámica y ACK de actualización
│   ├── tcp_server.rs     # listen/accept, SYN_RECV, datos, FIN/RST y backlog
│   ├── tcp_reliable.rs   # retransmisión, OOO, ventanas, cierre, RST, keepalive, ICMP
│   └── dhcp.rs           # códec, opciones, estados y renovación/rebinding
└── docs/
    ├── README.md         # índice y estado
    ├── 01-proposito.md ... 06-licencia-y-referencias.md  # páginas del README raíz
    ├── tecnica.md        # índice de la documentación técnica
    ├── tecnica/
    │   ├── 01-arquitectura-formatos.md
    │   ├── 02-ethernet-arp-ipv4.md
    │   ├── 03-udp-tcp.md
    │   ├── 04-stack-dhcp.md
    │   ├── 05-sockets-netdev-netlink.md
    │   └── 06-tests-limites-seguridad.md
    └── estructura.md     # este documento
```

No hay `benches/` ni `examples/`. Los tests unitarios viven en cada módulo con
`#[cfg(test)] mod tests`; los de integración de la pila comparten
`tests/support/mod.rs` como `NetDevice` fake, mientras `tests/dhcp.rs` usa
helpers propios y no necesita red.

## Responsabilidad de cada archivo

| Archivo | Responsabilidad |
|---|---|
| `Cargo.toml` | Paquete, edición 2024, `rust-version = 1.100`; dependencias `kavrion-abi` (contrato neutral) y `kernel-core` |
| `src/lib.rs` | `#![cfg_attr(not(test), no_std)]`, `#![forbid(unsafe_code)]`, `extern crate alloc`, declaración de módulos y reexports. Sin lógica |
| `src/addr.rs` | Direcciones IPv4 y MAC: parseo, formato, clasificación y conversión |
| `src/checksum.rs` | Checksum de Internet y plegado de acarreos |
| `src/ethernet.rs` | Cabecera Ethernet II, EtherTypes, parse/build |
| `src/arp.rs` | Paquete ARP Ethernet/IPv4 y caché acotada con timeout |
| `src/ipv4.rs` | Cabecera IPv4, longitudes, checksum y flag de fragmento |
| `src/icmp.rs` | Cabecera ICMP echo (`IcmpHeader`), `build_echo`, `refresh_checksum` y `prepare_ping_message` |
| `src/udp.rs` | Cabecera UDP de 8 bytes y validación de longitud |
| `src/tcp.rs` | Cabecera TCP, estados/eventos y `TcpConnection` |
| `src/dhcp.rs` | Cabecera BOOTP/DHCP, opciones (incl. 58/59), builders DISCOVER/REQUEST/RENEW/REBIND, estados Bound/Renewing/Rebinding y timers |
| `src/stack.rs` | `NetStack<D>`: configuración mutable, reloj real/`poll_at`, ARP con reintentos, entrega local, despacho ICMP/UDP/TCP, temporizadores, contadores y snapshot |
| `src/stack/icmp.rs` | `IcmpKind`, tabla `IcmpSockets`, bind de id/IP, envío ping/raw, recepción con cabecera IP o sin ella, colas de 16 mensajes/64 KiB y `handle_icmp` |
| `src/stack/tcp.rs` | API TCP de `NetStack` (`tcp_alloc`/`bind`/`connect`/`send`/`recv`/`peek`/`close`, opciones/errores), demux, handshake, `TIME_WAIT`, transmisión/reintentos, flush de ventana y despacho |
| `src/stack/tcp/state/mod.rs` | `TcpConnectionState`: campos, `prepare_active/passive`, ingestión con OOO, FIN, error/timeout, `TIME_WAIT` |
| `src/stack/tcp/state/receive.rs` | Cola RX acotada con reserva OOO, ventana anunciada y drenaje |
| `src/stack/tcp/state/send.rs` | Cola de envío/retransmisión, RTT/RTO, congestión, ventana del peer, keepalive |
| `src/stack/tcp/segment.rs` | Constructores de segmento, opciones MSS/window scale, checksum con pseudo-cabecera y comparación de secuencias |
| `src/stack/tcp/icmp_error.rs` | Errores ICMP type 3/11 entregados a conexiones TCP y sockets UDP |
| `src/stack/tcp/server.rs` | `TcpListener`, `SYN_RECEIVED`, opciones de `SYN|ACK`, retransmisión, colas de pendientes/aceptadas y handles efímeros |
| `src/socket.rs` | Trait `Socket`, `SocketAddr` y tabla de descriptores |
| `src/netdev.rs` | Trait `NetDevice` y `NetdevFlags` |
| `src/loopback.rs` | Implementación en memoria de `NetDevice` |
| `src/unix.rs` | Sockets locales stream/datagram/seqpacket: registro global `Weak` de pathname/abstract, canales y colas acotadas, `listen`/`accept`, `send_to` con origen, `PeerCredentials`/derechos opacos por mensaje (`*_with_creds_rights`), metadatos de recepción (`recv_with_metadata`), `peer_creds` y grupos suplementarios del peer, `ShutdownHow` neutral, `remove_registered_path` y `rename_registered_path`. Sin `SOCKADDR_UN_LEN`, `encode_addr` ni `set_unix_addr_encoder`; el codec Linux `sockaddr_un` y el codec de direcciones pendientes (`pending_address_writer`) viven en `repos/abi-linux/src/dispatch/net.rs`, y el hook neutral `set_pending_address_writer`/`PendingPeerAddress` en `services/process/pending/complete.rs`. |
| `src/network.rs`, `src/network/model.rs` | Modelo neutral público de enlaces, direcciones, rutas y vecinos (`LinkFlags`/`NetdevFlags` con bits internos propios, `OperState`, `DeviceType`, `IpFamily`, `RouteScope`, `RouteProtocol`, `RouteKind`, `RouteTable`, `RouteFlags`, `NeighborState`, `Route*`, `RouteProvider`) y adaptador de provider. Sin wire ni `convert.rs`; la API pública de `kernel_net` no expone constantes numéricas Linux. |
| `src/unix/groups_tests.rs` | Tests host de grupos suplementarios propagados por `socketpair`/stream/seqpacket y peer desconocido/datagram. |
| `src/unix/seqpacket.rs` | Canal `SOCK_SEQPACKET`: colas de mensajes por dirección (128 mensajes/64 KiB), límite de mensaje, truncado, backpressure, `shutdown`/cierre, readiness y tests unitarios del canal y de la API `UnixSocket`. |
| `src/netlink.rs` | Transporte neutral de mensajes (`MessageSocket`/`MessageProtocol`/`MessageSocketType`/`MessageOption`, alias `NetlinkProtocol`/`NetlinkSocketType`/`NetlinkOption`), bind/autobind, colas acotadas, multicast, hooks (`set_request_handler`/`set_bind_hook`/`set_group_validator`) y reexports. Los números Linux (`AF_NETLINK`, `NETLINK_*`, `SOL_NETLINK`, `sockaddr_nl`, `RTM_*`, `IFF_*`, `NLM_F_*`, `NLMSG_*`, wire rtnetlink/genetlink/uevent y   `linux_errno`) viven en `repos/abi-linux/src/dispatch/net/`; el adaptador traduce. |
| `src/netlink/socket.rs` | `MessageSocket`: registro global por protocolo/pid, bind/autobind, envío usuario-usuario, colas, recepción con metadatos/credenciales, membresía/grupos, opciones neutrales y despacho por hooks instalados por la personalidad. |
| `src/netlink/queue.rs` | Cola acotada (`MAX_QUEUED_MESSAGES`/`MAX_QUEUED_BYTES`) de datagramas con metadatos de origen/grupo/credenciales, `push`/`pop`/`peek` y contador de overflow. |
| `src/netlink/options.rs` | `MessageOptions`/`MessageOption` (alias `NetlinkOption`): almacenamiento y validación de opciones booleanas neutrales (`SourceInfo`, `BroadcastErrors`, `SuppressOverflow`, `CrossNamespace`, `CompactAck`, `ExtendedAck`, `StrictCheck`). |
| `src/netlink/hooks.rs` | Contratos de hook `KernelRequestHandler`, `SocketBindHook`, `set_request_handler`, `set_bind_hook`, `set_group_validator`, `notify_bound`. |
| `src/netlink/route.rs` | Estado neutral de rutas y reexports del inventario/modelo `network/`: provider, mutaciones y helpers de broadcast; sin tablas numéricas ni wire. `repos/abi-linux/src/dispatch/net/netlink/route/**` aporta el codec/wire, los handlers Linux y la traducción en `route/linux.rs`. |
| `src/netlink/route/inventory.rs` | Hooks neutrales de broadcast (`RouteBroadcastHooks`, `set_route_broadcast_hooks`), provider neutro y snapshot de enlaces/direcciones/rutas/vecinos. |
| `src/netlink/route/apply.rs` | Estado global neutral, provider y mutaciones con broadcast a los hooks instalados. |

| `tests/support/mod.rs` | `NetDevice` fake con cola de envío/recepción y constructores de frames |
| `tests/stack.rs` | Integración de ARP, ICMP, UDP y API pública de `NetStack` |
| `tests/stack_ipv4.rs` | Integración de IPv4, checksums, gateway y broadcast |
| `tests/tcp_stack.rs` | Integración del cliente TCP: handshake, datos, MSS, FIN/RST y checksum |
| `tests/tcp_stream.rs` | Integración de recepción >64 KiB: llena la cola, comprueba ventana 0, bytes fuera de ventana sin ACK, actualización de ventana al drenar, `tcp_peek` sin consumir y datos en `FinWait1` |
| `tests/tcp_server.rs` | Integración del servidor TCP: listen/accept, SYN_RECV, datos, FIN/RST, backlog y handles |
| `tests/tcp_reliable.rs` | Retransmisión SYN/datos/FIN, RTO/backoff/timeout, ventana del peer/cero, OOO, `TIME_WAIT`, `RST`, keepalive, ICMP unreachable, window scale y fast retransmit |
| `tests/dhcp.rs` | Integración del códec/estado DHCP: opciones, cotas, OFFER/REQUEST/ACK/NAK, renew/rebind y timers |
| `README.md` | Índice del repositorio y enlaces a `docs/` |
| `docs/README.md` | Índice y estado |
| `docs/tecnica.md` | Índice de la documentación técnica: tabla de páginas y regla de lectura |
| `docs/tecnica/` | Páginas por tema: arquitectura/formatos, Ethernet/ARP/IPv4, UDP/TCP, pila/DHCP, sockets/netdevice/netlink y tests/límites/seguridad |
| `docs/estructura.md` | Este mapa |

## Mapa de módulos

```text
lib
├── addr          -> kernel-core (errores)
├── checksum      -> (sin dependencias internas)
├── ethernet      -> addr
├── arp           -> addr
├── ipv4          -> addr, checksum
├── udp           -> kernel-core (errores)
├── tcp           -> kernel-core (errores)
├── dhcp          -> addr, kernel-core (errores)
├── stack         -> addr, arp, checksum, ethernet, ipv4, netdev, udp, stack/tcp
├── stack/tcp     -> addr, ipv4, netdev, tcp, stack/tcp/{segment,server}
├── stack/tcp/segment -> addr, checksum, ipv4, tcp
├── stack/tcp/server  -> addr, ipv4, netdev, tcp, stack/tcp/segment, stack
├── socket        -> addr, kernel-core
├── netdev        -> addr, kernel-core
├── loopback      -> netdev, addr, kernel-core (SpinLock)
├── unix          -> kavrion-abi (PeerCredentials), kernel-core (SpinLock)
├── unix/seqpacket -> unix (UnixRights), kavrion-abi (PeerCredentials), kernel-core (SpinLock)
├── netlink       -> kavrion-abi (PeerCredentials), kernel-core (SpinLock)
└── netlink/route -> netlink/socket, kernel-core, addr
```

Regla: sin ciclos. `addr` y `checksum` son la base; `socket`/`netdev`/`loopback`
no deben importar `stack`/`tcp`/`udp` para evitar acoplar transporte y
descriptor. `stack` es la única pieza que conoce todos los protocolos y el
`NetDevice`.

## Dónde añadir código nuevo

### Un protocolo nuevo (IGMP, ...)

1. Crea `src/<protocolo>.rs` con el parser/builder puro y sus errores.
2. Si solo es formato, no necesita tocar `ipv4.rs`; para despacharlo desde la
   pila, añade la rama en `NetStack::handle_ipv4` y una función `handle_*` en
   `stack.rs` (o un submódulo `stack/<protocolo>.rs` si crece). La pila ya
   existe y despacha ICMP, UDP y TCP; no crees otro `NetStack`.
3. Declara el módulo y reexporta solo los tipos públicos en `lib.rs`.
4. Añade tests de host: caso válido, truncado, longitud inválida, checksum (si
   aplica) y roundtrip; para el despacho, un test de integración en `tests/`.
5. No añadas hardware ni syscalls: el protocolo recibe bytes y devuelve bytes o
   un evento.

### Un socket de transporte nuevo o un cambio en UDP/TCP

1. El formato de cabecera vive en `udp.rs`/`tcp.rs`; el estado de la pila, en
   `stack.rs` (UDP) o `stack/tcp.rs` (TCP).
2. La API pública de la pila se expone como `udp_*`/`tcp_*` y se reexporta en
   `lib.rs` solo si es estable.
3. El bloqueo, las wait queues, `FdObject::Socket` y las syscalls pertenecen a
   `repos/services/src/net/` y a la capa ABI, no a este crate. Aquí solo se
   expone la interfaz no bloqueante y las consultas de readiness
   (`udp_readable`, `tcp_readable`, `tcp_writable`).
4. Los tests unitarios cubren el formato y la máquina de estados; los de
   integración, `tests/tcp_stack.rs` y `tests/stack.rs`, usan el `NetDevice`
   fake.

### Un cliente de configuración nuevo (DHCP, ...)

- Mantén el códec y la máquina de estados puros en `src/<protocolo>.rs`:
  reciben bytes, devuelven eventos o bytes, y no abren sockets ni tocan
  `NetConfig`.
- Los temporizadores, la retransmisión y la aplicación de la configuración al
  arranque van en `repos/services/src/net/dhcp_runtime.rs`; este crate solo
  expone estados y leases.
- Tests de host en `tests/<protocolo>.rs`: roundtrip, opciones, paquetes
  truncados/corruptos y todas las transiciones válidas e inválidas.

### Un `NetDevice` nuevo

- La implementación real (virtio-net, e1000e, loopback) se compone en
  `repos/services/src/`, que implementa el trait de este crate.
  `repos/services/src/virtio_net.rs` y `repos/services/src/e1000e.rs` son los
  ejemplos actuales (el controlador genérico de e1000e está en
  `repos/drivers/src/e1000e/`); aquí solo se define el contrato y un fake de
  test.
- Si el trait necesita un método nuevo, añádelo con implementación por defecto
  (`NotSupported`) para no romper implementaciones existentes.
- Un driver de red no debe importar `stack`: la pila recibe el `NetDevice` por
  `Arc`.

### Una familia netlink

`netlink.rs` es el transporte neutral de mensajes (`MessageSocket`/
`MessageProtocol`/`MessageOption`, alias `Netlink*`); `netlink/socket.rs`
concentra el registro global de puertos ligados, bind y el despacho
unicast/multicast; `queue.rs` y `options.rs` aislan la cola acotada y las
opciones booleanas; `hooks.rs` define `set_request_handler`/`set_bind_hook`/
`set_group_validator`. La semántica Linux de `KOBJECT_UEVENT`, `ROUTE` y
`GENERIC` (cabeceras, `sockaddr_nl`, constantes `NETLINK_*`/`RTM_*`/`IFF_*`,
wire, handlers y `linux_errno`) vive en
`repos/abi-linux/src/dispatch/net/netlink/**` y se instala mediante hooks. Los
modelos neutrales de inventario (`RouteProvider`, `RouteSnapshot`,
`RouteLink`/`Addr`/`Entry`/`Neighbor`) viven en `src/network/` y
`netlink/route/{inventory,apply}.rs` sobre los tipos de `network/model.rs`;
`netlink/route.rs` solo mantiene el estado neutral, el provider y los helpers
de broadcast (sin tablas numéricas ni wire). La traducción Linux de constantes,
wire y handlers está en `abi-linux/src/dispatch/net/netlink/route/linux.rs` y
los codecs de ruta; `services/src/net/route.rs` convierte semánticamente.
`kernel-net` no expone constantes Linux en su API pública.
- Mantén el parseo de cabeceras/atributos neutral en el módulo común y las
  particularidades de protocolo en el adaptador ABI.
- El único estado global es el registro de sockets ligados; toda alta tiene su
  baja en `Drop` y las entradas muertas se podan en cada operación.

### Un checksum nuevo

- La suma con pseudo-cabecera reutilizable vive en `checksum.rs`; el checksum
  específico de UDP/TCP, en `stack.rs`/`stack/tcp.rs`.

## Dónde van los tests

- **Unitarios**: en cada archivo, `#[cfg(test)] mod tests` (82 tests; los tests
  de netlink Linux/rtnetlink se movieron a `repos/abi-linux/src/dispatch/net/`;
  incluye `network/model.rs`: 2).
- **Integración de la pila**: en `tests/` (`stack.rs`, `stack_icmp.rs`,
  `stack_ipv4.rs`, `tcp_stack.rs`, `tcp_stream.rs`, `tcp_server.rs`,
  `tcp_reliable.rs`) con `tests/support/mod.rs` como `NetDevice` fake, más
  `tests/dhcp.rs` sin red (86 tests; 82 unitarios + 86 de integración = 168 en
  total; los tests de netlink Linux/rtnetlink se movieron a
  `repos/abi-linux/src/dispatch/net/netlink/`).
  No requieren red real.
- **Fuzzing de parsers**: en la infraestructura de tests del workspace, no como
  código de producción en `src/`.
- Los tests pueden usar `unwrap()`/`expect()`; el código no-test no.
- Temporizadores TCP/ARP se dirigen con `poll()` (reloj real en kernel) o
  `poll_at(now_ms)`/`advance_time_ms()` en tests host.

## Qué no debe entrar

- Drivers, MMIO, PCI, DMA, interrupciones o acceso a hardware:
  `repos/services/src/` (adaptadores/drivers reales) o `repos/drivers`
  (contratos).
- Números de syscall, tablas de errno de Linux o estructuras ABI de usuario:
  la capa ABI (`kavrion-abi` neutral y `repos/abi-linux` para Linux).
- Procesos, scheduler, señales, wait queues o bloqueo: `repos/services`.
- Aplicación de DHCP al arranque, sockets/temporizadores DHCP, DNS, TLS,
  herramientas de red o captura de paquetes: `repos/services`/userland. El códec y la
  máquina de estados del cliente DHCP sí viven aquí porque son lógica pura.
- Crates externos (`smoltcp`, `pnet`, etc.) o `unsafe`.
- Estado global mutable o tablas de sockets globales sin dueño.
- Copias de cabeceras Linux completas que no se usen.

## Límites y convenciones

- Límite blando de 600 líneas y duro de 800. Al superarlo, divide por
  responsabilidad (`stack/`, `udp/`, `tcp/`, `netlink/`) con `mod.rs` que solo
  declare y reexporte.
- `stack.rs` ronda 745 líneas (bajo el duro de 800), `stack/icmp.rs` 345,
  `stack/tcp.rs` 790, `stack/tcp/server.rs` 404, `stack/tcp/segment.rs` 205,
  `stack/tcp/state/{mod,receive,send}.rs` 349/172/611,
  `stack/tcp/icmp_error.rs` 62, `dhcp.rs` ~740, `icmp.rs` 185,
  `netlink/socket.rs` 552, `netlink.rs` 397 y el resto de netlink por debajo
  del límite blando; los archivos nuevos de estado TCP quedan separados por
  responsabilidad (envío/recepción/conexión).
- `#[repr(C)]` para cabeceras ABI; tests de `size_of`/`offset_of` cuando
  aplique.
- Big-endian en los campos de red; netlink es little-endian.
- Errores tipados; sin `unwrap`/`expect`/`todo!`/`unimplemented!` fuera de
  tests.
- Documentación en español; identificadores y comentarios técnicos en inglés.
