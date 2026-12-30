//! Neutral route inventory and provider state.
//!
//! The typed model lives in `crate::network`; this module owns the provider
//! state, mutation application and protocol broadcast hooks used by
//! `route_snapshot`/`set_route_provider`. All types are re-exported here so
//! service adapters can import the neutral route API from
//! `kernel_net::netlink::route`.

#![allow(unused_imports)]

pub mod apply;
mod inventory;

pub use crate::network::{
    DEFAULT_LOOPBACK_IFINDEX, DEFAULT_LOOPBACK_KIND, DEFAULT_LOOPBACK_MTU, DEFAULT_LOOPBACK_NAME,
    DEFAULT_LOOPBACK_TXQLEN, DeviceType, IpFamily, LinkFlags, NeighborState, OperState, RouteAddr,
    RouteEntry, RouteFlags, RouteIp, RouteKind, RouteLink, RouteNeighbor, RouteProtocol,
    RouteProvider, RouteScope, RouteSnapshot, RouteTable,
};
pub use apply::{
    apply_add_addr, apply_add_neighbor, apply_add_route, apply_del_addr, apply_del_neighbor,
    apply_del_route, apply_link_flags, clear_route_provider, route_exists, route_snapshot,
    set_route_provider,
};
pub use inventory::{
    RouteBroadcastHooks, broadcast_route_addr, broadcast_route_entry, broadcast_route_link,
    broadcast_route_neighbor, set_route_broadcast_hooks,
};
