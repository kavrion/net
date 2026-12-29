//! Neutral boolean message-socket options.

use kernel_core::KernelResult;

/// Boolean message-socket protocol options stored per socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageOption {
    /// Deliver source metadata with received datagrams.
    SourceInfo,
    /// Report broadcast delivery failures.
    BroadcastErrors,
    /// Suppress overflow notifications.
    SuppressOverflow,
    /// Observe all network namespaces.
    CrossNamespace,
    /// Return only the request header on ACK replies.
    CompactAck,
    /// Attach extended ACK metadata.
    ExtendedAck,
    /// Enable strict request checking.
    StrictCheck,
}

/// Neutral alias retained for the public service surface.
pub type NetlinkOption = MessageOption;

/// Stored boolean options shared by duplicate descriptors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MessageOptions {
    pub pktinfo: bool,
    pub broadcast_error: bool,
    pub no_enobufs: bool,
    pub listen_all_nsid: bool,
    pub cap_ack: bool,
    pub ext_ack: bool,
    pub strict_check: bool,
}

impl MessageOptions {
    pub(crate) fn set(&mut self, option: MessageOption, value: bool) -> KernelResult<()> {
        match option {
            MessageOption::SourceInfo => self.pktinfo = value,
            MessageOption::BroadcastErrors => self.broadcast_error = value,
            MessageOption::SuppressOverflow => self.no_enobufs = value,
            MessageOption::CrossNamespace => self.listen_all_nsid = value,
            MessageOption::CompactAck => self.cap_ack = value,
            MessageOption::ExtendedAck => self.ext_ack = value,
            MessageOption::StrictCheck => self.strict_check = value,
        }
        Ok(())
    }

    pub(crate) fn get(&self, option: MessageOption) -> KernelResult<bool> {
        Ok(match option {
            MessageOption::SourceInfo => self.pktinfo,
            MessageOption::BroadcastErrors => self.broadcast_error,
            MessageOption::SuppressOverflow => self.no_enobufs,
            MessageOption::CrossNamespace => self.listen_all_nsid,
            MessageOption::CompactAck => self.cap_ack,
            MessageOption::ExtendedAck => self.ext_ack,
            MessageOption::StrictCheck => self.strict_check,
        })
    }
}
