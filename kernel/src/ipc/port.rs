//! IPC Ports for service-based communication
//!
//! This module provides port-based communication where services
//! listen on ports and clients send messages to those ports.

use crate::process::Pid;
use crate::ipc::{IpcResult, IpcError, IpcPriority, IpcFlags};
use crate::ipc::message::Message;
use crate::ipc::capability::{CapabilityType, has_capability};
use crate::ipc::channel::ChannelId;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Port ID type
pub type PortId = u64;

/// Port state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortState {
    /// Port is active and accepting messages
    Active,
    /// Port is inactive (not accepting messages)
    Inactive,
    /// Port is closed
    Closed,
}

/// Port service handler
pub trait PortHandler: Send + Sync {
    /// Handle a message received on the port
    fn handle_message(&self, message: &Message) -> IpcResult<Message>;
}

/// IPC Port
pub struct Port {
    /// Port ID
    pub id: PortId,
    /// Port name
    pub name: String,
    /// Port state
    pub state: PortState,
    /// Owner process ID
    pub owner: Pid,
    /// Message queue for incoming messages
    pub queue: Vec<Message>,
    /// Maximum queue size
    pub max_queue_size: usize,
    /// Number of messages received
    pub messages_received: u64,
    /// Number of messages processed
    pub messages_processed: u64,
    /// Creation time
    pub created_at: u64,
    /// Optional handler for the port
    pub handler: Option<Box<dyn PortHandler>>,
}

impl Port {
    /// Create a new port
    pub fn new(id: PortId, owner: Pid, name: &str) -> Self {
        Self {
            id,
            name: name.into(),
            state: PortState::Active,
            owner,
            queue: Vec::new(),
            max_queue_size: 64,
            messages_received: 0,
            messages_processed: 0,
            created_at: crate::arch::rdtsc(),
            handler: None,
        }
    }

    /// Set the port handler
    pub fn set_handler(&mut self, handler: Box<dyn PortHandler>) {
        self.handler = Some(handler);
    }

    /// Send a message to the port
    pub fn send(&mut self, message: Message) -> IpcResult<()> {
        if self.state == PortState::Closed {
            return Err(IpcError::PortClosed);
        }

        if self.queue.len() >= self.max_queue_size {
            return Err(IpcError::ChannelFull);
        }

        self.queue.push(message);
        self.messages_received += 1;

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.messages_sent += 1;
        });

        Ok(())
    }

    /// Receive a message from the port
    pub fn receive(&mut self) -> IpcResult<Message> {
        if self.state == PortState::Closed {
            return Err(IpcError::PortClosed);
        }

        if self.queue.is_empty() {
            return Err(IpcError::ChannelEmpty);
        }

        // Find first unprocessed message
        // For simplicity, just pop the first one
        let message = self.queue.remove(0);
        self.messages_processed += 1;

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.messages_received += 1;
        });

        Ok(message)
    }

    /// Process a message using the handler
    pub fn process_message(&mut self) -> IpcResult<Option<Message>> {
        if self.handler.is_none() {
            return Ok(None);
        }

        let message = self.receive()?;
        let handler = self.handler.as_ref().unwrap();

        // Handle the message
        let response = handler.handle_message(&message)?;

        Ok(Some(response))
    }

    /// Get the number of pending messages
    pub fn pending_messages(&self) -> usize {
        self.queue.len()
    }

    /// Check if the port is active
    pub fn is_active(&self) -> bool {
        self.state == PortState::Active
    }

    /// Activate the port
    pub fn activate(&mut self) {
        self.state = PortState::Active;
    }

    /// Deactivate the port
    pub fn deactivate(&mut self) {
        self.state = PortState::Inactive;
    }

    /// Close the port
    pub fn close(&mut self) {
        self.state = PortState::Closed;
        self.queue.clear();
    }
}

/// Port manager
pub struct PortManager {
    /// All ports
    ports: Vec<Option<Port>>,
    /// Next port ID
    next_id: PortId,
    /// Port name to ID mapping
    name_to_id: BTreeMap<String, PortId>,
}

impl PortManager {
    /// Create a new port manager
    pub const fn new() -> Self {
        Self {
            ports: Vec::new(),
            next_id: 1,
            name_to_id: BTreeMap::new(),
        }
    }

    /// Create a new port
    pub fn create_port(&mut self, owner: Pid, name: &str) -> PortId {
        // Check capability
        if !has_capability(owner, CapabilityType::PortCreate) {
            return 0;
        }

        // Check if name is already taken
        if self.name_to_id.contains_key(name) {
            return 0;
        }

        let id = self.next_id;
        self.next_id += 1;

        let port = Port::new(id, owner, name);
        self.ports.push(Some(port));
        self.name_to_id.insert(name.to_string(), id);

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.ports_created += 1;
        });

        id
    }

    /// Destroy a port
    pub fn destroy_port(&mut self, id: PortId) -> IpcResult<()> {
        let index = id as usize - 1;
        if index >= self.ports.len() {
            return Err(IpcError::InvalidPort);
        }

        if self.ports[index].is_none() {
            return Err(IpcError::InvalidPort);
        }

        // Get the name before removing
        if let Some(ref port) = self.ports[index] {
            self.name_to_id.remove(&port.name);
        }

        self.ports[index] = None;

        // Update global stats
        crate::ipc::update_stats(|stats| {
            stats.ports_destroyed += 1;
        });

        Ok(())
    }

    /// Get a port by ID
    pub fn get_port(&self, id: PortId) -> Option<&Port> {
        let index = id as usize - 1;
        if index < self.ports.len() {
            self.ports[index].as_ref()
        } else {
            None
        }
    }

    /// Get a mutable port by ID
    pub fn get_port_mut(&mut self, id: PortId) -> Option<&mut Port> {
        let index = id as usize - 1;
        if index < self.ports.len() {
            self.ports[index].as_mut()
        } else {
            None
        }
    }

    /// Get a port by name
    pub fn get_port_by_name(&self, name: &str) -> Option<&Port> {
        let id = self.name_to_id.get(name)?;
        self.get_port(*id)
    }

    /// Send a message to a port
    pub fn send_message(&mut self, id: PortId, message: Message) -> IpcResult<()> {
        // Check capability
        if !has_capability(message.sender, CapabilityType::PortSend) {
            return Err(IpcError::PermissionDenied);
        }

        let port = self.get_port_mut(id)
            .ok_or(IpcError::InvalidPort)?;

        // Check if sender has permission to send to this port
        if !has_capability_with_target(
            message.sender,
            CapabilityType::PortSend,
            port.owner,
            id,
        ) {
            return Err(IpcError::PermissionDenied);
        }

        port.send(message)
    }

    /// Receive a message from a port
    pub fn receive_message(&mut self, id: PortId, receiver: Pid) -> IpcResult<Message> {
        // Check capability
        if !has_capability(receiver, CapabilityType::PortReceive) {
            return Err(IpcError::PermissionDenied);
        }

        let port = self.get_port_mut(id)
            .ok_or(IpcError::InvalidPort)?;

        // Check if receiver has permission to receive from this port
        if !has_capability_with_target(
            receiver,
            CapabilityType::PortReceive,
            port.owner,
            id,
        ) {
            return Err(IpcError::PermissionDenied);
        }

        port.receive()
    }

    /// Process a message on a port
    pub fn process_message(&mut self, id: PortId) -> IpcResult<Option<Message>> {
        let port = self.get_port_mut(id)
            .ok_or(IpcError::InvalidPort)?;

        port.process_message()
    }

    /// Get port information
    pub fn port_info(&self, id: PortId) -> Option<PortInfo> {
        let port = self.get_port(id)?;

        Some(PortInfo {
            id: port.id,
            name: port.name.clone(),
            state: port.state,
            owner: port.owner,
            pending_messages: port.pending_messages(),
            messages_received: port.messages_received,
            messages_processed: port.messages_processed,
            created_at: port.created_at,
        })
    }

    /// Get all ports
    pub fn ports(&self) -> Vec<&Port> {
        self.ports
            .iter()
            .filter_map(|p| p.as_ref())
            .collect()
    }

    /// Get ports owned by a process
    pub fn ports_by_owner(&self, owner: Pid) -> Vec<&Port> {
        self.ports
            .iter()
            .filter_map(|p| p.as_ref())
            .filter(|p| p.owner == owner)
            .collect()
    }
}

/// Port information
#[derive(Debug, Clone)]
pub struct PortInfo {
    /// Port ID
    pub id: PortId,
    /// Port name
    pub name: String,
    /// Port state
    pub state: PortState,
    /// Owner process ID
    pub owner: Pid,
    /// Number of pending messages
    pub pending_messages: usize,
    /// Messages received
    pub messages_received: u64,
    /// Messages processed
    pub messages_processed: u64,
    /// Creation time
    pub created_at: u64,
}

/// Global port manager
lazy_static! {
    static ref PORT_MANAGER: Mutex<PortManager> =
        Mutex::new(PortManager::new());
}

/// Initialize port system
pub fn init() {
    // Create initial ports
    {
        let mut manager = PORT_MANAGER.lock();

        // Create system port
        let system_port = manager.create_port(0, "system");
        log::debug!("System port created: {}", system_port);

        // Create login port
        let login_port = manager.create_port(1, "login");
        log::debug!("Login port created: {}", login_port);

        // Create package manager port
        let package_port = manager.create_port(1, "package");
        log::debug!("Package port created: {}", package_port);
    }

    log::debug!("Port system initialized");
}

/// Create a new port
pub fn create_port(owner: Pid, name: &str) -> PortId {
    PORT_MANAGER.lock().create_port(owner, name)
}

/// Destroy a port
pub fn destroy_port(id: PortId) -> IpcResult<()> {
    PORT_MANAGER.lock().destroy_port(id)
}

/// Send a message to a port
pub fn send_message(id: PortId, message: Message) -> IpcResult<()> {
    PORT_MANAGER.lock().send_message(id, message)
}

/// Receive a message from a port
pub fn receive_message(id: PortId, receiver: Pid) -> IpcResult<Message> {
    PORT_MANAGER.lock().receive_message(id, receiver)
}

/// Process a message on a port
pub fn process_message(id: PortId) -> IpcResult<Option<Message>> {
    PORT_MANAGER.lock().process_message(id)
}

/// Get port information
pub fn port_info(id: PortId) -> Option<PortInfo> {
    PORT_MANAGER.lock().port_info(id)
}

/// Get a port by name
pub fn get_port_by_name(name: &str) -> Option<PortInfo> {
    PORT_MANAGER
        .lock()
        .get_port_by_name(name)
        .map(|p| PortInfo {
            id: p.id,
            name: p.name.clone(),
            state: p.state,
            owner: p.owner,
            pending_messages: p.pending_messages(),
            messages_received: p.messages_received,
            messages_processed: p.messages_processed,
            created_at: p.created_at,
        })
}

/// Get all ports
pub fn ports() -> Vec<PortInfo> {
    PORT_MANAGER
        .lock()
        .ports()
        .iter()
        .map(|p| PortInfo {
            id: p.id,
            name: p.name.clone(),
            state: p.state,
            owner: p.owner,
            pending_messages: p.pending_messages(),
            messages_received: p.messages_received,
            messages_processed: p.messages_processed,
            created_at: p.created_at,
        })
        .collect()
}

/// Set a port handler
pub fn set_port_handler(id: PortId, handler: Box<dyn PortHandler>) -> IpcResult<()> {
    let mut manager = PORT_MANAGER.lock();
    let port = manager.get_port_mut(id)
        .ok_or(IpcError::InvalidPort)?;
    port.set_handler(handler);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::message::{Message, MessageFlags};

    struct TestHandler;

    impl PortHandler for TestHandler {
        fn handle_message(&self, message: &Message) -> IpcResult<Message> {
            let mut response = message.clone();
            response.flags.add(MessageFlags::REPLY);
            response.data = b"handled".to_vec();
            Ok(response)
        }
    }

    #[test]
    fn test_port_new() {
        let port = Port::new(1, 0, "test");
        assert_eq!(port.id, 1);
        assert_eq!(port.owner, 0);
        assert_eq!(port.name, "test");
        assert_eq!(port.state, PortState::Active);
        assert_eq!(port.pending_messages(), 0);
    }

    #[test]
    fn test_port_send_receive() {
        let mut port = Port::new(1, 0, "test");
        let message = Message::new(0, 1, 42, MessageFlags::empty(), vec![1, 2, 3]);

        assert!(port.send(message.clone()).is_ok());
        assert_eq!(port.pending_messages(), 1);

        let received = port.receive().unwrap();
        assert_eq!(received.id, message.id);
        assert_eq!(received.message_type, 42);
    }

    #[test]
    fn test_port_handler() {
        let mut port = Port::new(1, 0, "test");
        port.set_handler(Box::new(TestHandler));

        let message = Message::new(0, 1, 42, MessageFlags::REQUEST, vec![1, 2, 3]);
        port.send(message).unwrap();

        let response = port.process_message().unwrap().unwrap();
        assert!(response.flags.contains(MessageFlags::REPLY));
        assert_eq!(response.data, b"handled");
    }
}