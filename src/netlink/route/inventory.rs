//! Route inventory, provider hook, default loopback and event broadcast hooks.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use kernel_core::sync::SpinLock;
use kernel_core::{KernelError, KernelResult};

use crate::addr::{Ipv4Addr, MacAddr};

use super::entries::{RouteEntry, RouteNeighbor};
use super::{
    AF_INET, AF_INET6, ARPHRD_ETHER, ARPHRD_LOOPBACK, IF_OPER_DOWN, IF_OPER_UNKNOWN, RT_SCOPE_HOST,
    RT_SCOPE_UNIVERSE,
};

pub const DEFAULT_LOOPBACK_IFINDEX: u32 = 1;
pub const DEFAULT_LOOPBACK_NAME: &str = "lo";
pub const DEFAULT_LOOPBACK_KIND: &str = "lo";
pub const DEFAULT_LOOPBACK_MTU: u32 = 65536;
pub const DEFAULT_LOOPBACK_TXQLEN: u32 = 1000;

/// Link flags of the default loopback interface (`up | loopback | running`).
const LOOPBACK_LINK_FLAGS: u32 = 0x1 | 0x8 | 0x40;
/// Link flags advertised by an Ethernet interface (`broadcast | multicast`).
const ETHERNET_LINK_FLAGS: u32 = 0x2 | 0x1000;

/// An IPv4 or IPv6 address stored in a route address entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteIp {
    V4(Ipv4Addr),
    V6([u8; 16]),
}

impl RouteIp {
    pub const LOOPBACK_V6: Self = Self::V6([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);

    pub const fn family(self) -> u8 {
        match self {
            Self::V4(_) => AF_INET,
            Self::V6(_) => AF_INET6,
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

    pub fn from_bytes(family: u8, bytes: &[u8]) -> KernelResult<Self> {
        match family {
            AF_INET if bytes.len() == 4 => Ok(Self::V4(Ipv4Addr::new(
                bytes[0], bytes[1], bytes[2], bytes[3],
            ))),
            AF_INET6 if bytes.len() == 16 => {
                let mut address = [0u8; 16];
                address.copy_from_slice(bytes);
                Ok(Self::V6(address))
            }
            AF_INET | AF_INET6 => Err(KernelError::InvalidArgument),
            _ => Err(KernelError::AddressFamilyNotSupported),
        }
    }
}

/// One link-layer interface entry in the route inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteLink {
    pub ifindex: u32,
    pub name: String,
    pub kind: String,
    pub link_type: u16,
    pub flags: u32,
    pub change: u32,
    pub mtu: u32,
    pub txqlen: u32,
    pub operstate: u8,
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
            link_type: ARPHRD_LOOPBACK,
            flags: LOOPBACK_LINK_FLAGS,
            change: 0,
            mtu: DEFAULT_LOOPBACK_MTU,
            txqlen: DEFAULT_LOOPBACK_TXQLEN,
            operstate: IF_OPER_UNKNOWN,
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
            link_type: ARPHRD_ETHER,
            flags: ETHERNET_LINK_FLAGS,
            change: 0,
            mtu: 1500,
            txqlen: 1000,
            operstate: IF_OPER_DOWN,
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
    pub scope: u8,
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
            scope: RT_SCOPE_UNIVERSE,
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
            scope: RT_SCOPE_UNIVERSE,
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
            scope: RT_SCOPE_HOST,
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
            scope: RT_SCOPE_HOST,
            flags: 0,
            label: String::from(DEFAULT_LOOPBACK_NAME),
            broadcast: None,
        }
    }
}

/// Complete link, address, route and neighbor snapshot served to the network
/// inventory provider.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteSnapshot {
    pub links: Vec<RouteLink>,
    pub addrs: Vec<RouteAddr>,
    pub routes: Vec<RouteEntry>,
    pub neighbors: Vec<RouteNeighbor>,
}

impl RouteSnapshot {
    /// Default inventory with `lo`, `127.0.0.1/8`, `::1/128` and loopback
    /// routes.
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

/// Dynamic inventory supplied by the kernel network service.
///
/// `snapshot` is required. The mutation methods default to `EOPNOTSUPP` so a
/// read-only provider reports honest errors for inventory mutations; a
/// provider backed by live NIC state can override the ones it supports.
pub trait RouteProvider: Send + Sync {
    fn snapshot(&self) -> RouteSnapshot;

    fn set_link_flags(&self, _ifindex: u32, _flags: u32) -> KernelResult<()> {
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

/// Wire encoders installed by the active ABI personality for route events.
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
