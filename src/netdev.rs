//! Network device abstraction.

use kernel_core::{KernelError, KernelResult};

use crate::addr::MacAddr;

/// Device capability and state flags as typed bits.
///
/// Bit positions are Kavrion-internal and are not a userspace ABI encoding;
/// compatibility layers translate them to their own wire flag layouts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetdevFlags(pub u32);

impl NetdevFlags {
    const BIT_BASE: u32 = 24;
    pub const UP: Self = Self(1 << Self::BIT_BASE);
    pub const BROADCAST: Self = Self(1 << (Self::BIT_BASE + 1));
    pub const LOOPBACK: Self = Self(1 << (Self::BIT_BASE + 2));
    pub const RUNNING: Self = Self(1 << (Self::BIT_BASE + 3));
    pub const NOARP: Self = Self(1 << (Self::BIT_BASE + 4));
    pub const MULTICAST: Self = Self(1 << (Self::BIT_BASE + 5));

    pub const fn empty() -> Self {
        Self(0)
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

impl core::ops::BitOr for NetdevFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl core::ops::BitOrAssign for NetdevFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// A network interface.
pub trait NetDevice: Send + Sync {
    fn name(&self) -> &str;
    fn mac(&self) -> MacAddr;
    fn mtu(&self) -> usize;
    fn flags(&self) -> NetdevFlags;

    fn is_up(&self) -> bool {
        self.flags().contains(NetdevFlags::UP)
    }

    fn set_up(&self, _up: bool) -> KernelResult<()> {
        Err(KernelError::NotSupported)
    }

    /// Transmit a complete L2 frame.
    fn send(&self, _frame: &[u8]) -> KernelResult<()> {
        Err(KernelError::NotSupported)
    }

    /// Receive one frame; `Ok(None)` means the queue is empty.
    fn recv(&self, _buf: &mut [u8]) -> KernelResult<Option<usize>> {
        Err(KernelError::NotSupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_compose_as_disjoint_internal_bits() {
        let flags = NetdevFlags::UP | NetdevFlags::RUNNING;
        assert!(flags.contains(NetdevFlags::UP));
        assert!(flags.contains(NetdevFlags::RUNNING));
        assert!(!flags.contains(NetdevFlags::LOOPBACK));
        assert_eq!(
            flags.bits(),
            NetdevFlags::UP.bits() | NetdevFlags::RUNNING.bits()
        );
        let all = [
            NetdevFlags::UP,
            NetdevFlags::BROADCAST,
            NetdevFlags::LOOPBACK,
            NetdevFlags::RUNNING,
            NetdevFlags::NOARP,
            NetdevFlags::MULTICAST,
        ];
        for (index, left) in all.iter().enumerate() {
            assert!(left.bits().is_power_of_two());
            for right in &all[index + 1..] {
                assert_eq!(left.bits() & right.bits(), 0);
            }
        }
    }
}
