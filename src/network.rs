//! Neutral network inventory and route-notification model.
//!
//! This module is the public, ABI-independent view of links, addresses,
//! routes and neighbors served by the network service. Protocol wire formats,
//! numeric tables and request dispatchers live in the active ABI personality;
//! providers and services use the typed model below and the adapter translates
//! at its wire boundary.

use alloc::sync::Arc;

use kernel_core::{KernelError, KernelResult};

use crate::netlink::route as state;

mod model;

pub use model::*;

/// Dynamic inventory supplied by the network service.
pub trait RouteProvider: Send + Sync {
    fn snapshot(&self) -> RouteSnapshot;

    fn set_link_flags(&self, _ifindex: u32, _flags: LinkFlags) -> KernelResult<()> {
        Err(KernelError::OperationNotSupported)
    }

    fn add_addr(&self, _addr: &RouteAddr) -> KernelResult<()> {
        Err(KernelError::OperationNotSupported)
    }

    fn del_addr(&self, _addr: &RouteAddr) -> KernelResult<()> {
        Err(KernelError::OperationNotSupported)
    }

    fn add_route(&self, _route: &RouteEntry) -> KernelResult<()> {
        Err(KernelError::OperationNotSupported)
    }

    fn del_route(&self, _route: &RouteEntry) -> KernelResult<()> {
        Err(KernelError::OperationNotSupported)
    }

    fn add_neighbor(&self, _neighbor: &RouteNeighbor) -> KernelResult<()> {
        Err(KernelError::OperationNotSupported)
    }

    fn del_neighbor(&self, _neighbor: &RouteNeighbor) -> KernelResult<()> {
        Err(KernelError::OperationNotSupported)
    }
}

/// Install a dynamic route provider, replacing any previous one.
pub fn set_route_provider(provider: Arc<dyn RouteProvider>) {
    state::set_route_provider(provider);
}

/// Remove the provider and reset the default loopback inventory.
pub fn clear_route_provider() {
    state::clear_route_provider();
}

/// Return the current provider snapshot or the default loopback inventory.
pub fn route_snapshot() -> RouteSnapshot {
    state::route_snapshot()
}

/// Broadcast a link add/remove notification to subscribers.
pub fn broadcast_route_link(link: &RouteLink, added: bool) -> usize {
    state::broadcast_route_link(link, added)
}

/// Broadcast an address add/remove notification to subscribers.
pub fn broadcast_route_addr(addr: &RouteAddr, added: bool) -> usize {
    state::broadcast_route_addr(addr, added)
}

/// Broadcast a route add/remove notification to subscribers.
pub fn broadcast_route_entry(route: &RouteEntry, added: bool) -> usize {
    state::broadcast_route_entry(route, added)
}

/// Broadcast a neighbor add/remove notification to subscribers.
pub fn broadcast_route_neighbor(neighbor: &RouteNeighbor, added: bool) -> usize {
    state::broadcast_route_neighbor(neighbor, added)
}
