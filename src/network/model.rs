//! Neutral network inventory data model.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use kernel_core::{KernelError, KernelResult};

use crate::addr::{Ipv4Addr, MacAddr};

/// Address family of an IP inventory entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpFamily {
    /// IPv4.
    V4,
    /// IPv6.
    V6,
}

impl IpFamily {
    /// Maximum prefix length in bits for this family.
    pub const fn prefix_limit(self) -> u8 {
        match self {
            Self::V4 => 32,
            Self::V6 => 128,
        }
    }
}

/// An IPv4 or IPv6 address stored in an inventory entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteIp {
    V4(Ipv4Addr),
    V6([u8; 16]),
}

impl RouteIp {
    pub const LOOPBACK_V6: Self = Self::V6([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);

    pub const fn family(self) -> IpFamily {
        match self {
            Self::V4(_) => IpFamily::V4,
            Self::V6(_) => IpFamily::V6,
        }
    }

    pub const fn prefix_limit(self) -> u8 {
        match self {
            Self::V4(_) => 32,
            Self::V6(_) => 128,
        }
    }

    /// Whether this is the all-zero unspecified address.
    pub fn is_unspecified(self) -> bool {
        match self {
            Self::V4(address) => address.is_unspecified(),
            Self::V6(address) => address.iter().all(|byte| *byte == 0),
        }
    }

    /// Address bytes packed into a 16-byte buffer plus the meaningful length.
    pub fn octets(self) -> ([u8; 16], usize) {
        match self {
            Self::V4(address) => {
                let mut bytes = [0u8; 16];
                bytes[..4].copy_from_slice(&address.octets());
                (bytes, 4)
            }
            Self::V6(address) => (address, 16),
        }
    }

    pub fn from_bytes(family: IpFamily, bytes: &[u8]) -> KernelResult<Self> {
        match family {
            IpFamily::V4 if bytes.len() == 4 => Ok(Self::V4(Ipv4Addr::new(
                bytes[0], bytes[1], bytes[2], bytes[3],
            ))),
            IpFamily::V6 if bytes.len() == 16 => {
                let mut address = [0u8; 16];
                address.copy_from_slice(bytes);
                Ok(Self::V6(address))
            }
            _ => Err(KernelError::InvalidArgument),
        }
    }
}

/// Link interface flags as typed bits.
///
/// Bit positions are Kavrion-internal and intentionally unrelated to any
/// userspace ABI flag encoding. ABI adapters translate semantic flags at the
/// wire boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkFlags(pub u64);

impl LinkFlags {
    const BIT_BASE: u64 = 32;
    pub const EMPTY: Self = Self(0);
    pub const UP: Self = Self(1 << Self::BIT_BASE);
    pub const BROADCAST: Self = Self(1 << (Self::BIT_BASE + 1));
    pub const DEBUG: Self = Self(1 << (Self::BIT_BASE + 2));
    pub const LOOPBACK: Self = Self(1 << (Self::BIT_BASE + 3));
    pub const POINTOPOINT: Self = Self(1 << (Self::BIT_BASE + 4));
    pub const NOTRAILERS: Self = Self(1 << (Self::BIT_BASE + 5));
    pub const RUNNING: Self = Self(1 << (Self::BIT_BASE + 6));
    pub const NOARP: Self = Self(1 << (Self::BIT_BASE + 7));
    pub const PROMISC: Self = Self(1 << (Self::BIT_BASE + 8));
    pub const MASTER: Self = Self(1 << (Self::BIT_BASE + 9));
    pub const SLAVE: Self = Self(1 << (Self::BIT_BASE + 10));
    pub const MULTICAST: Self = Self(1 << (Self::BIT_BASE + 11));
    pub const PORTSEL: Self = Self(1 << (Self::BIT_BASE + 12));
    pub const DYNAMIC: Self = Self(1 << (Self::BIT_BASE + 13));
    pub const LOWER_UP: Self = Self(1 << (Self::BIT_BASE + 14));
    pub const DORMANT: Self = Self(1 << (Self::BIT_BASE + 15));
    pub const ECHO: Self = Self(1 << (Self::BIT_BASE + 16));

    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
}

impl core::ops::BitOr for LinkFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl core::ops::BitOrAssign for LinkFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.union(rhs);
    }
}

impl core::ops::BitAnd for LinkFlags {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl core::ops::BitAndAssign for LinkFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs;
    }
}

impl core::ops::Not for LinkFlags {
    type Output = Self;

    fn not(self) -> Self {
        Self(!self.0)
    }
}

/// Operational state of a network link.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OperState {
    #[default]
    Unknown,
    NotPresent,
    Down,
    LowerLayerDown,
    Testing,
    Dormant,
    Up,
}

/// Link-layer device type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType {
    Loopback,
    Ethernet,
    Other(u16),
}

/// Route scope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RouteScope {
    #[default]
    Universe,
    Link,
    Host,
    Nowhere,
    Other(u8),
}

/// Route origin protocol.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RouteProtocol {
    #[default]
    Unspec,
    Redirect,
    Kernel,
    Boot,
    Static,
    RouterAdvert,
    Dhcp,
    Other(u8),
}

/// Route kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RouteKind {
    #[default]
    Unspec,
    Unicast,
    Local,
    Broadcast,
    Anycast,
    Multicast,
    Blackhole,
    Unreachable,
    Prohibit,
    Throw,
    Other(u8),
}

/// Route flags as typed semantic bits.
///
/// Bit positions are Kavrion-internal; ABI translation lives outside this
/// crate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RouteFlags(pub u32);

impl RouteFlags {
    pub const EMPTY: Self = Self(0);
    pub const CLONED: Self = Self(1 << 0);
    pub const LOOKUP_TABLE: Self = Self(1 << 1);

    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl core::ops::BitOr for RouteFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl core::ops::BitOrAssign for RouteFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.union(rhs);
    }
}

/// Routing table identifier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RouteTable {
    #[default]
    Unspec,
    Default,
    Main,
    Local,
    Other(u32),
}

/// Neighbor cache state as typed semantic bits.
///
/// Bit positions are Kavrion-internal; ABI translation lives outside this
/// crate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NeighborState(pub u16);

impl NeighborState {
    const BIT_BASE: u16 = 8;
    pub const EMPTY: Self = Self(0);
    pub const INCOMPLETE: Self = Self(1 << Self::BIT_BASE);
    pub const REACHABLE: Self = Self(1 << (Self::BIT_BASE + 1));
    pub const STALE: Self = Self(1 << (Self::BIT_BASE + 2));
    pub const DELAY: Self = Self(1 << (Self::BIT_BASE + 3));
    pub const PROBE: Self = Self(1 << (Self::BIT_BASE + 4));
    pub const FAILED: Self = Self(1 << (Self::BIT_BASE + 5));
    pub const NOARP: Self = Self(1 << (Self::BIT_BASE + 6));
    pub const PERMANENT: Self = Self(1 << (Self::BIT_BASE + 7));

    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u16 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl core::ops::BitOr for NeighborState {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl core::ops::BitOrAssign for NeighborState {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.union(rhs);
    }
}

pub const DEFAULT_LOOPBACK_IFINDEX: u32 = 1;
pub const DEFAULT_LOOPBACK_NAME: &str = "lo";
pub const DEFAULT_LOOPBACK_KIND: &str = "lo";
pub const DEFAULT_LOOPBACK_MTU: u32 = 65536;
pub const DEFAULT_LOOPBACK_TXQLEN: u32 = 1000;

/// One link-layer interface entry in the route inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteLink {
    pub ifindex: u32,
    pub name: String,
    pub kind: String,
    pub link_type: DeviceType,
    pub flags: LinkFlags,
    pub change: LinkFlags,
    pub mtu: u32,
    pub txqlen: u32,
    pub operstate: OperState,
    pub address: MacAddr,
    pub alias: String,
}

impl RouteLink {
    /// Default loopback interface (`ifindex = 1`, MTU 65536, kind `lo`).
    pub fn loopback() -> Self {
        Self {
            ifindex: DEFAULT_LOOPBACK_IFINDEX,
            name: String::from(DEFAULT_LOOPBACK_NAME),
            kind: String::from(DEFAULT_LOOPBACK_KIND),
            link_type: DeviceType::Loopback,
            flags: LinkFlags::UP | LinkFlags::LOOPBACK | LinkFlags::RUNNING,
            change: LinkFlags::EMPTY,
            mtu: DEFAULT_LOOPBACK_MTU,
            txqlen: DEFAULT_LOOPBACK_TXQLEN,
            operstate: OperState::Unknown,
            address: MacAddr::ZERO,
            alias: String::new(),
        }
    }

    /// Ethernet interface helper for providers and tests.
    pub fn ethernet(ifindex: u32, name: &str, address: MacAddr) -> Self {
        Self {
            ifindex,
            name: String::from(name),
            kind: String::new(),
            link_type: DeviceType::Ethernet,
            flags: LinkFlags::BROADCAST | LinkFlags::MULTICAST,
            change: LinkFlags::EMPTY,
            mtu: 1500,
            txqlen: 1000,
            operstate: OperState::Down,
            address,
            alias: String::new(),
        }
    }
}

/// One interface address entry in the route inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteAddr {
    pub ifindex: u32,
    pub address: RouteIp,
    pub prefix_len: u8,
    pub scope: RouteScope,
    pub flags: u8,
    pub label: String,
    pub broadcast: Option<Ipv4Addr>,
}

impl RouteAddr {
    pub fn ipv4(ifindex: u32, address: Ipv4Addr, prefix_len: u8) -> Self {
        Self {
            ifindex,
            address: RouteIp::V4(address),
            prefix_len,
            scope: RouteScope::Universe,
            flags: 0,
            label: String::new(),
            broadcast: None,
        }
    }

    pub fn ipv6(ifindex: u32, address: [u8; 16], prefix_len: u8) -> Self {
        Self {
            ifindex,
            address: RouteIp::V6(address),
            prefix_len,
            scope: RouteScope::Universe,
            flags: 0,
            label: String::new(),
            broadcast: None,
        }
    }

    pub fn loopback_ipv4() -> Self {
        Self {
            ifindex: DEFAULT_LOOPBACK_IFINDEX,
            address: RouteIp::V4(Ipv4Addr::LOOPBACK),
            prefix_len: 8,
            scope: RouteScope::Host,
            flags: 0,
            label: String::from(DEFAULT_LOOPBACK_NAME),
            broadcast: Some(Ipv4Addr::new(127, 255, 255, 255)),
        }
    }

    pub fn loopback_ipv6() -> Self {
        Self {
            ifindex: DEFAULT_LOOPBACK_IFINDEX,
            address: RouteIp::LOOPBACK_V6,
            prefix_len: 128,
            scope: RouteScope::Host,
            flags: 0,
            label: String::from(DEFAULT_LOOPBACK_NAME),
            broadcast: None,
        }
    }
}

/// One IPv4/IPv6 route entry in the route inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteEntry {
    pub family: IpFamily,
    pub destination: RouteIp,
    pub prefix_len: u8,
    pub tos: u8,
    pub table: RouteTable,
    pub protocol: RouteProtocol,
    pub scope: RouteScope,
    pub route_type: RouteKind,
    pub flags: RouteFlags,
    pub ifindex: u32,
    pub gateway: Option<RouteIp>,
    pub priority: u32,
    pub prefsrc: Option<RouteIp>,
}

impl RouteEntry {
    /// Loopback network route (`127.0.0.0/8 dev lo`, main table).
    pub fn loopback_ipv4() -> Self {
        Self {
            family: IpFamily::V4,
            destination: RouteIp::V4(Ipv4Addr::new(127, 0, 0, 0)),
            prefix_len: 8,
            tos: 0,
            table: RouteTable::Main,
            protocol: RouteProtocol::Kernel,
            scope: RouteScope::Host,
            route_type: RouteKind::Unicast,
            flags: RouteFlags::EMPTY,
            ifindex: DEFAULT_LOOPBACK_IFINDEX,
            gateway: None,
            priority: 0,
            prefsrc: None,
        }
    }

    /// IPv6 loopback route (`::1/128 dev lo`, main table).
    pub fn loopback_ipv6() -> Self {
        Self {
            family: IpFamily::V6,
            destination: RouteIp::LOOPBACK_V6,
            prefix_len: 128,
            tos: 0,
            table: RouteTable::Main,
            protocol: RouteProtocol::Kernel,
            scope: RouteScope::Host,
            route_type: RouteKind::Unicast,
            flags: RouteFlags::EMPTY,
            ifindex: DEFAULT_LOOPBACK_IFINDEX,
            gateway: None,
            priority: 0,
            prefsrc: None,
        }
    }

    pub fn destination_is_default(&self) -> bool {
        self.destination.is_unspecified()
    }

    /// Whether `address` falls inside this route's destination prefix.
    pub fn prefix_matches(&self, address: RouteIp) -> bool {
        if address.family() != self.family {
            return false;
        }
        match (self.destination, address) {
            (RouteIp::V4(network), RouteIp::V4(address)) => {
                let prefix = u32::from(self.prefix_len.min(32));
                let mask = u32::MAX.checked_shl(32 - prefix).unwrap_or(0);
                (address.to_u32() & mask) == (network.to_u32() & mask)
            }
            (RouteIp::V6(network), RouteIp::V6(address)) => {
                let prefix = usize::from(self.prefix_len.min(128));
                let full = prefix / 8;
                let bits = prefix % 8;
                if network[..full] != address[..full] {
                    return false;
                }
                if bits == 0 {
                    return true;
                }
                let mask = 0xffu8 << (8 - bits);
                (network[full] & mask) == (address[full] & mask)
            }
            _ => false,
        }
    }
}

/// One neighbor (ARP/NDP cache) entry in the route inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteNeighbor {
    pub family: IpFamily,
    pub ifindex: u32,
    pub state: NeighborState,
    pub flags: u8,
    pub route_type: RouteKind,
    pub destination: RouteIp,
    pub link_address: MacAddr,
}

impl RouteNeighbor {
    /// Reachable IPv4 neighbor for the given interface and MAC.
    pub fn ipv4(ifindex: u32, destination: Ipv4Addr, link_address: MacAddr) -> Self {
        Self {
            family: IpFamily::V4,
            ifindex,
            state: NeighborState::REACHABLE,
            flags: 0,
            route_type: RouteKind::Unicast,
            destination: RouteIp::V4(destination),
            link_address,
        }
    }
}

/// Complete link, address, route and neighbor snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteSnapshot {
    pub links: Vec<RouteLink>,
    pub addrs: Vec<RouteAddr>,
    pub routes: Vec<RouteEntry>,
    pub neighbors: Vec<RouteNeighbor>,
}

impl RouteSnapshot {
    /// Default inventory with `lo`, `127.0.0.1/8`, `::1/128` and loopback routes.
    pub fn loopback() -> Self {
        Self {
            links: vec![RouteLink::loopback()],
            addrs: vec![RouteAddr::loopback_ipv4(), RouteAddr::loopback_ipv6()],
            routes: vec![RouteEntry::loopback_ipv4(), RouteEntry::loopback_ipv6()],
            neighbors: Vec::new(),
        }
    }

    pub fn link(&self, ifindex: u32) -> Option<&RouteLink> {
        self.links.iter().find(|link| link.ifindex == ifindex)
    }

    pub fn link_mut(&mut self, ifindex: u32) -> Option<&mut RouteLink> {
        self.links.iter_mut().find(|link| link.ifindex == ifindex)
    }

    pub fn link_by_name(&self, name: &str) -> Option<&RouteLink> {
        self.links.iter().find(|link| link.name == name)
    }

    pub fn link_name(&self, ifindex: u32) -> Option<&str> {
        self.link(ifindex).map(|link| link.name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_flags_and_states_are_internal_and_composable() {
        let flags = LinkFlags::UP | LinkFlags::LOOPBACK | LinkFlags::RUNNING;
        assert!(flags.contains(LinkFlags::UP));
        assert!(!flags.contains(LinkFlags::PROMISC));
        assert_eq!(
            flags.without(LinkFlags::UP),
            LinkFlags::LOOPBACK | LinkFlags::RUNNING
        );
        assert_eq!(RouteFlags::CLONED | RouteFlags::LOOKUP_TABLE, RouteFlags(3));
        assert!(NeighborState::PERMANENT.intersects(NeighborState::PERMANENT));
        assert!(!NeighborState::REACHABLE.intersects(NeighborState::STALE));
        assert_eq!(RouteTable::Main, RouteTable::Main);
        assert_eq!(RouteScope::Host, RouteScope::Host);
        assert_eq!(RouteKind::Unicast, RouteKind::Unicast);
        assert_eq!(RouteProtocol::Kernel, RouteProtocol::Kernel);
        assert_eq!(OperState::Up, OperState::Up);
        assert_eq!(DeviceType::Loopback, DeviceType::Loopback);
        assert_eq!(IpFamily::V4.prefix_limit(), 32);
        assert_eq!(IpFamily::V6.prefix_limit(), 128);
    }

    #[test]
    fn loopback_snapshot_is_consistent() {
        let snapshot = RouteSnapshot::loopback();
        let link = snapshot.link(1).expect("loopback link");
        assert_eq!(link.link_type, DeviceType::Loopback);
        assert_eq!(
            link.flags,
            LinkFlags::UP | LinkFlags::LOOPBACK | LinkFlags::RUNNING
        );
        assert_eq!(snapshot.addrs.len(), 2);
        assert_eq!(snapshot.routes.len(), 2);
        let v4 = RouteEntry::loopback_ipv4();
        assert_eq!(v4.table, RouteTable::Main);
        assert_eq!(v4.protocol, RouteProtocol::Kernel);
        assert_eq!(v4.scope, RouteScope::Host);
        assert_eq!(v4.route_type, RouteKind::Unicast);
        assert!(v4.prefix_matches(RouteIp::V4(Ipv4Addr::new(127, 0, 0, 1))));
        assert!(!v4.prefix_matches(RouteIp::V4(Ipv4Addr::new(128, 0, 0, 1))));
        let neighbor = RouteNeighbor::ipv4(1, Ipv4Addr::new(127, 0, 0, 1), MacAddr::ZERO);
        assert_eq!(neighbor.state, NeighborState::REACHABLE);
    }
}
