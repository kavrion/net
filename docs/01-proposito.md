# Propósito y capa

Detalle canónico: [`tecnica/01-arquitectura-formatos.md`](tecnica/01-arquitectura-formatos.md)
§1-§2 y [`estructura.md`](estructura.md).

`kernel-net` contiene la pila IPv4 mínima y los ladrillos de red del kernel:
direcciones, checksum, cabeceras Ethernet/ARP/IPv4/UDP/TCP, caché ARP,
máquina de estados TCP, tabla de sockets, abstracción de netdevice, loopback,
netlink (`KOBJECT_UEVENT`, `ROUTE` de laboratorio y `GENERIC` mínimo) y un
núcleo de cliente DHCP. `NetStack<D>` conecta esas piezas
sobre un `NetDevice`: resuelve ARP, responde a ICMP echo, entrega datagramas
UDP y mantiene conexiones TCP activas y pasivas (`listen`/`accept`). El núcleo
DHCP es lógica pura: codifica/decodifica mensajes y consume OFFER/ACK sin
sockets ni temporizadores. El objetivo a medio plazo es una pila que permita a
`pacman` descargar y verificar paquetes.

La pila no depende del scheduler ni de hardware: el llamador la drena con
`poll`; `repos/net` expone la pila neutral (`NetStack<D>`, sockets neutrales,
`AF_UNIX` y netlink neutral), y el bloqueo y los wrappers de descriptor viven
en `repos/services/src/net.rs` (reexportado por la composición como
`kernel::net`) y en `repos/abi-linux/src/dispatch/net.rs`.

## Capa y dependencias

- Capa: servicios de red.
- Depende solo de `kavrion-abi` (`PeerCredentials`, `Timespec` y tipos
  neutros) y `kernel-core` (`KernelError`, `KernelResult`, `SpinLock`).
- Sin crates externos.
- `no_std` + `alloc` fuera de tests.
- Sin `unsafe`: el crate declara `#![forbid(unsafe_code)]`.
- Consumido por `repos/services`, y reexportado por la composición
  (`repos/kernel/src/lib.rs`) como `kernel::net_api` y `kernel::net`; el módulo
  `repos/services/src/net.rs` añade la pila global y los sockets de descriptor,
  con la traducción ABI en `repos/abi-linux/src/dispatch/net.rs`.
