# kernel-net — red de kernel

Pila IPv4 mínima y ladrillos de red del kernel: direcciones, checksum,
Ethernet/ARP/IPv4/UDP/TCP, ICMP echo y sockets ICMP (`SOCK_DGRAM` ping y
`SOCK_RAW`), caché ARP, máquina de estados TCP fiable (retransmisión/RTO, OOO, ventanas,
keepalive, `TIME_WAIT`), sockets, netdevice, loopback, netlink y un cliente
DHCP con renovación/rebinding. `NetStack<D>` los
conecta sobre un `NetDevice`; la pila no depende del scheduler ni de hardware.
Este repositorio (`repos/net`, paquete `kernel-net`) expone la pila neutral y
sus módulos; la integración global, los wrappers de descriptor y las NIC viven
en `repos/services/src/` (`net.rs`, `virtio_net.rs`, `e1000e.rs`), y la uAPI
Linux en `repos/abi-linux/src/dispatch/net/`.

Estado (2026-12-29): parsers y cabeceras, checksum, ARP, IPv4/ICMP echo y
sockets ICMP (ping `SOCK_DGRAM` con id/comprobación de checksum del kernel y
`SOCK_RAW` con cabecera IP), loopback local para `127.0.0.0/8` y la IP propia,
UDP, TCP activo y servidor pasivo, `AF_UNIX` (stream/datagram/seqpacket),
`NetStack` y DHCP puro implementados. **Modelo neutral de red:**
`kernel_net::network` (`IpFamily`, `LinkFlags`, `OperState`, `DeviceType`,
`RouteScope`, `RouteProtocol`, `RouteKind`, `RouteTable`, `RouteFlags`,
`NeighborState`, `RouteIp`, `RouteLink`/`Addr`/`Entry`/`Neighbor`/`Snapshot`/
`Provider`) y transporte de mensajes neutral (`MessageProtocol`/`MessageSocket`/
`MessageOption`, alias `Netlink*`) con hooks de petición/bind/grupos; la uAPI
Linux (`AF_NETLINK`, `NETLINK_*`, `SOL_NETLINK`, `sockaddr_nl`, `RTM_*`,
`IFF_*`, `NLM_F_*`, `NLMSG_*`, wire rtnetlink/genetlink/uevent y
`linux_errno`) se movió a `repos/abi-linux/src/dispatch/net/`. En `kernel-net`
quedan como protocolo/hardware neutral IPPROTO IANA en cabeceras IPv4 y un
modelo/estado de red sin wire: `network/model.rs` define `LinkFlags` y
`NetdevFlags` con bits internos propios (sin valores `IFF_*`), `RouteFlags` y
`NeighborState` semánticos y `RouteTable`; las rutas, el provider y las
mutaciones viven en `netlink/route.rs` + `route/{apply,inventory}.rs`; toda la
traducción Linux (constantes `AF_*`/`ARPHRD_*`/`IF_OPER_*`/`RT_SCOPE_*`/
`RTPROT_*`/`RTN_*`/`RT_TABLE_*`, codecs wire y handlers) está en
`repos/abi-linux/src/dispatch/net/netlink/route/linux.rs` y codecs de ruta, y
`repos/services/src/net/route.rs` convierte semánticamente. El codec de
direcciones pendientes (`sockaddr_un`/`sockaddr_in`) vive en
`repos/abi-linux/src/dispatch/net.rs`; `net/src/unix.rs` no tiene layout Linux.
**169 tests de host** (82 unitarios y 87 de integración).

| Página | Contenido |
|---|---|
| [docs/01-proposito.md](docs/01-proposito.md) | Propósito, alcance y capa de dependencias. |
| [docs/02-interfaz-publica.md](docs/02-interfaz-publica.md) | API pública por módulo y constantes de la pila. |
| [docs/03-estado.md](docs/03-estado.md) | Estado de cada protocolo y de la pila. |
| [docs/04-build-y-testing.md](docs/04-build-y-testing.md) | Comandos de test y smokes de red. |
| [docs/05-roadmap.md](docs/05-roadmap.md) | Próximos pasos de UDP/fragmentos, netlink/FIB, fuzzing y límites de v1. |
| [docs/06-licencia-y-referencias.md](docs/06-licencia-y-referencias.md) | Documentación relacionada, licencia y workspace. |
| [docs/README.md](docs/README.md) | Portal de documentación, mapa por tareas y estado. |

Licencia: doble GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Ver `LICENSE`, `LICENSE-GPL-3.0` y `COMMERCIAL.md`.

Workspace: parte del workspace de kernel; los crates entre repos usan dependencias `path` hermanas (`../abi`, `../core`, etcétera).
