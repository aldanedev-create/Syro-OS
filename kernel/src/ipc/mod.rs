//! Inter-Process Communication (IPC) for the Syro OS kernel
//!
//! This module provides IPC mechanisms including:
//! - Message passing channels
//! - Port-based communication
//! - Capability-based security
//! - Synchronous and asynchronous messaging
//! - Shared memory support

pub mod capability;
pub mod channel;
pub mod message;
pub mod port;

use crate::process::Pid;
use alloc::vec::Vec;
use alloc::string::String;

/// IPC error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcError {
    /// Invalid channel ID
    InvalidChannel,
    /// Invalid port ID
    InvalidPort,
    /// Invalid capability
    InvalidCapability,
    /// Permission denied
    PermissionDenied,
    /// Channel is full
    ChannelFull,
    /// Channel is empty
    ChannelEmpty,
    /// Message too large
    MessageTooLarge,
    /// Invalid message
    InvalidMessage,
    /// Timeout occurred
    Timeout,
    /// Out of memory
    OutOfMemory,
    /// Channel closed
    ChannelClosed,
    /// Port closed
    PortClosed,
    /// Receiver not found
    ReceiverNotFound,
    /// Invalid address
    InvalidAddress,
}

impl core::fmt::Display for IpcError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidChannel => write!(f, "Invalid channel ID"),
            Self::InvalidPort => write!(f, "Invalid port ID"),
            Self::InvalidCapability => write!(f, "Invalid capability"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::ChannelFull => write!(f, "Channel is full"),
            Self::ChannelEmpty => write!(f, "Channel is empty"),
            Self::MessageTooLarge => write!(f, "Message too large"),
            Self::InvalidMessage => write!(f, "Invalid message"),
            Self::Timeout => write!(f, "Timeout occurred"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::ChannelClosed => write!(f, "Channel closed"),
            Self::PortClosed => write!(f, "Port closed"),
            Self::ReceiverNotFound => write!(f, "Receiver not found"),
            Self::InvalidAddress => write!(f, "Invalid address"),
        }
    }
}

/// IPC result type
pub type IpcResult<T> = core::result::Result<T, IpcError>;

/// IPC message priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IpcPriority {
    /// Low priority
    Low = 0,
    /// Normal priority
    Normal = 1,
    /// High priority
    High = 2,
    /// Critical priority
    Critical = 3,
}

impl Default for IpcPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// IPC message flags
#[derive(Debug, Clone, Copy)]
pub struct IpcFlags {
    /// Whether the message is synchronous
    pub synchronous: bool,
    /// Whether the message is reliable (requires acknowledgment)
    pub reliable: bool,
    /// Whether the message is a broadcast
    pub broadcast: bool,
    /// Whether the message is urgent
    pub urgent: bool,
}

impl IpcFlags {
    /// Create new IPC flags
    pub const fn new() -> Self {
        Self {
            synchronous: false,
            reliable: false,
            broadcast: false,
            urgent: false,
        }
    }

    /// Set synchronous flag
    pub const fn synchronous(mut self) -> Self {
        self.synchronous = true;
        self
    }

    /// Set reliable flag
    pub const fn reliable(mut self) -> Self {
        self.reliable = true;
        self
    }

    /// Set broadcast flag
    pub const fn broadcast(mut self) -> Self {
        self.broadcast = true;
        self
    }

    /// Set urgent flag
    pub const fn urgent(mut self) -> Self {
        self.urgent = true;
        self
    }

    /// Check if synchronous
    pub fn is_synchronous(&self) -> bool {
        self.synchronous
    }

    /// Check if reliable
    pub fn is_reliable(&self) -> bool {
        self.reliable
    }

    /// Check if broadcast
    pub fn is_broadcast(&self) -> bool {
        self.broadcast
    }

    /// Check if urgent
    pub fn is_urgent(&self) -> bool {
        self.urgent
    }
}

impl Default for IpcFlags {
    fn default() -> Self {
        Self::new()
    }
}

/// IPC statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct IpcStats {
    /// Number of messages sent
    pub messages_sent: u64,
    /// Number of messages received
    pub messages_received: u64,
    /// Number of messages dropped
    pub messages_dropped: u64,
    /// Total bytes sent
    pub bytes_sent: u64,
    /// Total bytes received
    pub bytes_received: u64,
    /// Number of channels created
    pub channels_created: u64,
    /// Number of channels destroyed
    pub channels_destroyed: u64,
    /// Number of ports created
    pub ports_created: u64,
    /// Number of ports destroyed
    pub ports_destroyed: u64,
}

/// Global IPC statistics
static mut IPC_STATS: IpcStats = IpcStats {
    messages_sent: 0,
    messages_received: 0,
    messages_dropped: 0,
    bytes_sent: 0,
    bytes_received: 0,
    channels_created: 0,
    channels_destroyed: 0,
    ports_created: 0,
    ports_destroyed: 0,
};

/// Initialize IPC subsystem
pub fn init() {
    // Initialize capability system
    capability::init();

    // Initialize channel system
    channel::init();

    // Initialize port system
    port::init();

    // Initialize message system
    message::init();

    log::debug!("IPC subsystem initialized");
}

/// Get IPC statistics
pub fn stats() -> IpcStats {
    unsafe { IPC_STATS }
}

/// Update IPC statistics
pub fn update_stats<F>(f: F)
where
    F: FnOnce(&mut IpcStats),
{
    unsafe {
        f(&mut IPC_STATS);
    }
}

/// IPC endpoint identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IpcEndpoint {
    /// Process ID
    pub pid: Pid,
    /// Endpoint ID (channel or port)
    pub id: u64,
    /// Endpoint type
    pub endpoint_type: IpcEndpointType,
}

impl IpcEndpoint {
    /// Create a new IPC endpoint
    pub const fn new(pid: Pid, id: u64, endpoint_type: IpcEndpointType) -> Self {
        Self {
            pid,
            id,
            endpoint_type,
        }
    }

    /// Create a channel endpoint
    pub const fn channel(pid: Pid, id: u64) -> Self {
        Self {
            pid,
            id,
            endpoint_type: IpcEndpointType::Channel,
        }
    }

    /// Create a port endpoint
    pub const fn port(pid: Pid, id: u64) -> Self {
        Self {
            pid,
            id,
            endpoint_type: IpcEndpointType::Port,
        }
    }
}

/// IPC endpoint type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcEndpointType {
    /// Channel endpoint
    Channel,
    /// Port endpoint
    Port,
}

impl core::fmt::Display for IpcEndpointType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Channel => write!(f, "channel"),
            Self::Port => write!(f, "port"),
        }
    }
}

/// IPC message handler trait
pub trait IpcHandler: Send + Sync {
    /// Handle an IPC message
    fn handle_message(&self, message: &message::Message) -> IpcResult<message::Message>;
}

/// IPC message filter
#[derive(Debug, Clone)]
pub struct IpcFilter {
    /// Sender PID (None = any)
    pub sender_pid: Option<Pid>,
    /// Message type (None = any)
    pub message_type: Option<u64>,
    /// Message priority (None = any)
    pub priority: Option<IpcPriority>,
    /// Message flags (None = any)
    pub flags: Option<IpcFlags>,
}

impl IpcFilter {
    /// Create a new IPC filter
    pub const fn new() -> Self {
        Self {
            sender_pid: None,
            message_type: None,
            priority: None,
            flags: None,
        }
    }

    /// Filter by sender PID
    pub fn sender(mut self, pid: Pid) -> Self {
        self.sender_pid = Some(pid);
        self
    }

    /// Filter by message type
    pub fn message_type(mut self, msg_type: u64) -> Self {
        self.message_type = Some(msg_type);
        self
    }

    /// Filter by priority
    pub fn priority(mut self, priority: IpcPriority) -> Self {
        self.priority = Some(priority);
        self
    }

    /// Filter by flags
    pub fn flags(mut self, flags: IpcFlags) -> Self {
        self.flags = Some(flags);
        self
    }

    /// Check if a message matches the filter
    pub fn matches(&self, message: &message::Message) -> bool {
        if let Some(pid) = self.sender_pid {
            if message.sender != pid {
                return false;
            }
        }

        if let Some(msg_type) = self.message_type {
            if message.message_type != msg_type {
                return false;
            }
        }

        if let Some(priority) = self.priority {
            if message.priority != priority {
                return false;
            }
        }

        if let Some(flags) = self.flags {
            if message.flags != flags {
                return false;
            }
        }

        true
    }
}

impl Default for IpcFilter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipc_flags() {
        let flags = IpcFlags::new()
            .synchronous()
            .reliable()
            .urgent();

        assert!(flags.is_synchronous());
        assert!(flags.is_reliable());
        assert!(!flags.is_broadcast());
        assert!(flags.is_urgent());
    }

    #[test]
    fn test_ipc_endpoint() {
        let endpoint = IpcEndpoint::channel(1, 100);
        assert_eq!(endpoint.pid, 1);
        assert_eq!(endpoint.id, 100);
        assert_eq!(endpoint.endpoint_type, IpcEndpointType::Channel);
    }

    #[test]
    fn test_ipc_filter() {
        let filter = IpcFilter::new()
            .sender(1)
            .message_type(42)
            .priority(IpcPriority::High);

        assert_eq!(filter.sender_pid, Some(1));
        assert_eq!(filter.message_type, Some(42));
        assert_eq!(filter.priority, Some(IpcPriority::High));
    }
}