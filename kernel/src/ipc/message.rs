//! IPC Message definitions and handling
//!
//! This module provides the core message structures and utilities
//! for IPC communication.

use crate::process::Pid;
use crate::ipc::{IpcPriority, IpcFlags};
use alloc::vec::Vec;
use alloc::string::String;

/// Message ID type
pub type MessageId = u64;

/// Message structure
#[derive(Debug, Clone)]
pub struct Message {
    /// Message ID
    pub id: MessageId,
    /// Sender process ID
    pub sender: Pid,
    /// Receiver process ID
    pub receiver: Pid,
    /// Message type (application-defined)
    pub message_type: u64,
    /// Message flags
    pub flags: MessageFlags,
    /// Message priority
    pub priority: IpcPriority,
    /// Message data
    pub data: Vec<u8>,
    /// Message timestamp (when sent)
    pub timestamp: u64,
    /// Message sequence number
    pub sequence: u64,
    /// Message size
    pub size: usize,
    /// Message metadata
    pub metadata: MessageMetadata,
}

impl Message {
    /// Create a new message
    pub fn new(
        sender: Pid,
        receiver: Pid,
        message_type: u64,
        flags: MessageFlags,
        data: Vec<u8>,
    ) -> Self {
        Self {
            id: 0,
            sender,
            receiver,
            message_type,
            flags,
            priority: IpcPriority::Normal,
            data,
            timestamp: crate::arch::rdtsc(),
            sequence: 0,
            size: 0,
            metadata: MessageMetadata::new(),
        }
    }

    /// Create a new message with priority
    pub fn with_priority(
        sender: Pid,
        receiver: Pid,
        message_type: u64,
        priority: IpcPriority,
        data: Vec<u8>,
    ) -> Self {
        let mut msg = Self::new(sender, receiver, message_type, MessageFlags::empty(), data);
        msg.priority = priority;
        msg
    }

    /// Create a new message with flags
    pub fn with_flags(
        sender: Pid,
        receiver: Pid,
        message_type: u64,
        flags: MessageFlags,
        data: Vec<u8>,
    ) -> Self {
        Self::new(sender, receiver, message_type, flags, data)
    }

    /// Set the message ID
    pub fn with_id(mut self, id: MessageId) -> Self {
        self.id = id;
        self
    }

    /// Set the sequence number
    pub fn with_sequence(mut self, sequence: u64) -> Self {
        self.sequence = sequence;
        self
    }

    /// Get the message size
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// Get the message as a string (UTF-8)
    pub fn as_str(&self) -> Option<&str> {
        core::str::from_utf8(&self.data).ok()
    }

    /// Get the message as a string (lossy)
    pub fn as_string_lossy(&self) -> alloc::string::String {
        String::from_utf8_lossy(&self.data).into_owned()
    }

    /// Check if the message is empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Check if the message is a reply
    pub fn is_reply(&self) -> bool {
        self.flags.contains(MessageFlags::REPLY)
    }

    /// Check if the message is a request
    pub fn is_request(&self) -> bool {
        self.flags.contains(MessageFlags::REQUEST)
    }

    /// Check if the message is a notification
    pub fn is_notification(&self) -> bool {
        self.flags.contains(MessageFlags::NOTIFICATION)
    }
}

impl Default for Message {
    fn default() -> Self {
        Self::new(0, 0, 0, MessageFlags::empty(), Vec::new())
    }
}

/// Message flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageFlags {
    bits: u32,
}

impl MessageFlags {
    /// Empty flags
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Request flag
    pub const REQUEST: Self = Self { bits: 1 << 0 };
    /// Reply flag
    pub const REPLY: Self = Self { bits: 1 << 1 };
    /// Notification flag
    pub const NOTIFICATION: Self = Self { bits: 1 << 2 };
    /// Acknowledgment flag
    pub const ACK: Self = Self { bits: 1 << 3 };
    /// Error flag
    pub const ERROR: Self = Self { bits: 1 << 4 };
    /// Broadcast flag
    pub const BROADCAST: Self = Self { bits: 1 << 5 };
    /// Reliable flag
    pub const RELIABLE: Self = Self { bits: 1 << 6 };
    /// Urgent flag
    pub const URGENT: Self = Self { bits: 1 << 7 };

    /// Check if a flag is set
    pub fn contains(&self, flag: Self) -> bool {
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

    /// Toggle a flag
    pub fn toggle(&mut self, flag: Self) {
        self.bits ^= flag.bits;
    }
}

impl core::ops::BitOr for MessageFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self {
            bits: self.bits | rhs.bits,
        }
    }
}

/// Message metadata
#[derive(Debug, Clone, Default)]
pub struct MessageMetadata {
    /// Message priority
    pub priority: IpcPriority,
    /// Message flags
    pub flags: MessageFlags,
    /// Message type (application-defined)
    pub message_type: u64,
    /// Sender process ID
    pub sender: Pid,
    /// Receiver process ID
    pub receiver: Pid,
    /// Message timestamp
    pub timestamp: u64,
    /// Message size
    pub size: usize,
    /// Message sequence number
    pub sequence: u64,
}

impl MessageMetadata {
    /// Create new message metadata
    pub fn new() -> Self {
        Self {
            priority: IpcPriority::Normal,
            flags: MessageFlags::empty(),
            message_type: 0,
            sender: 0,
            receiver: 0,
            timestamp: 0,
            size: 0,
            sequence: 0,
        }
    }
}

/// Message builder for easier construction
#[derive(Debug, Clone)]
pub struct MessageBuilder {
    sender: Pid,
    receiver: Pid,
    message_type: u64,
    flags: MessageFlags,
    priority: IpcPriority,
    data: Vec<u8>,
    metadata: MessageMetadata,
}

impl MessageBuilder {
    /// Create a new message builder
    pub fn new(sender: Pid, receiver: Pid) -> Self {
        Self {
            sender,
            receiver,
            message_type: 0,
            flags: MessageFlags::empty(),
            priority: IpcPriority::Normal,
            data: Vec::new(),
            metadata: MessageMetadata::new(),
        }
    }

    /// Set the message type
    pub fn message_type(mut self, msg_type: u64) -> Self {
        self.message_type = msg_type;
        self
    }

    /// Add a flag
    pub fn flag(mut self, flag: MessageFlags) -> Self {
        self.flags.add(flag);
        self
    }

    /// Set the priority
    pub fn priority(mut self, priority: IpcPriority) -> Self {
        self.priority = priority;
        self
    }

    /// Set the data
    pub fn data(mut self, data: Vec<u8>) -> Self {
        self.data = data;
        self
    }

    /// Set the data from a string
    pub fn data_str(mut self, s: &str) -> Self {
        self.data = s.as_bytes().to_vec();
        self
    }

    /// Build the message
    pub fn build(self) -> Message {
        let mut msg = Message::new(
            self.sender,
            self.receiver,
            self.message_type,
            self.flags,
            self.data,
        );
        msg.priority = self.priority;
        msg.metadata = self.metadata;
        msg
    }
}

/// Message queue for storing messages
#[derive(Debug, Clone)]
pub struct MessageQueue {
    /// Messages in the queue
    messages: Vec<Message>,
    /// Maximum queue size
    max_size: usize,
}

impl MessageQueue {
    /// Create a new message queue
    pub const fn new() -> Self {
        Self {
            messages: Vec::new(),
            max_size: 64,
        }
    }

    /// Create a new message queue with max size
    pub const fn with_max_size(max_size: usize) -> Self {
        Self {
            messages: Vec::new(),
            max_size,
        }
    }

    /// Add a message to the queue
    pub fn push(&mut self, message: Message) -> bool {
        if self.messages.len() >= self.max_size {
            return false;
        }
        self.messages.push(message);
        true
    }

    /// Pop a message from the queue
    pub fn pop(&mut self) -> Option<Message> {
        self.messages.pop()
    }

    /// Peek at the next message
    pub fn peek(&self) -> Option<&Message> {
        self.messages.last()
    }

    /// Get the number of messages
    pub fn len(&self) -> usize {
        self.messages.len()
    }

    /// Check if the queue is empty
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    /// Check if the queue is full
    pub fn is_full(&self) -> bool {
        self.messages.len() >= self.max_size
    }

    /// Clear all messages
    pub fn clear(&mut self) {
        self.messages.clear();
    }

    /// Get all messages
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// Filter messages by type
    pub fn filter_by_type(&self, msg_type: u64) -> Vec<&Message> {
        self.messages
            .iter()
            .filter(|m| m.message_type == msg_type)
            .collect()
    }

    /// Filter messages by sender
    pub fn filter_by_sender(&self, sender: Pid) -> Vec<&Message> {
        self.messages
            .iter()
            .filter(|m| m.sender == sender)
            .collect()
    }
}

impl Default for MessageQueue {
    fn default() -> Self {
        Self::new()
    }
}

/// Initialize message system
pub fn init() {
    log::debug!("Message system initialized");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_new() {
        let msg = Message::new(1, 2, 42, MessageFlags::REQUEST, vec![1, 2, 3]);
        assert_eq!(msg.sender, 1);
        assert_eq!(msg.receiver, 2);
        assert_eq!(msg.message_type, 42);
        assert!(msg.flags.contains(MessageFlags::REQUEST));
        assert_eq!(msg.data, vec![1, 2, 3]);
    }

    #[test]
    fn test_message_flags() {
        let mut flags = MessageFlags::empty();
        assert_eq!(flags.bits, 0);

        flags.add(MessageFlags::REQUEST);
        assert!(flags.contains(MessageFlags::REQUEST));

        flags.add(MessageFlags::REPLY);
        assert!(flags.contains(MessageFlags::REQUEST));
        assert!(flags.contains(MessageFlags::REPLY));

        flags.remove(MessageFlags::REQUEST);
        assert!(!flags.contains(MessageFlags::REQUEST));
        assert!(flags.contains(MessageFlags::REPLY));
    }

    #[test]
    fn test_message_builder() {
        let msg = MessageBuilder::new(1, 2)
            .message_type(42)
            .flag(MessageFlags::REQUEST)
            .priority(IpcPriority::High)
            .data_str("Hello, world!")
            .build();

        assert_eq!(msg.sender, 1);
        assert_eq!(msg.receiver, 2);
        assert_eq!(msg.message_type, 42);
        assert!(msg.flags.contains(MessageFlags::REQUEST));
        assert_eq!(msg.priority, IpcPriority::High);
        assert_eq!(msg.as_str(), Some("Hello, world!"));
    }

    #[test]
    fn test_message_queue() {
        let mut queue = MessageQueue::with_max_size(3);
        assert!(queue.is_empty());

        let msg1 = Message::new(1, 2, 0, MessageFlags::empty(), vec![]);
        let msg2 = Message::new(1, 2, 1, MessageFlags::empty(), vec![]);

        assert!(queue.push(msg1));
        assert!(queue.push(msg2));
        assert_eq!(queue.len(), 2);

        let popped = queue.pop().unwrap();
        assert_eq!(popped.message_type, 1);
    }
}