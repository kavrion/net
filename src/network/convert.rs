//! Conversions between the neutral network model and the isolated wire protocol
//! representation. These are the only functions that touch the internal
//! rtnetlink wire types.

use crate::netlink::route as wire;

use super::{
    DeviceType, IpFamily, LinkFlags, NeighborState, OperState, RouteAddr, RouteEntry, RouteFlags,
    RouteIp, RouteKind, RouteLink, RouteNeighbor, RouteProtocol, RouteScope, RouteSnapshot,
    RouteTable,
};

// Wire <-> neutral conversions. These are the only place where the neutral
// model touches the isolated rtnetlink wire representation.

pub(super) fn ip_from_wire(ip: wire::RouteIp) -> RouteIp {
    match ip {
        wire::RouteIp::V4(address) => RouteIp::V4(address),
        wire::RouteIp::V6(address) => RouteIp::V6(address),
    }
}

pub(super) fn ip_to_wire(ip: RouteIp) -> wire::RouteIp {
    match ip {
        RouteIp::V4(address) => wire::RouteIp::V4(address),
        RouteIp::V6(address) => wire::RouteIp::V6(address),
    }
}

pub(super) fn family_from_wire(family: u8) -> IpFamily {
    wire::family_from_wire(family)
}

pub(super) fn family_to_wire(family: IpFamily) -> u8 {
    wire::family_to_wire(family)
}

pub(super) fn operstate_from_wire(state: u8) -> OperState {
    wire::operstate_from_wire(state)
}

pub(super) fn operstate_to_wire(state: OperState) -> u8 {
    wire::operstate_to_wire(state)
}

pub(super) fn device_type_from_wire(kind: u16) -> DeviceType {
    wire::device_type_from_wire(kind)
}

pub(super) fn device_type_to_wire(kind: DeviceType) -> u16 {
    wire::device_type_to_wire(kind)
}

pub(super) fn scope_from_wire(scope: u8) -> RouteScope {
    wire::scope_from_wire(scope)
}

pub(super) fn scope_to_wire(scope: RouteScope) -> u8 {
    wire::scope_to_wire(scope)
}

pub(super) fn protocol_from_wire(protocol: u8) -> RouteProtocol {
    wire::protocol_from_wire(protocol)
}

pub(super) fn protocol_to_wire(protocol: RouteProtocol) -> u8 {
    wire::protocol_to_wire(protocol)
}

pub(super) fn kind_from_wire(kind: u8) -> RouteKind {
    wire::kind_from_wire(kind)
}

pub(super) fn kind_to_wire(kind: RouteKind) -> u8 {
    wire::kind_to_wire(kind)
}

pub(super) fn link_from_wire(link: &wire::RouteLink) -> RouteLink {
    RouteLink {
        ifindex: link.ifindex,
        name: link.name.clone(),
        kind: link.kind.clone(),
        link_type: device_type_from_wire(link.link_type),
        flags: LinkFlags::from_bits(link.flags),
        change: LinkFlags::from_bits(link.change),
        mtu: link.mtu,
        txqlen: link.txqlen,
        operstate: operstate_from_wire(link.operstate),
        address: link.address,
        alias: link.alias.clone(),
    }
}

pub(super) fn link_to_wire(link: &RouteLink) -> wire::RouteLink {
    wire::RouteLink {
        ifindex: link.ifindex,
        name: link.name.clone(),
        kind: link.kind.clone(),
        link_type: device_type_to_wire(link.link_type),
        flags: link.flags.bits(),
        change: link.change.bits(),
        mtu: link.mtu,
        txqlen: link.txqlen,
        operstate: operstate_to_wire(link.operstate),
        address: link.address,
        alias: link.alias.clone(),
    }
}

pub(super) fn addr_from_wire(addr: &wire::RouteAddr) -> RouteAddr {
    RouteAddr {
        ifindex: addr.ifindex,
        address: ip_from_wire(addr.address),
        prefix_len: addr.prefix_len,
        scope: scope_from_wire(addr.scope),
        flags: addr.flags,
        label: addr.label.clone(),
        broadcast: addr.broadcast,
    }
}

pub(super) fn addr_to_wire(addr: &RouteAddr) -> wire::RouteAddr {
    wire::RouteAddr {
        ifindex: addr.ifindex,
        address: ip_to_wire(addr.address),
        prefix_len: addr.prefix_len,
        scope: scope_to_wire(addr.scope),
        flags: addr.flags,
        label: addr.label.clone(),
        broadcast: addr.broadcast,
    }
}

pub(super) fn entry_from_wire(entry: &wire::RouteEntry) -> RouteEntry {
    RouteEntry {
        family: family_from_wire(entry.family),
        destination: ip_from_wire(entry.destination),
        prefix_len: entry.prefix_len,
        tos: entry.tos,
        table: RouteTable::from_number(entry.table),
        protocol: protocol_from_wire(entry.protocol),
        scope: scope_from_wire(entry.scope),
        route_type: kind_from_wire(entry.route_type),
        flags: RouteFlags::from_bits(entry.flags),
        ifindex: entry.ifindex,
        gateway: entry.gateway.map(ip_from_wire),
        priority: entry.priority,
        prefsrc: entry.prefsrc.map(ip_from_wire),
    }
}

pub(super) fn entry_to_wire(entry: &RouteEntry) -> wire::RouteEntry {
    wire::RouteEntry {
        family: family_to_wire(entry.family),
        destination: ip_to_wire(entry.destination),
        prefix_len: entry.prefix_len,
        tos: entry.tos,
        table: entry.table.number(),
        protocol: protocol_to_wire(entry.protocol),
        scope: scope_to_wire(entry.scope),
        route_type: kind_to_wire(entry.route_type),
        flags: entry.flags.bits(),
        ifindex: entry.ifindex,
        gateway: entry.gateway.map(ip_to_wire),
        priority: entry.priority,
        prefsrc: entry.prefsrc.map(ip_to_wire),
    }
}

pub(super) fn entry_from_wire_matches(entry: &RouteEntry, address: RouteIp) -> bool {
    entry_to_wire(entry).prefix_matches(ip_to_wire(address))
}

pub(super) fn neighbor_from_wire(neighbor: &wire::RouteNeighbor) -> RouteNeighbor {
    RouteNeighbor {
        family: family_from_wire(neighbor.family),
        ifindex: neighbor.ifindex,
        state: NeighborState::from_bits(neighbor.state),
        flags: neighbor.flags,
        route_type: kind_from_wire(neighbor.route_type),
        destination: ip_from_wire(neighbor.destination),
        link_address: neighbor.link_address,
    }
}

pub(super) fn neighbor_to_wire(neighbor: &RouteNeighbor) -> wire::RouteNeighbor {
    wire::RouteNeighbor {
        family: family_to_wire(neighbor.family),
        ifindex: neighbor.ifindex,
        state: neighbor.state.bits(),
        flags: neighbor.flags,
        route_type: kind_to_wire(neighbor.route_type),
        destination: ip_to_wire(neighbor.destination),
        link_address: neighbor.link_address,
    }
}

pub(super) fn snapshot_from_wire(snapshot: &wire::RouteSnapshot) -> RouteSnapshot {
    RouteSnapshot {
        links: snapshot.links.iter().map(link_from_wire).collect(),
        addrs: snapshot.addrs.iter().map(addr_from_wire).collect(),
        routes: snapshot.routes.iter().map(entry_from_wire).collect(),
        neighbors: snapshot.neighbors.iter().map(neighbor_from_wire).collect(),
    }
}

pub(super) fn snapshot_to_wire(snapshot: &RouteSnapshot) -> wire::RouteSnapshot {
    wire::RouteSnapshot {
        links: snapshot.links.iter().map(link_to_wire).collect(),
        addrs: snapshot.addrs.iter().map(addr_to_wire).collect(),
        routes: snapshot.routes.iter().map(entry_to_wire).collect(),
        neighbors: snapshot.neighbors.iter().map(neighbor_to_wire).collect(),
    }
}
