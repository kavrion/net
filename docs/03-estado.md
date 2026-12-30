# Estado

Detalle canónico: [`tecnica/06-tests-limites-seguridad.md`](tecnica/06-tests-limites-seguridad.md)
§11 y [`README.md`](README.md) (portal y estado).

- Parsers y builders de cabeceras: implementados y testeados.
- Checksum RFC 1071: implementado con vector conocido.
- Caché ARP: inserción, refresco, expiración y desalojo del más antiguo.
- IPv4: cabecera, checksum y detección de fragmentos; sin reensamblado.
- ICMP: echo reply a peticiones echo, sockets `SOCK_DGRAM` (ping con id y
  checksum del kernel) y `SOCK_RAW` (cabecera IP incluida, sin reescribir el
  payload), entrega de echo reply por id, loopback local para `127.0.0.0/8` y
  la IP propia, y errores type 3/11 entregados a TCP/UDP; otros tipos solo se
  entregan a `SOCK_RAW`. `ping_group_range` se expone en
  `/proc/sys/net/ipv4/ping_group_range`.
- UDP: cabecera, cola de 16 datagramas y 64 KiB por socket, puerto efímero o
  enlazado y validación de checksum con pseudo-cabecera en recepción. El envío
  deja el checksum a cero (permitido en IPv4).
- TCP: cliente activo y servidor pasivo fiables. El listener admite `SYN`,
  responde `SYN|ACK` con opción MSS y window scale si el cliente la ofreció,
  mantiene colas de pendientes/aceptadas acotadas por `backlog` y
  `tcp_accept` devuelve un handle efímero con `(remote_ip, remote_port)`. La
  conexión cubre handshake, datos, FIN/RST, `TIME_WAIT` (60 s), keepalive,
  retransmisión con RTT/RTO y backoff, temporizadores en `poll`, reensamblado
  OOO, ventana de recepción dinámica (64 KiB, tope 65535), respeto de la
  ventana del peer y `window scale` del peer (nuestro campo con shift 0),
  congestión Reno mínima, fast retransmit e ICMP unreachable; la cola de envío
  puede crecer con `SO_SNDBUF`. Sin SACK selectivo, SYN cookies, PMTU ni más de
  un MSS por envío.
- DHCP: códec de cabecera fija (236 bytes + magic cookie), opciones 58/59,
  máquina de estados `Init -> Selecting -> Requesting -> Bound`/`Renewing`/
  `Rebinding` con DISCOVER, OFFER, REQUEST, ACK, NAK, `renew(xid)`,
  `rebind(xid)` y timers T1/T2/expiry. Sin sockets ni relay/servidor; el
  cliente es lógica pura y `repos/services/src/net/dhcp_runtime.rs` aplica la
  lease al arranque y en renovación/rebinding de runtime.
- `NetStack`: pipeline neutral en `repos/net/src/stack.rs` de recepción y transmisión sobre un `NetDevice`, con
  caché ARP propia, notificaciones de ARP y contadores de puerto.
- Sockets: `SocketTable` sigue siendo una tabla independiente; la pila no la
  usa. `repos/services/src/net.rs` conecta `NetStack` con descriptores propios
  (`repos/services/src/net/{udp_socket,tcp_socket,net_socket}.rs`, reexportados
  como `kernel::net`); los syscalls Linux están en
  `repos/abi-linux/src/dispatch/net.rs`.
- Netdevice: trait y flags; `LoopbackDevice` como implementación local. Los
  drivers reales `virtio-net` y `e1000e` viven en
  `repos/services/src/{virtio_net.rs,e1000e.rs}`; `repos/net/src/stack.rs`
  expone la pila neutral `NetStack<D>`.
- Loopback: cola en memoria funcional y entrega local para `127.0.0.0/8` y la
  IP propia (ICMP/UDP/TCP).
- `unix`: sockets `AF_UNIX` stream, datagram y seqpacket en `kernel-net` con
  registro global `Weak` de pathname y abstract (con `remove_registered_path` y `rename_registered_path` sincronizados con el VFS), canales/colas acotadas
  (64 KiB por stream, 128 datagramas/64 KiB por socket, 128 mensajes/64 KiB por
  dirección y conexión seqpacket con 64 KiB de mensaje máximo),
  `listen`/`accept` para stream y seqpacket, `send_to` con origen enlazado,
  direcciones pathname/abstract modeladas como `UnixAddr` neutral (sin
  `decode_addr`/layout Linux en este crate; el codec `sockaddr_un` y el codec
  de direcciones pendientes viven en `abi-linux/src/dispatch/net.rs` y el hook
  `set_pending_address_writer` en `services/process/pending/complete.rs`),
  metadatos `PeerCredentials` por datagrama o mensaje seqpacket y
  `Arc<dyn Any + Send + Sync>` opacos para `SCM_RIGHTS` (un `Drop` en el
  kernel libera las referencias compartidas). Los streams adjuntan derechos y
  credenciales del emisor al primer byte y difieren el siguiente segmento con
  derechos; seqpacket conserva límites de mensaje y trunca al buffer del
  receptor; también guardan credenciales de propietario/peer para
  `SO_PEERCRED` (ceros si no se conocen). El wrapper de servicios
  (`repos/services/src/net/unix_socket.rs`) y la capa ABI
  (`repos/abi-linux/src/dispatch/net.rs`) añaden
  opciones, no-bloqueo, duplicación/instalación de fds,
  `SO_PASSCRED`/`SCM_CREDENTIALS` y despiertan a los waiters de
  `poll`/`epoll`/`NetRead` cuando una lectura drena capacidad de stream o
  seqpacket.
- Red neutral y netlink (actualización 2026-12-29): la API pública
  `kernel_net::network` expone modelos neutrales de enlaces, direcciones,
  rutas y vecinos; `netlink` es un transporte neutral de mensajes
  (`MessageSocket`/`MessageProtocol`/`MessageOption`, alias `Netlink*`) con
  colas acotadas, bind/membresía/opciones booleanas, hooks
  `set_request_handler`/`set_bind_hook`/`set_group_validator` y mapper de
  error wire inyectado. La uAPI Linux (constantes `AF_NETLINK`, `NETLINK_*`,
  `SOL_NETLINK`, `sockaddr_nl`, `RTM_*`, `IFF_*`, `NLM_F_*`, `NLMSG_*`, wire
  rtnetlink/genetlink/uevent y `linux_errno`) se movió a
  `repos/abi-linux/src/dispatch/net/`. En `kernel-net` quedan como
  protocolo/hardware neutral IPPROTO IANA en cabeceras IPv4 y el modelo/estado
  neutral sin wire: `network/model.rs` (`LinkFlags`/`NetdevFlags` con bits
  internos propios, `RouteFlags`/`NeighborState` semánticos, `RouteTable`) y
  `netlink/route.rs` + `route/{apply,inventory}.rs`. Toda la traducción Linux
  está en `abi-linux/src/dispatch/net/netlink/route/linux.rs` y codecs de ruta;
  `services/src/net/route.rs` convierte semánticamente. El provider de
  inventario (`RouteSnapshot`/`RouteProvider`, `set_route_provider`,
  `route_snapshot`) publica loopback y enlace Ethernet, con mutaciones y
  hotplug resueltos por el adaptador `abi-linux`.
- 169 tests de host: 82 unitarios por módulo y 87 de integración en `tests/`
  (`stack.rs`, `stack_icmp.rs`, `stack_ipv4.rs`, `tcp_stack.rs`,
  `tcp_stream.rs`, `tcp_server.rs`, `tcp_reliable.rs`, `dhcp.rs`).

## Validación vigente

- Host: `cargo test` del workspace, clippy para host y UEFI, y `cargo fmt`
  pasan sin errores.
- QEMU/OVMF: arranque final en ~28 s de pared (250ms kernel + 24.897s userspace); NetworkManager muestra `lo` y `eth0`
  como connected (externally); `ip a`, `ip route` y las pruebas HTTP/TCP contra
  `10.0.2.2` funcionan; validación post-instalación superada; `polkit.service` falla en el perfil
  `core` mínimo (falta `polkitd`), limitación conocida; el único `errno`
  observado es `enosys` (467), benigno.

## Limitaciones observadas y pendientes obligatorios

- `ping -c 1` funciona mediante `SOCK_DGRAM` (id/checksum del kernel) y
  `SOCK_RAW` con `CAP_NET_RAW`; `ping_group_range` se expone en
  `/proc/sys/net/ipv4/ping_group_range`. Faltan los errores ICMP completos
  (type 3/11 llegan a TCP/UDP y el resto de tipos solo a `SOCK_RAW`).
- El DNS externo no se puede verificar en el entorno de pruebas actual.
- LUKS y btrfs quedan fuera del MVP.
- La identidad ya es Kavrion (`uname` `0.1.0-kavrion`); systemd mantiene el aviso/taint `old-kernel` por el número 0.1.0 (menor que 5.14), benigno; polkit y las ACL de journal tienen limitaciones conocidas.
- Pendientes obligatorios del propietario (cerrados el 2026-12-17):
  identidad Kavrion, arranque ~28 s de pared e instalación completa de
  `xinstall` con validación post-instalación, confirmada en la ISO online final
  del 2026-12-20. El live Kavrion real (ISO9660, SquashFS, loop y overlay,
  initramfs live y KBI UEFI) está cerrado y validado en libvirt; quedan
  pendientes el release firmado y la validación en hardware físico.
