//! Protocol hooks installed by the active ABI personality.
//!
//! The neutral transport carries no wire constants or ABI-specific semantics.
//! The compatibility layer registers the request dispatcher, group policy and
//! bind observer for its protocol roles when the personality activates.

use kernel_core::KernelResult;
use kernel_core::sync::SpinLock;

use super::MessageProtocol;
use super::socket::MessageSocket;

/// Handle one datagram addressed to the kernel for a protocol role.
///
/// The handler receives the sending socket, its bound port id and the raw
/// payload. Replies are queued back on the socket with
/// [`MessageSocket::queue_kernel_reply`]. Returns the original payload length
/// on success, matching `sendto(2)` semantics.
pub type KernelRequestHandler = fn(&MessageSocket, u32, &[u8]) -> KernelResult<usize>;

/// Observer invoked after a successful bind on a message socket.
pub type SocketBindHook = fn(&MessageSocket, u32);

/// Policy predicate validating a group mask for a protocol role.
pub type GroupValidator = fn(MessageProtocol, u32) -> bool;

static REQUEST_HANDLERS: SpinLock<[Option<KernelRequestHandler>; MessageProtocol::COUNT]> =
    SpinLock::new([None; MessageProtocol::COUNT]);
static BIND_HOOKS: SpinLock<[Option<SocketBindHook>; MessageProtocol::COUNT]> =
    SpinLock::new([None; MessageProtocol::COUNT]);
static GROUP_VALIDATOR: SpinLock<Option<GroupValidator>> = SpinLock::new(None);

/// Install the kernel-request dispatcher for `protocol`.
pub fn set_request_handler(protocol: MessageProtocol, handler: KernelRequestHandler) {
    REQUEST_HANDLERS.lock()[protocol.index()] = Some(handler);
}

/// Install the post-bind observer for `protocol`.
pub fn set_bind_hook(protocol: MessageProtocol, hook: SocketBindHook) {
    BIND_HOOKS.lock()[protocol.index()] = Some(hook);
}

/// Install the group mask validator shared by every protocol role.
pub fn set_group_validator(validator: GroupValidator) {
    *GROUP_VALIDATOR.lock() = Some(validator);
}

pub(crate) fn request_handler(protocol: MessageProtocol) -> Option<KernelRequestHandler> {
    REQUEST_HANDLERS.lock()[protocol.index()]
}

pub(crate) fn groups_allowed(protocol: MessageProtocol, groups: u32) -> bool {
    match *GROUP_VALIDATOR.lock() {
        Some(validator) => validator(protocol, groups),
        None => true,
    }
}

/// Notify the protocol bind observer after a socket bind succeeds.
pub fn notify_bound(socket: &MessageSocket, groups: u32) {
    let hook = BIND_HOOKS.lock()[socket.protocol().index()];
    if let Some(hook) = hook {
        hook(socket, groups);
    }
}
