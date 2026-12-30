# Interfaz pública

Detalle canónico: [`tecnica/01-arquitectura-formatos.md`](tecnica/01-arquitectura-formatos.md)
§3-§4, [`tecnica/02-ethernet-arp-ipv4.md`](tecnica/02-ethernet-arp-ipv4.md) §5-§6,
[`tecnica/03-udp-tcp.md`](tecnica/03-udp-tcp.md) §7,
[`tecnica/04-stack-dhcp.md`](tecnica/04-stack-dhcp.md) §8 y
[`tecnica/05-sockets-netdev-netlink.md`](tecnica/05-sockets-netdev-netlink.md) §9-§10.

- `addr`: `Ipv4Addr` y `MacAddr` con `parse`, `FromStr`, `Display`, octetos,
  conversión a `u32` y predicados (`is_loopback`, `is_broadcast`,
  `is_multicast`, `is_unicast`, `is_local`).
- `checksum`: `internet_checksum`, `verify_checksum`, `carry_fold`.
- `ethernet`: `EthernetHeader` (`parse`, `write_to`, `build`), EtherTypes y
  `ETH_MIN_FRAME_LEN`.
- `arp`: `ArpPacket`, `ArpOperation`, `ArpEntry` y `ArpCache` con timeout y
  capacidad.
- `ipv4`: `Ipv4Header` (`parse`, `write_to`, `compute_checksum`),
  `verify_header_checksum`, protocolos y detección de fragmentos.
- `icmp`: `IcmpHeader`, `ICMP_ECHO_REQUEST`, `ICMP_ECHO_REPLY`,
  `ICMP_HEADER_LEN`, `build_echo`, `refresh_checksum` y `prepare_ping_message`
  (reescritura de id/checksum de ping sockets).
- `udp`: `UdpHeader` con validación de longitudes.
- `tcp`: `TcpHeader`, `TcpState`, `TcpEvent` y `TcpConnection`.
- `dhcp`: `DhcpMessage`, `DhcpHeader`, `DhcpOptions`, `DhcpMessageType`,
  `DhcpClient`, `DhcpClientState`, `DhcpEvent`, `DhcpLease`, el códec de
  opciones (tipo de mensaje, server id, IP pedida, máscara, router, DNS y
  lease) y las constantes de puertos/cookie.
- `stack`: `NetStack<D>`, `NetConfig`, `TcpAccepted`,
  `EPHEMERAL_PORT_START`/`END`, `UDP_RX_QUEUE_LEN`, `UDP_RX_QUEUE_BYTES`,
  `TCP_RX_QUEUE_BYTES`, `TCP_WINDOW`, `TCP_DEFAULT_MSS`, `TCP_MAX_MSS`,
  `TCP_INITIAL_SEQ`, `TCP_DEFAULT_BACKLOG`, `TCP_MAX_BACKLOG`, `IcmpKind`,
  `ICMP_RX_QUEUE_LEN`, `ICMP_RX_QUEUE_BYTES` y `tcp_checksum`. `NetStack`
  expone `poll`, `arp_resolve`, el API `icmp_*` (`icmp_open`, `icmp_close`,
  `icmp_bind`, `icmp_send`, `icmp_recv`, `icmp_readable`), el API `udp_*` y el
  API `tcp_*`: cliente activo (`tcp_connect`), servidor pasivo
  (`tcp_listen`, `tcp_listen_with_backlog`, `tcp_accept`, `tcp_unlisten`) y
  datos/cierre compartidos (`tcp_send`, `tcp_recv`, `tcp_close`).
- `socket`: trait `Socket`, `SocketAddr`, `AddressFamily`, `SocketType` y
  `SocketTable` con descriptores desde 3.
- `netdev`: trait `NetDevice` y `NetdevFlags`.
- `loopback`: `LoopbackDevice` con MTU 65536, cola acotada y `set_up`.
- `unix`: `UnixAddr` (`Path`/`Abstract`), `UnixSocketType`
  (`Stream`/`Datagram`/`Seqpacket`), `UnixSocket`, `UnixRights`
  (`Arc<dyn Any + Send + Sync>` opaco), `UnixReceived`,
  `remove_registered_path`/`rename_registered_path`, `MAX_UNIX_PATH` neutral y
  `ShutdownHow`. Sin `SOCKADDR_UN_LEN`/`encode_addr`/`set_unix_addr_encoder`;
  el codec Linux `sockaddr_un` y el codec de direcciones pendientes
  (`PendingPeerAddress`) viven en `abi-linux/src/dispatch/net.rs`, y el hook
  neutral `set_pending_address_writer` en
  `services/process/pending/complete.rs`.
  `UNIX_STREAM_CAPACITY`, `UNIX_DATAGRAM_MAX`,
  `UNIX_DATAGRAM_SIZE`, `UNIX_SEQPACKET_MAX_MESSAGES`,
  `UNIX_SEQPACKET_CAPACITY`, `UNIX_SEQPACKET_MAX_MESSAGE` y
  `UNIX_MAX_BACKLOG`. `UnixSocket` expone `new`, `pair`, `kind`,
  `nonblock`/`set_nonblock`, `bind`, `connect`/`connect_with_creds`, `listen`,
  `accept`, `send`, `send_to`, `recv`, `recv_from`, `peek`, `shutdown`,
  `local_addr`/`peer_addr`, `is_connected`/`is_listening`,
  `readable`/`writable`/`hangup`, `set_owner_creds`/`set_owner_groups`/
  `set_peer_creds`/`set_peer_identity`/`peer_creds`/`peer_groups`,
  `connect_with_creds_and_groups`, las variantes con credenciales `send_with_creds`,
  `send_to_with_creds`, `recv_from_with_creds`, las variantes con derechos
  `send_with_creds_rights`, `send_to_with_creds_rights` y
  `recv_with_metadata` (devuelve `UnixReceived` con origen, `PeerCredentials`, derechos,
  longitud y truncado). Los datagramas guardan `PeerCredentials` y derechos por mensaje;
  los streams adjuntan credenciales y derechos al primer byte y difieren el
  siguiente segmento con derechos para no perderlos. `SOCK_SEQPACKET` es
  orientado a conexión como stream (`bind`/`listen`/`connect`/`accept`,
  pathname o abstract) pero conserva límites de mensaje con una cola acotada
  por conexión y dirección (128 mensajes/64 KiB, máximo 64 KiB por mensaje),
  trunca al buffer del receptor y guarda `PeerCredentials`/derechos por mensaje.
- `network`: modelo neutral público (`IpFamily`, `RouteIp`, `LinkFlags`,
  `OperState`, `DeviceType`, `RouteScope`, `RouteProtocol`, `RouteKind`,
  `RouteTable`, `RouteFlags`, `NeighborState`, `RouteLink`, `RouteAddr`,
  `RouteEntry`, `RouteNeighbor`, `RouteSnapshot`, trait `RouteProvider`),
  `route_snapshot`, `set_route_provider`/`clear_route_provider` y
  `broadcast_route_*`. El estado de rutas y el provider viven en
  `netlink/route.rs` + `route/{apply,inventory}.rs` sobre los tipos neutrales;
  la traducción Linux (constantes, wire y handlers, incluido `route/linux.rs`)
  está en `abi-linux/src/dispatch/net/netlink/`, y `services/src/net/route.rs`
  convierte semánticamente.
- `netlink`: transporte/servicio neutral de mensajes: `NetlinkProtocol`
  (`Route`, `KobjectUevent`, `Generic`), `NetlinkSocketType` (`Raw`/`Datagram`),
  `NetlinkOption` (`PacketInfo`, `BroadcastError`, `NoEnobufs`,
  `ListenAllNsid`, `CapAck`, `ExtAck`, `GetStrictChk`), `NetlinkSocket`,
  `NetlinkOptions`, `NetlinkReceived` (incluye `datagram_len`),
  `broadcast_uevent`, `joins_kernel_events`, `set_wire_errno_mapper`,
  `MAX_QUEUED_MESSAGES` y `MAX_QUEUED_BYTES`. `NetlinkSocket` expone `new`,
  `protocol`, `socket_type`, `bind`, `local_addr`, `nonblock`/`set_nonblock`,
  `send_message`, `push_event`, `recv_message`/`peek_message`/`recv`,
  `peek_len`, `set_membership`, `groups_mask`, `set_option_flag`/`option_flag`,
  `pktinfo`, `readable`, `writable`, `overflow_count` y `queued_messages`.
  Los números Linux (`AF_NETLINK`, `NETLINK_*`, `SOL_NETLINK`, `sockaddr_nl`,
  `RTM_*`, `IFF_*`, `IFLA_*`, etc.), la tabla de errno de wire y el codec
  `sockaddr_nl` viven en `repos/abi-linux/src/dispatch/net/netlink_uapi.rs`;
  la uAPI, los handlers Linux (rtnetlink/genetlink/uevent) y la traducción de
  rutas (`netlink/route/linux.rs`) están en
  `repos/abi-linux/src/dispatch/net/netlink/`, mientras que `repos/net` conserva
  solo el modelo/estado neutral sin wire (`network/model.rs`,
  `netlink/route.rs` + `route/{apply,inventory}.rs`). El despacho Linux tolera
  padding final de ceros y sustituye `nlmsg_pid = 0` por el pid del emisor;
  `RouteLink::ethernet` deja `kind` vacío y el inventario sitúa `lo` en
  ifindex 1 y Ethernet en ifindex 2.
