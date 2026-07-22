//! IPC (Inter-Process Communication) definitions for the Syro OS ABI
//!
//! This module defines the IPC protocol including messages,
//! channels, ports, and capabilities.

use crate::types::Pid;

/// IPC flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpcFlags {
    bits: u32,
}

impl IpcFlags {
    /// Empty flags
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Synchronous message
    pub const SYNC: Self = Self { bits: 1 << 0 };
    /// Reliable message (requires acknowledgment)
    pub const RELIABLE: Self = Self { bits: 1 << 1 };
    /// Broadcast message
    pub const BROADCAST: Self = Self { bits: 1 << 2 };
    /// Urgent message
    pub const URGENT: Self = Self { bits: 1 << 3 };
    /// Acknowledgment message
    pub const ACK: Self = Self { bits: 1 << 4 };
    /// Error message
    pub const ERROR: Self = Self { bits: 1 << 5 };
    /// Reply message
    pub const REPLY: Self = Self { bits: 1 << 6 };
    /// Request message
    pub const REQUEST: Self = Self { bits: 1 << 7 };

    /// Check if a flag is set
    pub fn has(&self, flag: Self) -> bool {
        (self.bits & flag.bits) != 0
    }

    /// Add a flag
    pub fn add(&mut self, flag: Self) {
        self.bits |= flag.bits;
    }

    /// Remove a flag
    pub fn remove(&mut self, flag: Self) {
        self.bits &= !flag.bits;
    }

    /// Check if synchronous
    pub fn is_sync(&self) -> bool {
        self.has(Self::SYNC)
    }

    /// Check if reliable
    pub fn is_reliable(&self) -> bool {
        self.has(Self::RELIABLE)
    }

    /// Check if broadcast
    pub fn is_broadcast(&self) -> bool {
        self.has(Self::BROADCAST)
    }

    /// Check if urgent
    pub fn is_urgent(&self) -> bool {
        self.has(Self::URGENT)
    }
}

impl Default for IpcFlags {
    fn default() -> Self {
        Self::empty()
    }
}

/// IPC priority
#[repr(u32)]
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

/// IPC Message
#[repr(C)]
#[derive(Debug, Clone)]
pub struct Message {
    /// Message ID
    pub id: u64,
    /// Sender PID
    pub sender: Pid,
    /// Receiver PID
    pub receiver: Pid,
    /// Message type (application-defined)
    pub message_type: u64,
    /// Message flags
    pub flags: IpcFlags,
    /// Message priority
    pub priority: IpcPriority,
    /// Message data length
    pub data_len: usize,
    /// Message data (flexible array)
    pub data: [u8; 0],
}

impl Message {
    /// Get the message payload as a slice.
    ///
    /// # Safety
    ///
    /// The caller must ensure that this header is followed by at least
    /// `data_len` initialized bytes for the lifetime of the returned slice.
    #[allow(
        unsafe_code,
        reason = "the documented flexible-payload contract requires raw slice construction"
    )]
    pub unsafe fn data(&self) -> &[u8] {
        // SAFETY: The caller guarantees that the flexible payload immediately
        // follows this header and is valid for `data_len` bytes.
        unsafe { core::slice::from_raw_parts(self.data.as_ptr(), self.data_len) }
    }

    /// Get the message payload as a mutable slice.
    ///
    /// # Safety
    ///
    /// The caller must ensure that this header is followed by at least
    /// `data_len` initialized bytes, exclusively borrowed for the lifetime of
    /// the returned slice.
    #[allow(
        unsafe_code,
        reason = "the documented flexible-payload contract requires raw mutable slice construction"
    )]
    pub unsafe fn data_mut(&mut self) -> &mut [u8] {
        // SAFETY: The caller guarantees that the flexible payload immediately
        // follows this header, is valid for `data_len` bytes, and is uniquely
        // borrowed for the returned slice.
        unsafe { core::slice::from_raw_parts_mut(self.data.as_mut_ptr(), self.data_len) }
    }

    /// Get the message payload as UTF-8.
    ///
    /// # Safety
    ///
    /// The caller must uphold the same payload-validity requirements as
    /// [`Self::data`].
    #[allow(
        unsafe_code,
        reason = "the documented flexible-payload contract is forwarded to data"
    )]
    pub unsafe fn as_str(&self) -> Option<&str> {
        // SAFETY: The method inherits the payload validity guarantee required
        // by `data` from its caller.
        unsafe { core::str::from_utf8(self.data()).ok() }
    }

    /// Check if the message is empty
    pub fn is_empty(&self) -> bool {
        self.data_len == 0
    }

    /// Check if the message is a reply
    pub fn is_reply(&self) -> bool {
        self.flags.has(IpcFlags::REPLY)
    }

    /// Check if the message is a request
    pub fn is_request(&self) -> bool {
        self.flags.has(IpcFlags::REQUEST)
    }
}

/// Channel
#[repr(C)]
#[derive(Debug, Clone)]
pub struct Channel {
    /// Channel ID
    pub id: u64,
    /// Channel flags
    pub flags: IpcFlags,
    /// Owner PID
    pub owner: Pid,
    /// Channel state
    pub state: ChannelState,
    /// Queue size
    pub queue_size: u32,
    /// Max queue size
    pub max_queue_size: u32,
}

/// Channel state
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelState {
    /// Channel is open
    Open = 0,
    /// Channel is closed
    Closed = 1,
    /// Channel is closing
    Closing = 2,
}

/// Port
#[repr(C)]
#[derive(Debug, Clone)]
pub struct Port {
    /// Port ID
    pub id: u64,
    /// Port name (null-terminated)
    pub name: [u8; 64],
    /// Owner PID
    pub owner: Pid,
    /// Port state
    pub state: PortState,
    /// Queue size
    pub queue_size: u32,
    /// Max queue size
    pub max_queue_size: u32,
}

impl Port {
    /// Get the port name as a string
    pub fn name_str(&self) -> &str {
        let len = self.name.iter().position(|&b| b == 0).unwrap_or(64);
        core::str::from_utf8(&self.name[..len]).unwrap_or("unknown")
    }
}

/// Port state
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortState {
    /// Port is active
    Active = 0,
    /// Port is inactive
    Inactive = 1,
    /// Port is closed
    Closed = 2,
}

/// Capability type
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    /// Send on channel
    ChannelSend = 0,
    /// Receive on channel
    ChannelReceive = 1,
    /// Send on port
    PortSend = 2,
    /// Receive on port
    PortReceive = 3,
    /// Create channel
    ChannelCreate = 4,
    /// Create port
    PortCreate = 5,
    /// IPC administration
    IpcAdmin = 6,
}

impl Capability {
    /// Get the capability name
    pub fn name(&self) -> &'static str {
        match self {
            Self::ChannelSend => "channel_send",
            Self::ChannelReceive => "channel_receive",
            Self::PortSend => "port_send",
            Self::PortReceive => "port_receive",
            Self::ChannelCreate => "channel_create",
            Self::PortCreate => "port_create",
            Self::IpcAdmin => "ipc_admin",
        }
    }

    /// Get the capability mask
    pub fn mask(&self) -> u64 {
        1 << (*self as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipc_flags() {
        let mut flags = IpcFlags::empty();
        assert!(!flags.is_sync());

        flags.add(IpcFlags::SYNC);
        assert!(flags.is_sync());

        flags.remove(IpcFlags::SYNC);
        assert!(!flags.is_sync());
    }

    #[test]
    fn test_ipc_priority() {
        assert!(IpcPriority::Low < IpcPriority::Normal);
        assert!(IpcPriority::Normal < IpcPriority::High);
        assert!(IpcPriority::High < IpcPriority::Critical);
    }

    #[test]
    fn test_message() {
        let message = Message {
            id: 1,
            sender: 100,
            receiver: 200,
            message_type: 42,
            flags: IpcFlags::REQUEST,
            priority: IpcPriority::High,
            data_len: 0,
            data: [],
        };

        assert_eq!(message.id, 1);
        assert_eq!(message.sender, 100);
        assert_eq!(message.receiver, 200);
        assert_eq!(message.message_type, 42);
        assert!(message.is_request());
        assert!(message.is_empty());
    }

    #[test]
    fn test_port_name() {
        let mut port = Port {
            id: 1,
            name: [0; 64],
            owner: 100,
            state: PortState::Active,
            queue_size: 0,
            max_queue_size: 64,
        };

        let name_bytes = b"test_port";
        port.name[..name_bytes.len()].copy_from_slice(name_bytes);

        assert_eq!(port.name_str(), "test_port");
    }

    #[test]
    fn test_capability() {
        assert_eq!(Capability::ChannelSend.name(), "channel_send");
        assert_eq!(Capability::ChannelCreate.name(), "channel_create");
        assert_eq!(Capability::ChannelSend.mask(), 1 << 0);
        assert_eq!(Capability::ChannelCreate.mask(), 1 << 4);
    }
}
