//! Neutral message/event socket transport.
//!
//! This module is the ABI-independent message socket used by the kernel
//! services. It owns the generic state behind one socket descriptor: the
//! protocol role selected at creation, bind/autobind bookkeeping, per-socket
//! bounded queues, multicast group membership, socket options and user-to-user
//! unicast/multicast delivery. Protocol-specific wire formats, constants and
//! request handlers live in the active ABI personality and register hooks
//! through [`set_request_handler`], [`set_bind_hook`] and
//! [`set_group_validator`]. Without an installed personality the transport is a
//! neutral queue: messages addressed to the kernel are accepted and discarded
//! and broadcasts reach only explicitly bound group subscribers.
//!
//! Each queue holds at most [`MAX_QUEUED_MESSAGES`] datagrams and
//! [`MAX_QUEUED_BYTES`] bytes; a message that would exceed either bound is
//! dropped and counted in the socket overflow counter. Sends are non-blocking:
//! unicast resolves the destination port id in the registry and multicast walks
//! sockets subscribed to the requested groups. Each queued datagram keeps
//! source port id, destination group mask and sender credentials for
//! `recvmsg(2)`.

#![allow(dead_code)]

mod hooks;
mod options;
mod queue;
pub mod route;
mod socket;

pub use hooks::{
    KernelRequestHandler, SocketBindHook, notify_bound, set_bind_hook, set_group_validator,
    set_request_handler,
};
pub use options::{MessageOption, MessageOption as NetlinkOption, MessageOptions};
pub use socket::{
    MAX_QUEUED_BYTES, MAX_QUEUED_MESSAGES, MessageReceived, MessageSocket, broadcast_group_message,
};

/// Protocol role selected when the message socket is created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageProtocol {
    /// Network inventory and route notifications.
    Inventory,
    /// Device lifecycle events.
    DeviceEvents,
    /// Generic control protocol.
    Control,
}

/// Protocol role selected by `socket(2)`; neutral alias kept for the public
/// transport surface.
pub type NetlinkProtocol = MessageProtocol;

/// Datagram semantics of the descriptor (raw or datagram framing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageSocketType {
    /// Raw framing.
    Raw,
    /// Datagram framing.
    Datagram,
}

/// Neutral alias for the descriptor framing mode.
pub type NetlinkSocketType = MessageSocketType;

impl MessageProtocol {
    pub(crate) const fn index(self) -> usize {
        match self {
            Self::Inventory => 0,
            Self::DeviceEvents => 1,
            Self::Control => 2,
        }
    }

    pub(crate) const COUNT: usize = 3;
}

#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
