//! Neutral network inventory and route-notification model.
//!
//! This module is the public, ABI-independent view of links, addresses,
//! routes and neighbors served by the network service. The Linux rtnetlink
//! wire codec (message types, attribute numbers, scope/protocol/flag numbers)
//! lives in the isolated `netlink` protocol module; providers and services use
//! the typed model below and the adapter translates at the wire boundary.

use alloc::sync::Arc;

use kernel_core::{KernelError, KernelResult};

use crate::netlink::route as wire;

mod convert;
mod model;

pub use model::*;

use convert::{
    addr_from_wire, addr_to_wire, entry_from_wire, entry_to_wire, link_to_wire, neighbor_from_wire,
    neighbor_to_wire, snapshot_from_wire, snapshot_to_wire,
};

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

struct ProviderAdapter(Arc<dyn RouteProvider>);

impl wire::RouteProvider for ProviderAdapter {
    fn snapshot(&self) -> wire::RouteSnapshot {
        snapshot_to_wire(&self.0.snapshot())
    }

    fn set_link_flags(&self, ifindex: u32, flags: u32) -> KernelResult<()> {
        self.0.set_link_flags(ifindex, LinkFlags::from_bits(flags))
    }

    fn add_addr(&self, addr: &wire::RouteAddr) -> KernelResult<()> {
        self.0.add_addr(&addr_from_wire(addr))
    }

    fn del_addr(&self, addr: &wire::RouteAddr) -> KernelResult<()> {
        self.0.del_addr(&addr_from_wire(addr))
    }

    fn add_route(&self, route: &wire::RouteEntry) -> KernelResult<()> {
        self.0.add_route(&entry_from_wire(route))
    }

    fn del_route(&self, route: &wire::RouteEntry) -> KernelResult<()> {
        self.0.del_route(&entry_from_wire(route))
    }

    fn add_neighbor(&self, neighbor: &wire::RouteNeighbor) -> KernelResult<()> {
        self.0.add_neighbor(&neighbor_from_wire(neighbor))
    }

    fn del_neighbor(&self, neighbor: &wire::RouteNeighbor) -> KernelResult<()> {
        self.0.del_neighbor(&neighbor_from_wire(neighbor))
    }
}

/// Install a dynamic route provider, replacing any previous one.
pub fn set_route_provider(provider: Arc<dyn RouteProvider>) {
    wire::set_route_provider(Arc::new(ProviderAdapter(provider)));
}

/// Remove the provider and reset the default loopback inventory.
pub fn clear_route_provider() {
    wire::clear_route_provider();
}

/// Return the current provider snapshot or the default loopback inventory.
pub fn route_snapshot() -> RouteSnapshot {
    snapshot_from_wire(&wire::route_snapshot())
}

/// Broadcast a link add/remove notification to subscribers.
pub fn broadcast_route_link(link: &RouteLink, added: bool) -> usize {
    wire::broadcast_route_link(&link_to_wire(link), added)
}

/// Broadcast an address add/remove notification to subscribers.
pub fn broadcast_route_addr(addr: &RouteAddr, added: bool) -> usize {
    wire::broadcast_route_addr(&addr_to_wire(addr), added)
}

/// Broadcast a route add/remove notification to subscribers.
pub fn broadcast_route_entry(route: &RouteEntry, added: bool) -> usize {
    wire::broadcast_route_entry(&entry_to_wire(route), added)
}

/// Broadcast a neighbor add/remove notification to subscribers.
pub fn broadcast_route_neighbor(neighbor: &RouteNeighbor, added: bool) -> usize {
    wire::broadcast_route_neighbor(&neighbor_to_wire(neighbor), added)
}
