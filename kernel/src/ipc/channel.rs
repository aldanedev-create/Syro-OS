//! IPC Channels for message passing
//!
//! This module provides channel-based communication between processes.
//! Channels are bidirectional and support both synchronous and
//! asynchronous messaging.

use crate::process::Pid;
use crate::ipc::{IpcResult, IpcError, IpcPriority, IpcFlags, IpcStats};
use crate::ipc::message::Message;
use crate::ipc::capability::{CapabilityType, has_capability};
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use spin::Mutex;
use lazy_static::lazy_static;
use alloc::vec::Vec;

/// Channel ID type
pub type ChannelId = u64;

/// Channel state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelState {
    /// Channel is open and active
    Open,
    /// Channel is closed
    Closed,
    /// Channel is in the process of closing
    Closing,
}

/// Channel message entry
#[derive(Debug, Clone)]
pub struct ChannelEntry {
    /// The message
    pub message: Message,
    /// Whether the message has been read
    pub read: bool,
    /// Whether the message has been acknowledged
    pub acknowledged: bool,
}

/// IPC Channel
pub struct Channel {
    /// Channel ID
    pub id: ChannelId,
    /// Channel name
    pub name: alloc::string::String,
    /// Channel state
    pub state: ChannelState,
    /// Owner process ID
    pub owner: Pid,
    /// Message queue
    pub queue: VecDeque<ChannelEntry>,
    /// Maximum queue size
    pub max_queue_size: usize,
    /// Number of messages sent
    pub messages_sent: u64,
    /// Number of messages received
    pub messages_received: u64,
    /// Creation time
    pub created_at: u64,
}

impl Channel {
    /// Create a new channel
    pub fn new(id: ChannelId, owner: Pid, name: &str) -> Self {
        Self {
            id,
            name: name.into(),
            state: ChannelState::Open,
            owner,
            queue: VecDeque::new(),
            max_queue_size: 64,
            messages_sent: 0,
            messages_received: 0,
            created_at: crate::arch::rdtsc(),
        }
    }

    /// Send a message through the channel
    pub fn send(&mut self, message: Message) -> IpcResult<()> {
        if self.state == ChannelState::Closed {
            return Err(IpcError::ChannelClosed);
        }

        // Check queue size
        if self.queue.len() >= self.max_queue_size {
            return Err(IpcError::ChannelFull);
        }

        // Add message to queue
        let entry = ChannelEntry {
            message,
            read: false,
            acknowledged: false,
        };
        self.queue.push_back(entry);
        self.messages_sent += 1;

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.messages_sent += 1;
            stats.bytes_sent += message.data.len() as u64;
        });

        Ok(())
    }

    /// Receive a message from the channel
    pub fn receive(&mut self) -> IpcResult<Message> {
        if self.state == ChannelState::Closed {
            return Err(IpcError::ChannelClosed);
        }

        // Find first unread message
        let index = self.queue.iter().position(|e| !e.read);

        let entry = if let Some(idx) = index {
            self.queue.remove(idx)
        } else {
            return Err(IpcError::ChannelEmpty);
        };

        self.messages_received += 1;

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.messages_received += 1;
            stats.bytes_received += entry.message.data.len() as u64;
        });

        Ok(entry.message)
    }

    /// Peek at the next message without removing it
    pub fn peek(&self) -> Option<&Message> {
        self.queue
            .iter()
            .find(|e| !e.read)
            .map(|e| &e.message)
    }

    /// Acknowledge a message
    pub fn acknowledge(&mut self, message_id: u64) -> IpcResult<()> {
        for entry in &mut self.queue {
            if entry.message.id == message_id && !entry.acknowledged {
                entry.acknowledged = true;
                return Ok(());
            }
        }
        Err(IpcError::InvalidMessage)
    }

    /// Get the number of pending messages
    pub fn pending_messages(&self) -> usize {
        self.queue.iter().filter(|e| !e.read).count()
    }

    /// Get the total number of messages in the queue
    pub fn queue_size(&self) -> usize {
        self.queue.len()
    }

    /// Check if the channel is empty
    pub fn is_empty(&self) -> bool {
        self.pending_messages() == 0
    }

    /// Check if the channel is full
    pub fn is_full(&self) -> bool {
        self.queue.len() >= self.max_queue_size
    }

    /// Close the channel
    pub fn close(&mut self) {
        self.state = ChannelState::Closed;
    }

    /// Check if the channel is open
    pub fn is_open(&self) -> bool {
        self.state == ChannelState::Open
    }
}

/// Channel manager
pub struct ChannelManager {
    /// All channels
    channels: Vec<Option<Channel>>,
    /// Next channel ID
    next_id: ChannelId,
}

impl ChannelManager {
    /// Create a new channel manager
    pub const fn new() -> Self {
        Self {
            channels: Vec::new(),
            next_id: 1,
        }
    }

    /// Create a new channel
    pub fn create_channel(&mut self, owner: Pid, name: &str) -> ChannelId {
        // Check capability
        if !has_capability(owner, CapabilityType::ChannelCreate) {
            return 0;
        }

        let id = self.next_id;
        self.next_id += 1;

        let channel = Channel::new(id, owner, name);
        self.channels.push(Some(channel));

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.channels_created += 1;
        });

        id
    }

    /// Destroy a channel
    pub fn destroy_channel(&mut self, id: ChannelId) -> IpcResult<()> {
        let index = id as usize - 1;
        if index >= self.channels.len() {
            return Err(IpcError::InvalidChannel);
        }

        if self.channels[index].is_none() {
            return Err(IpcError::InvalidChannel);
        }

        // Close the channel
        if let Some(ref mut channel) = self.channels[index] {
            channel.close();
        }

        self.channels[index] = None;

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.channels_destroyed += 1;
        });

        Ok(())
    }

    /// Get a channel by ID
    pub fn get_channel(&self, id: ChannelId) -> Option<&Channel> {
        let index = id as usize - 1;
        if index < self.channels.len() {
            self.channels[index].as_ref()
        } else {
            None
        }
    }

    /// Get a mutable channel by ID
    pub fn get_channel_mut(&mut self, id: ChannelId) -> Option<&mut Channel> {
        let index = id as usize - 1;
        if index < self.channels.len() {
            self.channels[index].as_mut()
        } else {
            None
        }
    }

    /// Send a message through a channel
    pub fn send_message(&mut self, id: ChannelId, message: Message) -> IpcResult<()> {
        // Check capability
        if !has_capability(message.sender, CapabilityType::ChannelSend) {
            return Err(IpcError::PermissionDenied);
        }

        let channel = self.get_channel_mut(id)
            .ok_or(IpcError::InvalidChannel)?;

        // Check if sender has permission to send to this channel
        if !has_capability_with_target(
            message.sender,
            CapabilityType::ChannelSend,
            channel.owner,
            id,
        ) {
            return Err(IpcError::PermissionDenied);
        }

        channel.send(message)
    }

    /// Receive a message from a channel
    pub fn receive_message(&mut self, id: ChannelId, receiver: Pid) -> IpcResult<Message> {
        // Check capability
        if !has_capability(receiver, CapabilityType::ChannelReceive) {
            return Err(IpcError::PermissionDenied);
        }

        let channel = self.get_channel_mut(id)
            .ok_or(IpcError::InvalidChannel)?;

        // Check if receiver has permission to receive from this channel
        if !has_capability_with_target(
            receiver,
            CapabilityType::ChannelReceive,
            channel.owner,
            id,
        ) {
            return Err(IpcError::PermissionDenied);
        }

        channel.receive()
    }

    /// Get channel information
    pub fn channel_info(&self, id: ChannelId) -> Option<ChannelInfo> {
        let channel = self.get_channel(id)?;

        Some(ChannelInfo {
            id: channel.id,
            name: channel.name.clone(),
            state: channel.state,
            owner: channel.owner,
            pending_messages: channel.pending_messages(),
            queue_size: channel.queue_size(),
            messages_sent: channel.messages_sent,
            messages_received: channel.messages_received,
            created_at: channel.created_at,
        })
    }

    /// Get all channels
    pub fn channels(&self) -> Vec<&Channel> {
        self.channels
            .iter()
            .filter_map(|c| c.as_ref())
            .collect()
    }

    /// Get channels owned by a process
    pub fn channels_by_owner(&self, owner: Pid) -> Vec<&Channel> {
        self.channels
            .iter()
            .filter_map(|c| c.as_ref())
            .filter(|c| c.owner == owner)
            .collect()
    }
}

/// Channel information
#[derive(Debug, Clone)]
pub struct ChannelInfo {
    /// Channel ID
    pub id: ChannelId,
    /// Channel name
    pub name: alloc::string::String,
    /// Channel state
    pub state: ChannelState,
    /// Owner process ID
    pub owner: Pid,
    /// Number of pending messages
    pub pending_messages: usize,
    /// Queue size
    pub queue_size: usize,
    /// Messages sent
    pub messages_sent: u64,
    /// Messages received
    pub messages_received: u64,
    /// Creation time
    pub created_at: u64,
}

/// Global channel manager
lazy_static! {
    static ref CHANNEL_MANAGER: Mutex<ChannelManager> =
        Mutex::new(ChannelManager::new());
}

/// Initialize channel system
pub fn init() {
    // Create initial channels
    {
        let mut manager = CHANNEL_MANAGER.lock();

        // Create system channel
        let system_channel = manager.create_channel(0, "system");
        log::debug!("System channel created: {}", system_channel);

        // Create kernel channel
        let kernel_channel = manager.create_channel(0, "kernel");
        log::debug!("Kernel channel created: {}", kernel_channel);
    }

    log::debug!("Channel system initialized");
}

/// Create a new channel
pub fn create_channel(owner: Pid, name: &str) -> ChannelId {
    CHANNEL_MANAGER.lock().create_channel(owner, name)
}

/// Destroy a channel
pub fn destroy_channel(id: ChannelId) -> IpcResult<()> {
    CHANNEL_MANAGER.lock().destroy_channel(id)
}

/// Send a message through a channel
pub fn send_message(id: ChannelId, message: Message) -> IpcResult<()> {
    CHANNEL_MANAGER.lock().send_message(id, message)
}

/// Receive a message from a channel
pub fn receive_message(id: ChannelId, receiver: Pid) -> IpcResult<Message> {
    CHANNEL_MANAGER.lock().receive_message(id, receiver)
}

/// Get channel information
pub fn channel_info(id: ChannelId) -> Option<ChannelInfo> {
    CHANNEL_MANAGER.lock().channel_info(id)
}

/// Get all channels
pub fn channels() -> Vec<ChannelInfo> {
    CHANNEL_MANAGER
        .lock()
        .channels()
        .iter()
        .map(|c| ChannelInfo {
            id: c.id,
            name: c.name.clone(),
            state: c.state,
            owner: c.owner,
            pending_messages: c.pending_messages(),
            queue_size: c.queue_size(),
            messages_sent: c.messages_sent,
            messages_received: c.messages_received,
            created_at: c.created_at,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::message::{Message, MessageFlags};

    #[test]
    fn test_channel_new() {
        let channel = Channel::new(1, 0, "test");
        assert_eq!(channel.id, 1);
        assert_eq!(channel.owner, 0);
        assert_eq!(channel.name, "test");
        assert_eq!(channel.state, ChannelState::Open);
        assert_eq!(channel.pending_messages(), 0);
    }

    #[test]
    fn test_channel_send_receive() {
        let mut channel = Channel::new(1, 0, "test");

        let message = Message::new(0, 1, 42, MessageFlags::empty(), vec![1, 2, 3]);

        assert!(channel.send(message.clone()).is_ok());
        assert_eq!(channel.pending_messages(), 1);

        let received = channel.receive().unwrap();
        assert_eq!(received.id, message.id);
        assert_eq!(received.message_type, 42);
        assert_eq!(received.data, vec![1, 2, 3]);
    }

    #[test]
    fn test_channel_full() {
        let mut channel = Channel::new(1, 0, "test");
        channel.max_queue_size = 2;

        let message = Message::new(0, 1, 0, MessageFlags::empty(), vec![]);

        assert!(channel.send(message.clone()).is_ok());
        assert!(channel.send(message.clone()).is_ok());
        assert!(channel.send(message).is_err());
    }
}