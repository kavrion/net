//! Neutral route inventory, provider hook and event broadcast adapter.
//!
//! The public typed network model lives in `crate::network`; this module holds
//! the internal inventory representation behind that facade plus the provider
//! state used by `route_snapshot`/`set_route_provider`. The Linux rtnetlink
//! wire codec and request dispatcher live in the ABI personality and register
//! broadcast encoders through [`set_route_broadcast_hooks`].

#![allow(unused_imports)]

pub mod apply;
mod entries;
mod inventory;

pub use apply::{
    apply_add_addr, apply_add_neighbor, apply_add_route, apply_del_addr, apply_del_neighbor,
    apply_del_route, apply_link_flags, clear_route_provider, normalize_route_type, route_exists,
    route_snapshot, set_route_provider,
};
pub use entries::{RouteEntry, RouteNeighbor};
pub use inventory::{
    DEFAULT_LOOPBACK_IFINDEX, DEFAULT_LOOPBACK_KIND, DEFAULT_LOOPBACK_MTU, DEFAULT_LOOPBACK_NAME,
    DEFAULT_LOOPBACK_TXQLEN, RouteAddr, RouteBroadcastHooks, RouteIp, RouteLink, RouteProvider,
    RouteSnapshot, broadcast_route_addr, broadcast_route_entry, broadcast_route_link,
    broadcast_route_neighbor, set_route_broadcast_hooks,
};

/// Address family identifiers kept as the neutral inventory representation
/// shared with the public `network` conversion layer.
pub(crate) const AF_INET: u8 = 2;
pub(crate) const AF_INET6: u8 = 10;

/// Link-layer type identifiers for the neutral inventory representation.
pub(crate) const ARPHRD_ETHER: u16 = 1;
pub(crate) const ARPHRD_LOOPBACK: u16 = 772;

/// Operational state identifiers for the neutral inventory representation.
pub(crate) const IF_OPER_UNKNOWN: u8 = 0;
pub(crate) const IF_OPER_NOTPRESENT: u8 = 1;
pub(crate) const IF_OPER_DOWN: u8 = 2;
pub(crate) const IF_OPER_LOWERLAYERDOWN: u8 = 3;
pub(crate) const IF_OPER_TESTING: u8 = 4;
pub(crate) const IF_OPER_DORMANT: u8 = 5;
pub(crate) const IF_OPER_UP: u8 = 6;

/// Route scope identifiers for the neutral inventory representation.
pub(crate) const RT_SCOPE_UNIVERSE: u8 = 0;
pub(crate) const RT_SCOPE_LINK: u8 = 253;
pub(crate) const RT_SCOPE_HOST: u8 = 254;
pub(crate) const RT_SCOPE_NOWHERE: u8 = 255;

/// Route origin identifiers for the neutral inventory representation.
pub(crate) const RTPROT_UNSPEC: u8 = 0;
pub(crate) const RTPROT_REDIRECT: u8 = 1;
pub(crate) const RTPROT_KERNEL: u8 = 2;
pub(crate) const RTPROT_BOOT: u8 = 3;
pub(crate) const RTPROT_STATIC: u8 = 4;
pub(crate) const RTPROT_RA: u8 = 9;
pub(crate) const RTPROT_DHCP: u8 = 16;

/// Route kind identifiers for the neutral inventory representation.
pub(crate) const RTN_UNSPEC: u8 = 0;
pub(crate) const RTN_UNICAST: u8 = 1;
pub(crate) const RTN_LOCAL: u8 = 2;
pub(crate) const RTN_BROADCAST: u8 = 3;
pub(crate) const RTN_ANYCAST: u8 = 4;
pub(crate) const RTN_MULTICAST: u8 = 5;
pub(crate) const RTN_BLACKHOLE: u8 = 6;
pub(crate) const RTN_UNREACHABLE: u8 = 7;
pub(crate) const RTN_PROHIBIT: u8 = 8;
pub(crate) const RTN_THROW: u8 = 9;

/// Translate a wire address family into the neutral model enum.
pub(crate) fn family_from_wire(family: u8) -> crate::network::IpFamily {
    if family == AF_INET6 {
        crate::network::IpFamily::V6
    } else {
        crate::network::IpFamily::V4
    }
}

pub(crate) fn family_to_wire(family: crate::network::IpFamily) -> u8 {
    match family {
        crate::network::IpFamily::V4 => AF_INET,
        crate::network::IpFamily::V6 => AF_INET6,
    }
}

/// Translate a wire operational-state code into the neutral model enum.
pub(crate) fn operstate_from_wire(state: u8) -> crate::network::OperState {
    match state {
        IF_OPER_NOTPRESENT => crate::network::OperState::NotPresent,
        IF_OPER_DOWN => crate::network::OperState::Down,
        IF_OPER_LOWERLAYERDOWN => crate::network::OperState::LowerLayerDown,
        IF_OPER_TESTING => crate::network::OperState::Testing,
        IF_OPER_DORMANT => crate::network::OperState::Dormant,
        IF_OPER_UP => crate::network::OperState::Up,
        _ => crate::network::OperState::Unknown,
    }
}

/// Translate a neutral operational state into its wire code.
pub(crate) fn operstate_to_wire(state: crate::network::OperState) -> u8 {
    match state {
        crate::network::OperState::Unknown => IF_OPER_UNKNOWN,
        crate::network::OperState::NotPresent => IF_OPER_NOTPRESENT,
        crate::network::OperState::Down => IF_OPER_DOWN,
        crate::network::OperState::LowerLayerDown => IF_OPER_LOWERLAYERDOWN,
        crate::network::OperState::Testing => IF_OPER_TESTING,
        crate::network::OperState::Dormant => IF_OPER_DORMANT,
        crate::network::OperState::Up => IF_OPER_UP,
    }
}

pub(crate) fn device_type_from_wire(kind: u16) -> crate::network::DeviceType {
    if kind == ARPHRD_LOOPBACK {
        crate::network::DeviceType::Loopback
    } else if kind == ARPHRD_ETHER {
        crate::network::DeviceType::Ethernet
    } else {
        crate::network::DeviceType::Other(kind)
    }
}

pub(crate) fn device_type_to_wire(kind: crate::network::DeviceType) -> u16 {
    match kind {
        crate::network::DeviceType::Loopback => ARPHRD_LOOPBACK,
        crate::network::DeviceType::Ethernet => ARPHRD_ETHER,
        crate::network::DeviceType::Other(value) => value,
    }
}

pub(crate) fn scope_from_wire(scope: u8) -> crate::network::RouteScope {
    match scope {
        RT_SCOPE_UNIVERSE => crate::network::RouteScope::Universe,
        RT_SCOPE_LINK => crate::network::RouteScope::Link,
        RT_SCOPE_HOST => crate::network::RouteScope::Host,
        RT_SCOPE_NOWHERE => crate::network::RouteScope::Nowhere,
        other => crate::network::RouteScope::Other(other),
    }
}

pub(crate) fn scope_to_wire(scope: crate::network::RouteScope) -> u8 {
    match scope {
        crate::network::RouteScope::Universe => RT_SCOPE_UNIVERSE,
        crate::network::RouteScope::Link => RT_SCOPE_LINK,
        crate::network::RouteScope::Host => RT_SCOPE_HOST,
        crate::network::RouteScope::Nowhere => RT_SCOPE_NOWHERE,
        crate::network::RouteScope::Other(value) => value,
    }
}

pub(crate) fn protocol_from_wire(protocol: u8) -> crate::network::RouteProtocol {
    match protocol {
        RTPROT_UNSPEC => crate::network::RouteProtocol::Unspec,
        RTPROT_REDIRECT => crate::network::RouteProtocol::Redirect,
        RTPROT_KERNEL => crate::network::RouteProtocol::Kernel,
        RTPROT_BOOT => crate::network::RouteProtocol::Boot,
        RTPROT_STATIC => crate::network::RouteProtocol::Static,
        RTPROT_RA => crate::network::RouteProtocol::RouterAdvert,
        RTPROT_DHCP => crate::network::RouteProtocol::Dhcp,
        other => crate::network::RouteProtocol::Other(other),
    }
}

pub(crate) fn protocol_to_wire(protocol: crate::network::RouteProtocol) -> u8 {
    match protocol {
        crate::network::RouteProtocol::Unspec => RTPROT_UNSPEC,
        crate::network::RouteProtocol::Redirect => RTPROT_REDIRECT,
        crate::network::RouteProtocol::Kernel => RTPROT_KERNEL,
        crate::network::RouteProtocol::Boot => RTPROT_BOOT,
        crate::network::RouteProtocol::Static => RTPROT_STATIC,
        crate::network::RouteProtocol::RouterAdvert => RTPROT_RA,
        crate::network::RouteProtocol::Dhcp => RTPROT_DHCP,
        crate::network::RouteProtocol::Other(value) => value,
    }
}

pub(crate) fn kind_from_wire(kind: u8) -> crate::network::RouteKind {
    match kind {
        RTN_UNSPEC => crate::network::RouteKind::Unspec,
        RTN_UNICAST => crate::network::RouteKind::Unicast,
        RTN_LOCAL => crate::network::RouteKind::Local,
        RTN_BROADCAST => crate::network::RouteKind::Broadcast,
        RTN_ANYCAST => crate::network::RouteKind::Anycast,
        RTN_MULTICAST => crate::network::RouteKind::Multicast,
        RTN_BLACKHOLE => crate::network::RouteKind::Blackhole,
        RTN_UNREACHABLE => crate::network::RouteKind::Unreachable,
        RTN_PROHIBIT => crate::network::RouteKind::Prohibit,
        RTN_THROW => crate::network::RouteKind::Throw,
        other => crate::network::RouteKind::Other(other),
    }
}

pub(crate) fn kind_to_wire(kind: crate::network::RouteKind) -> u8 {
    match kind {
        crate::network::RouteKind::Unspec => RTN_UNSPEC,
        crate::network::RouteKind::Unicast => RTN_UNICAST,
        crate::network::RouteKind::Local => RTN_LOCAL,
        crate::network::RouteKind::Broadcast => RTN_BROADCAST,
        crate::network::RouteKind::Anycast => RTN_ANYCAST,
        crate::network::RouteKind::Multicast => RTN_MULTICAST,
        crate::network::RouteKind::Blackhole => RTN_BLACKHOLE,
        crate::network::RouteKind::Unreachable => RTN_UNREACHABLE,
        crate::network::RouteKind::Prohibit => RTN_PROHIBIT,
        crate::network::RouteKind::Throw => RTN_THROW,
        crate::network::RouteKind::Other(value) => value,
    }
}
