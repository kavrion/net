//! Route event broadcast hooks installed by the active ABI personality.

use kernel_core::sync::SpinLock;

use crate::network::{RouteAddr, RouteEntry, RouteLink, RouteNeighbor};

/// Protocol encoders installed by the active ABI personality for route events.
#[derive(Clone, Copy)]
pub struct RouteBroadcastHooks {
    pub link: fn(&RouteLink, bool) -> usize,
    pub addr: fn(&RouteAddr, bool) -> usize,
    pub entry: fn(&RouteEntry, bool) -> usize,
    pub neighbor: fn(&RouteNeighbor, bool) -> usize,
}

static BROADCAST_HOOKS: SpinLock<Option<RouteBroadcastHooks>> = SpinLock::new(None);

/// Install the protocol encoders used by the neutral route broadcast helpers.
pub fn set_route_broadcast_hooks(hooks: RouteBroadcastHooks) {
    *BROADCAST_HOOKS.lock() = Some(hooks);
}

fn broadcast_hooks() -> Option<RouteBroadcastHooks> {
    *BROADCAST_HOOKS.lock()
}

/// Broadcast a link add/remove notification through the installed encoder.
pub fn broadcast_route_link(link: &RouteLink, added: bool) -> usize {
    match broadcast_hooks() {
        Some(hooks) => (hooks.link)(link, added),
        None => 0,
    }
}

/// Broadcast an address add/remove notification through the installed encoder.
pub fn broadcast_route_addr(addr: &RouteAddr, added: bool) -> usize {
    match broadcast_hooks() {
        Some(hooks) => (hooks.addr)(addr, added),
        None => 0,
    }
}

/// Broadcast a route add/remove notification through the installed encoder.
pub fn broadcast_route_entry(route: &RouteEntry, added: bool) -> usize {
    match broadcast_hooks() {
        Some(hooks) => (hooks.entry)(route, added),
        None => 0,
    }
}

/// Broadcast a neighbor add/remove notification through the installed encoder.
pub fn broadcast_route_neighbor(neighbor: &RouteNeighbor, added: bool) -> usize {
    match broadcast_hooks() {
        Some(hooks) => (hooks.neighbor)(neighbor, added),
        None => 0,
    }
}
