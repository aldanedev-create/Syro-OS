//! Networking subsystem for the Syro OS kernel
//!
//! This module provides networking functionality including:
//! - Socket interface
//! - Packet handling
//! - Network protocols (TCP/IP)
//! - Network device drivers

pub mod packet;
pub mod socket;

use crate::drivers::{Driver, Device, DeviceType, DriverResult};
use crate::process::Pid;
use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Network error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetError {
    /// Network not initialized
    NotInitialized,
    /// Device not found
    DeviceNotFound,
    /// Invalid socket
    InvalidSocket,
    /// Socket already bound
    SocketAlreadyBound,
    /// Socket not bound
    SocketNotBound,
    /// Connection refused
    ConnectionRefused,
    /// Connection reset
    ConnectionReset,
    /// Connection timeout
    ConnectionTimeout,
    /// Network unreachable
    NetworkUnreachable,
    /// Host unreachable
    HostUnreachable,
    /// Port unreachable
    PortUnreachable,
    /// Permission denied
    PermissionDenied,
    /// Out of memory
    OutOfMemory,
    /// Invalid argument
    InvalidArgument,
    /// Operation not supported
    NotSupported,
    /// Operation in progress
    InProgress,
    /// Operation would block
    WouldBlock,
    /// No buffer space
    NoBufferSpace,
    /// Protocol error
    ProtocolError,
    /// Address already in use
    AddressInUse,
    /// Address family not supported
    AddressFamilyNotSupported,
}

impl core::fmt::Display for NetError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Network not initialized"),
            Self::DeviceNotFound => write!(f, "Network device not found"),
            Self::InvalidSocket => write!(f, "Invalid socket"),
            Self::SocketAlreadyBound => write!(f, "Socket already bound"),
            Self::SocketNotBound => write!(f, "Socket not bound"),
            Self::ConnectionRefused => write!(f, "Connection refused"),
            Self::ConnectionReset => write!(f, "Connection reset"),
            Self::ConnectionTimeout => write!(f, "Connection timeout"),
            Self::NetworkUnreachable => write!(f, "Network unreachable"),
            Self::HostUnreachable => write!(f, "Host unreachable"),
            Self::PortUnreachable => write!(f, "Port unreachable"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::NotSupported => write!(f, "Operation not supported"),
            Self::InProgress => write!(f, "Operation in progress"),
            Self::WouldBlock => write!(f, "Operation would block"),
            Self::NoBufferSpace => write!(f, "No buffer space available"),
            Self::ProtocolError => write!(f, "Protocol error"),
            Self::AddressInUse => write!(f, "Address already in use"),
            Self::AddressFamilyNotSupported => write!(f, "Address family not supported"),
        }
    }
}

/// Network result type
pub type NetResult<T> = core::result::Result<T, NetError>;

/// Address family
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressFamily {
    /// IPv4
    IPv4,
    /// IPv6
    IPv6,
    /// Unix domain socket
    Unix,
    /// Packet socket
    Packet,
    /// Netlink socket
    Netlink,
}

/// Socket type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketType {
    /// Stream socket (TCP)
    Stream,
    /// Datagram socket (UDP)
    Datagram,
    /// Raw socket
    Raw,
    /// Sequenced packet socket
    SeqPacket,
    /// Reliable datagram socket
    Rdm,
}

/// IP address
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpAddress {
    /// IPv4 address
    V4([u8; 4]),
    /// IPv6 address
    V6([u8; 16]),
    /// Any address (0.0.0.0 or ::)
    Any,
}

impl IpAddress {
    /// Create a new IPv4 address
    pub const fn v4(a: u8, b: u8, c: u8, d: u8) -> Self {
        Self::V4([a, b, c, d])
    }

    /// Create a new IPv6 address
    pub const fn v6(data: [u8; 16]) -> Self {
        Self::V6(data)
    }

    /// Get the address as a string
    pub fn to_string(&self) -> String {
        match self {
            Self::V4(octets) => {
                format!("{}.{}.{}.{}", octets[0], octets[1], octets[2], octets[3])
            }
            Self::V6(octets) => {
                // Simple IPv6 string representation
                let mut s = String::new();
                for i in (0..16).step_by(2) {
                    if i > 0 {
                        s.push(':');
                    }
                    s.push_str(&format!("{:02x}{:02x}", octets[i], octets[i + 1]));
                }
                s
            }
            Self::Any => "0.0.0.0".to_string(),
        }
    }

    /// Check if the address is the any address
    pub fn is_any(&self) -> bool {
        matches!(self, Self::Any)
    }

    /// Check if the address is IPv4
    pub fn is_v4(&self) -> bool {
        matches!(self, Self::V4(_) | Self::Any)
    }

    /// Check if the address is IPv6
    pub fn is_v6(&self) -> bool {
        matches!(self, Self::V6(_))
    }
}

/// Network address
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocketAddress {
    /// Address family
    pub family: AddressFamily,
    /// IP address
    pub ip: IpAddress,
    /// Port number
    pub port: u16,
}

impl SocketAddress {
    /// Create a new IPv4 socket address
    pub const fn ipv4(ip: [u8; 4], port: u16) -> Self {
        Self {
            family: AddressFamily::IPv4,
            ip: IpAddress::V4(ip),
            port,
        }
    }

    /// Create a new IPv6 socket address
    pub const fn ipv6(ip: [u8; 16], port: u16) -> Self {
        Self {
            family: AddressFamily::IPv6,
            ip: IpAddress::V6(ip),
            port,
        }
    }

    /// Create a new any address
    pub const fn any(port: u16) -> Self {
        Self {
            family: AddressFamily::IPv4,
            ip: IpAddress::Any,
            port,
        }
    }

    /// Get the address as a string
    pub fn to_string(&self) -> String {
        format!("{}:{}", self.ip.to_string(), self.port)
    }
}

/// Network device trait
pub trait NetworkDevice: Device {
    /// Send a packet
    fn send(&self, packet: &packet::Packet) -> NetResult<usize>;

    /// Receive a packet
    fn receive(&self) -> NetResult<packet::Packet>;

    /// Get the MAC address
    fn mac_address(&self) -> [u8; 6];

    /// Get the MTU
    fn mtu(&self) -> u16;

    /// Check if the device is up
    fn is_up(&self) -> bool;

    /// Bring the device up
    fn up(&self) -> NetResult<()>;

    /// Bring the device down
    fn down(&self) -> NetResult<()>;
}

/// Network driver trait
pub trait NetworkDriver: Driver {
    /// Probe a network device
    fn probe_network(&self, device: &dyn Device) -> DriverResult<Option<core::sync::Arc<dyn NetworkDevice>>>;
}

/// Network statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct NetStats {
    /// Packets sent
    pub packets_sent: u64,
    /// Packets received
    pub packets_received: u64,
    /// Bytes sent
    pub bytes_sent: u64,
    /// Bytes received
    pub bytes_received: u64,
    /// Packets dropped
    pub packets_dropped: u64,
    /// Packet errors
    pub packet_errors: u64,
    /// Connections active
    pub connections_active: u32,
    /// Sockets active
    pub sockets_active: u32,
}

/// Global network statistics
static mut NET_STATS: NetStats = NetStats {
    packets_sent: 0,
    packets_received: 0,
    bytes_sent: 0,
    bytes_received: 0,
    packets_dropped: 0,
    packet_errors: 0,
    connections_active: 0,
    sockets_active: 0,
};

/// Network manager
pub struct NetworkManager {
    /// Network devices
    devices: Vec<core::sync::Arc<dyn NetworkDevice>>,
    /// Active sockets
    sockets: Vec<core::sync::Arc<dyn socket::Socket>>,
    /// Default device
    default_device: Option<usize>,
    /// Initialized flag
    initialized: bool,
}

impl NetworkManager {
    /// Create a new network manager
    pub const fn new() -> Self {
        Self {
            devices: Vec::new(),
            sockets: Vec::new(),
            default_device: None,
            initialized: false,
        }
    }

    /// Initialize the network manager
    pub fn init(&mut self) {
        self.initialized = true;
        log::debug!("Network manager initialized");
    }

    /// Register a network device
    pub fn register_device(&mut self, device: core::sync::Arc<dyn NetworkDevice>) {
        if self.default_device.is_none() {
            self.default_device = Some(self.devices.len());
        }
        self.devices.push(device);
        log::debug!("Network device registered");
    }

    /// Register a socket
    pub fn register_socket(&mut self, socket: core::sync::Arc<dyn socket::Socket>) {
        self.sockets.push(socket);
        unsafe {
            NET_STATS.sockets_active += 1;
        }
    }

    /// Unregister a socket
    pub fn unregister_socket(&mut self, socket: &dyn socket::Socket) {
        let index = self.sockets.iter().position(|s| {
            s.id() == socket.id()
        });
        if let Some(idx) = index {
            self.sockets.remove(idx);
            unsafe {
                NET_STATS.sockets_active -= 1;
            }
        }
    }

    /// Get the default network device
    pub fn default_device(&self) -> Option<core::sync::Arc<dyn NetworkDevice>> {
        self.default_device
            .and_then(|idx| self.devices.get(idx))
            .cloned()
    }

    /// Get all network devices
    pub fn devices(&self) -> &[core::sync::Arc<dyn NetworkDevice>] {
        &self.devices
    }

    /// Get all sockets
    pub fn sockets(&self) -> &[core::sync::Arc<dyn socket::Socket>] {
        &self.sockets
    }

    /// Check if initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Send a packet through the default device
    pub fn send_packet(&self, packet: &packet::Packet) -> NetResult<usize> {
        let device = self.default_device()
            .ok_or(NetError::DeviceNotFound)?;
        let sent = device.send(packet)?;
        unsafe {
            NET_STATS.packets_sent += 1;
            NET_STATS.bytes_sent += sent as u64;
        }
        Ok(sent)
    }

    /// Receive a packet from the default device
    pub fn receive_packet(&self) -> NetResult<packet::Packet> {
        let device = self.default_device()
            .ok_or(NetError::DeviceNotFound)?;
        let packet = device.receive()?;
        unsafe {
            NET_STATS.packets_received += 1;
            NET_STATS.bytes_received += packet.len() as u64;
        }
        Ok(packet)
    }
}

/// Global network manager
lazy_static! {
    static ref NETWORK_MANAGER: Mutex<NetworkManager> =
        Mutex::new(NetworkManager::new());
}

/// Initialize the networking subsystem
pub fn init() {
    let mut manager = NETWORK_MANAGER.lock();
    manager.init();

    // Initialize socket subsystem
    socket::init();

    log::debug!("Networking subsystem initialized");
}

/// Get the network manager
pub fn manager() -> &'static Mutex<NetworkManager> {
    &NETWORK_MANAGER
}

/// Get network statistics
pub fn stats() -> NetStats {
    unsafe { NET_STATS }
}

/// Register a network device
pub fn register_device(device: core::sync::Arc<dyn NetworkDevice>) {
    NETWORK_MANAGER.lock().register_device(device);
}

/// Get the default network device
pub fn default_device() -> Option<core::sync::Arc<dyn NetworkDevice>> {
    NETWORK_MANAGER.lock().default_device()
}

/// Send a packet
pub fn send_packet(packet: &packet::Packet) -> NetResult<usize> {
    NETWORK_MANAGER.lock().send_packet(packet)
}

/// Receive a packet
pub fn receive_packet() -> NetResult<packet::Packet> {
    NETWORK_MANAGER.lock().receive_packet()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ip_address() {
        let ip = IpAddress::v4(192, 168, 1, 1);
        assert_eq!(ip.to_string(), "192.168.1.1");
        assert!(ip.is_v4());
        assert!(!ip.is_v6());

        let any = IpAddress::Any;
        assert!(any.is_any());
        assert!(any.is_v4());
    }

    #[test]
    fn test_socket_address() {
        let addr = SocketAddress::ipv4([192, 168, 1, 1], 8080);
        assert_eq!(addr.to_string(), "192.168.1.1:8080");
        assert_eq!(addr.family, AddressFamily::IPv4);
        assert_eq!(addr.port, 8080);
    }

    #[test]
    fn test_network_stats() {
        let stats = stats();
        assert_eq!(stats.packets_sent, 0);
        assert_eq!(stats.packets_received, 0);
        assert_eq!(stats.bytes_sent, 0);
        assert_eq!(stats.bytes_received, 0);
    }
}