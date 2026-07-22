//! Socket interface for network communication
//!
//! This module provides the socket abstraction for network
//! communication including TCP, UDP, and raw sockets.

use crate::net::{AddressFamily, SocketType, SocketAddress, NetResult, NetError};
use crate::net::packet::Packet;
use crate::process::Pid;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::Mutex;
use core::sync::atomic::{AtomicU64, Ordering};
use lazy_static::lazy_static;

/// Socket ID type
pub type SocketId = u64;

/// Socket state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketState {
    /// Socket is closed
    Closed,
    /// Socket is open but not bound
    Open,
    /// Socket is bound to an address
    Bound,
    /// Socket is listening (TCP server)
    Listening,
    /// Socket is connecting (TCP client)
    Connecting,
    /// Socket is connected (TCP established)
    Connected,
    /// Socket is shutting down
    ShuttingDown,
}

/// Socket flags
#[derive(Debug, Clone, Copy)]
pub struct SocketFlags {
    bits: u32,
}

impl SocketFlags {
    /// Empty flags
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Non-blocking flag
    pub const NON_BLOCKING: Self = Self { bits: 1 << 0 };
    /// Close-on-exec flag
    pub const CLOEXEC: Self = Self { bits: 1 << 1 };
    /// Reuse address flag
    pub const REUSE_ADDR: Self = Self { bits: 1 << 2 };
    /// Reuse port flag
    pub const REUSE_PORT: Self = Self { bits: 1 << 3 };
    /// Keep alive flag
    pub const KEEP_ALIVE: Self = Self { bits: 1 << 4 };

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
}

impl Default for SocketFlags {
    fn default() -> Self {
        Self::empty()
    }
}

/// Socket trait
pub trait Socket: Send + Sync {
    /// Get the socket ID
    fn id(&self) -> SocketId;

    /// Get the socket type
    fn socket_type(&self) -> SocketType;

    /// Get the address family
    fn address_family(&self) -> AddressFamily;

    /// Get the socket state
    fn state(&self) -> SocketState;

    /// Bind the socket to an address
    fn bind(&self, address: &SocketAddress) -> NetResult<()>;

    /// Connect the socket
    fn connect(&self, address: &SocketAddress) -> NetResult<()>;

    /// Listen on the socket (TCP only)
    fn listen(&self, backlog: u32) -> NetResult<()>;

    /// Accept a connection (TCP only)
    fn accept(&self) -> NetResult<Arc<dyn Socket>>;

    /// Send data
    fn send(&self, data: &[u8], flags: SocketFlags) -> NetResult<usize>;

    /// Receive data
    fn receive(&self, buffer: &mut [u8], flags: SocketFlags) -> NetResult<usize>;

    /// Send to a specific address (UDP only)
    fn send_to(&self, address: &SocketAddress, data: &[u8], flags: SocketFlags) -> NetResult<usize>;

    /// Receive from a specific address (UDP only)
    fn receive_from(&self, buffer: &mut [u8], flags: SocketFlags) -> NetResult<(usize, SocketAddress)>;

    /// Close the socket
    fn close(&self) -> NetResult<()>;

    /// Shutdown the socket
    fn shutdown(&self, how: ShutdownHow) -> NetResult<()>;

    /// Get the local address
    fn local_address(&self) -> NetResult<SocketAddress>;

    /// Get the remote address
    fn remote_address(&self) -> NetResult<SocketAddress>;

    /// Set a socket option
    fn set_option(&self, option: SocketOption) -> NetResult<()>;

    /// Get a socket option
    fn get_option(&self, option: SocketOption) -> NetResult<SocketOption>;
}

/// Shutdown type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownHow {
    /// No more reads
    Read,
    /// No more writes
    Write,
    /// No more reads or writes
    ReadWrite,
}

/// Socket option
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketOption {
    /// Socket send buffer size
    SendBuffer(usize),
    /// Socket receive buffer size
    ReceiveBuffer(usize),
    /// Socket send timeout
    SendTimeout(u64),
    /// Socket receive timeout
    ReceiveTimeout(u64),
    /// Socket linger time
    Linger(i32),
    /// Socket keep alive
    KeepAlive(bool),
    /// Socket reuse address
    ReuseAddress(bool),
    /// Socket reuse port
    ReusePort(bool),
    /// Socket broadcast
    Broadcast(bool),
    /// Socket TCP no delay
    TcpNoDelay(bool),
}

/// TCP socket
pub struct TcpSocket {
    /// Socket ID
    id: SocketId,
    /// Local address
    local_addr: Mutex<Option<SocketAddress>>,
    /// Remote address
    remote_addr: Mutex<Option<SocketAddress>>,
    /// Socket state
    state: Mutex<SocketState>,
    /// Socket flags
    flags: Mutex<SocketFlags>,
    /// Send buffer
    send_buffer: Mutex<VecDeque<Vec<u8>>>,
    /// Receive buffer
    recv_buffer: Mutex<VecDeque<Vec<u8>>>,
    /// Backlog for listening sockets
    backlog: Mutex<Vec<Arc<dyn Socket>>>,
    /// Connection count
    conn_count: AtomicU64,
}

impl TcpSocket {
    /// Create a new TCP socket
    pub fn new(id: SocketId) -> Self {
        Self {
            id,
            local_addr: Mutex::new(None),
            remote_addr: Mutex::new(None),
            state: Mutex::new(SocketState::Open),
            flags: Mutex::new(SocketFlags::empty()),
            send_buffer: Mutex::new(VecDeque::new()),
            recv_buffer: Mutex::new(VecDeque::new()),
            backlog: Mutex::new(Vec::new()),
            conn_count: AtomicU64::new(0),
        }
    }
}

impl Socket for TcpSocket {
    fn id(&self) -> SocketId {
        self.id
    }

    fn socket_type(&self) -> SocketType {
        SocketType::Stream
    }

    fn address_family(&self) -> AddressFamily {
        AddressFamily::IPv4
    }

    fn state(&self) -> SocketState {
        *self.state.lock()
    }

    fn bind(&self, address: &SocketAddress) -> NetResult<()> {
        let mut state = self.state.lock();
        if *state != SocketState::Open {
            return Err(NetError::SocketAlreadyBound);
        }

        *self.local_addr.lock() = Some(*address);
        *state = SocketState::Bound;
        Ok(())
    }

    fn connect(&self, address: &SocketAddress) -> NetResult<()> {
        let mut state = self.state.lock();
        if *state != SocketState::Bound && *state != SocketState::Open {
            return Err(NetError::SocketNotBound);
        }

        // TODO: Implement TCP connection
        *self.remote_addr.lock() = Some(*address);
        *state = SocketState::Connected;
        Ok(())
    }

    fn listen(&self, backlog: u32) -> NetResult<()> {
        let mut state = self.state.lock();
        if *state != SocketState::Bound {
            return Err(NetError::SocketNotBound);
        }

        *state = SocketState::Listening;
        // TODO: Set backlog limit
        Ok(())
    }

    fn accept(&self) -> NetResult<Arc<dyn Socket>> {
        let state = self.state.lock();
        if *state != SocketState::Listening {
            return Err(NetError::InvalidSocket);
        }

        // Check backlog
        let mut backlog = self.backlog.lock();
        if backlog.is_empty() {
            return Err(NetError::WouldBlock);
        }

        Ok(backlog.remove(0))
    }

    fn send(&self, data: &[u8], flags: SocketFlags) -> NetResult<usize> {
        let state = self.state.lock();
        if *state != SocketState::Connected {
            return Err(NetError::SocketNotBound);
        }

        // TODO: Implement TCP send
        // For now, just buffer the data
        let mut send_buffer = self.send_buffer.lock();
        send_buffer.push_back(data.to_vec());
        Ok(data.len())
    }

    fn receive(&self, buffer: &mut [u8], flags: SocketFlags) -> NetResult<usize> {
        let state = self.state.lock();
        if *state != SocketState::Connected {
            return Err(NetError::SocketNotBound);
        }

        // TODO: Implement TCP receive
        let mut recv_buffer = self.recv_buffer.lock();
        if recv_buffer.is_empty() {
            return Err(NetError::WouldBlock);
        }

        let data = recv_buffer.pop_front().unwrap();
        let len = data.len().min(buffer.len());
        buffer[..len].copy_from_slice(&data[..len]);
        Ok(len)
    }

    fn send_to(&self, _address: &SocketAddress, _data: &[u8], _flags: SocketFlags) -> NetResult<usize> {
        Err(NetError::NotSupported)
    }

    fn receive_from(&self, _buffer: &mut [u8], _flags: SocketFlags) -> NetResult<(usize, SocketAddress)> {
        Err(NetError::NotSupported)
    }

    fn close(&self) -> NetResult<()> {
        let mut state = self.state.lock();
        *state = SocketState::Closed;
        Ok(())
    }

    fn shutdown(&self, how: ShutdownHow) -> NetResult<()> {
        let mut state = self.state.lock();
        match how {
            ShutdownHow::ReadWrite => *state = SocketState::ShuttingDown,
            _ => {} // TODO: Implement partial shutdown
        }
        Ok(())
    }

    fn local_address(&self) -> NetResult<SocketAddress> {
        self.local_addr.lock()
            .ok_or(NetError::SocketNotBound)
            .copied()
    }

    fn remote_address(&self) -> NetResult<SocketAddress> {
        self.remote_addr.lock()
            .ok_or(NetError::SocketNotBound)
            .copied()
    }

    fn set_option(&self, option: SocketOption) -> NetResult<()> {
        let mut flags = self.flags.lock();
        match option {
            SocketOption::ReuseAddress(value) => {
                if value {
                    flags.add(SocketFlags::REUSE_ADDR);
                } else {
                    flags.remove(SocketFlags::REUSE_ADDR);
                }
            }
            SocketOption::ReusePort(value) => {
                if value {
                    flags.add(SocketFlags::REUSE_PORT);
                } else {
                    flags.remove(SocketFlags::REUSE_PORT);
                }
            }
            SocketOption::KeepAlive(value) => {
                if value {
                    flags.add(SocketFlags::KEEP_ALIVE);
                } else {
                    flags.remove(SocketFlags::KEEP_ALIVE);
                }
            }
            _ => return Err(NetError::NotSupported),
        }
        Ok(())
    }

    fn get_option(&self, option: SocketOption) -> NetResult<SocketOption> {
        let flags = self.flags.lock();
        match option {
            SocketOption::ReuseAddress(_) => {
                Ok(SocketOption::ReuseAddress(flags.has(SocketFlags::REUSE_ADDR)))
            }
            SocketOption::ReusePort(_) => {
                Ok(SocketOption::ReusePort(flags.has(SocketFlags::REUSE_PORT)))
            }
            SocketOption::KeepAlive(_) => {
                Ok(SocketOption::KeepAlive(flags.has(SocketFlags::KEEP_ALIVE)))
            }
            _ => Err(NetError::NotSupported),
        }
    }
}

/// UDP socket
pub struct UdpSocket {
    /// Socket ID
    id: SocketId,
    /// Local address
    local_addr: Mutex<Option<SocketAddress>>,
    /// Remote address
    remote_addr: Mutex<Option<SocketAddress>>,
    /// Socket state
    state: Mutex<SocketState>,
    /// Socket flags
    flags: Mutex<SocketFlags>,
    /// Receive buffer
    recv_buffer: Mutex<VecDeque<(SocketAddress, Vec<u8>)>>,
}

impl UdpSocket {
    /// Create a new UDP socket
    pub fn new(id: SocketId) -> Self {
        Self {
            id,
            local_addr: Mutex::new(None),
            remote_addr: Mutex::new(None),
            state: Mutex::new(SocketState::Open),
            flags: Mutex::new(SocketFlags::empty()),
            recv_buffer: Mutex::new(VecDeque::new()),
        }
    }
}

impl Socket for UdpSocket {
    fn id(&self) -> SocketId {
        self.id
    }

    fn socket_type(&self) -> SocketType {
        SocketType::Datagram
    }

    fn address_family(&self) -> AddressFamily {
        AddressFamily::IPv4
    }

    fn state(&self) -> SocketState {
        *self.state.lock()
    }

    fn bind(&self, address: &SocketAddress) -> NetResult<()> {
        let mut state = self.state.lock();
        if *state != SocketState::Open {
            return Err(NetError::SocketAlreadyBound);
        }

        *self.local_addr.lock() = Some(*address);
        *state = SocketState::Bound;
        Ok(())
    }

    fn connect(&self, address: &SocketAddress) -> NetResult<()> {
        let mut state = self.state.lock();
        if *state != SocketState::Bound && *state != SocketState::Open {
            return Err(NetError::SocketNotBound);
        }

        *self.remote_addr.lock() = Some(*address);
        *state = SocketState::Connected;
        Ok(())
    }

    fn listen(&self, _backlog: u32) -> NetResult<()> {
        Err(NetError::NotSupported)
    }

    fn accept(&self) -> NetResult<Arc<dyn Socket>> {
        Err(NetError::NotSupported)
    }

    fn send(&self, data: &[u8], flags: SocketFlags) -> NetResult<usize> {
        // Connected UDP socket sends to remote address
        let remote = self.remote_addr.lock();
        let addr = remote.ok_or(NetError::SocketNotBound)?;
        self.send_to(&addr, data, flags)
    }

    fn receive(&self, buffer: &mut [u8], flags: SocketFlags) -> NetResult<usize> {
        // For connected UDP socket, receive from remote address
        let mut recv_buffer = self.recv_buffer.lock();
        if recv_buffer.is_empty() {
            return Err(NetError::WouldBlock);
        }

        let (_, data) = recv_buffer.pop_front().unwrap();
        let len = data.len().min(buffer.len());
        buffer[..len].copy_from_slice(&data[..len]);
        Ok(len)
    }

    fn send_to(&self, address: &SocketAddress, data: &[u8], _flags: SocketFlags) -> NetResult<usize> {
        // TODO: Implement UDP send
        // For now, just acknowledge
        Ok(data.len())
    }

    fn receive_from(&self, buffer: &mut [u8], _flags: SocketFlags) -> NetResult<(usize, SocketAddress)> {
        let mut recv_buffer = self.recv_buffer.lock();
        if recv_buffer.is_empty() {
            return Err(NetError::WouldBlock);
        }

        let (addr, data) = recv_buffer.pop_front().unwrap();
        let len = data.len().min(buffer.len());
        buffer[..len].copy_from_slice(&data[..len]);
        Ok((len, addr))
    }

    fn close(&self) -> NetResult<()> {
        let mut state = self.state.lock();
        *state = SocketState::Closed;
        Ok(())
    }

    fn shutdown(&self, _how: ShutdownHow) -> NetResult<()> {
        // UDP doesn't support shutdown
        Err(NetError::NotSupported)
    }

    fn local_address(&self) -> NetResult<SocketAddress> {
        self.local_addr.lock()
            .ok_or(NetError::SocketNotBound)
            .copied()
    }

    fn remote_address(&self) -> NetResult<SocketAddress> {
        self.remote_addr.lock()
            .ok_or(NetError::SocketNotBound)
            .copied()
    }

    fn set_option(&self, option: SocketOption) -> NetResult<()> {
        let mut flags = self.flags.lock();
        match option {
            SocketOption::ReuseAddress(value) => {
                if value {
                    flags.add(SocketFlags::REUSE_ADDR);
                } else {
                    flags.remove(SocketFlags::REUSE_ADDR);
                }
            }
            SocketOption::ReusePort(value) => {
                if value {
                    flags.add(SocketFlags::REUSE_PORT);
                } else {
                    flags.remove(SocketFlags::REUSE_PORT);
                }
            }
            _ => return Err(NetError::NotSupported),
        }
        Ok(())
    }

    fn get_option(&self, option: SocketOption) -> NetResult<SocketOption> {
        let flags = self.flags.lock();
        match option {
            SocketOption::ReuseAddress(_) => {
                Ok(SocketOption::ReuseAddress(flags.has(SocketFlags::REUSE_ADDR)))
            }
            SocketOption::ReusePort(_) => {
                Ok(SocketOption::ReusePort(flags.has(SocketFlags::REUSE_PORT)))
            }
            _ => Err(NetError::NotSupported),
        }
    }
}

/// Raw socket
pub struct RawSocket {
    /// Socket ID
    id: SocketId,
    /// Socket flags
    flags: Mutex<SocketFlags>,
    /// Socket state
    state: Mutex<SocketState>,
    /// Protocol
    protocol: u16,
}

impl RawSocket {
    /// Create a new raw socket
    pub fn new(id: SocketId, protocol: u16) -> Self {
        Self {
            id,
            flags: Mutex::new(SocketFlags::empty()),
            state: Mutex::new(SocketState::Open),
            protocol,
        }
    }
}

impl Socket for RawSocket {
    fn id(&self) -> SocketId {
        self.id
    }

    fn socket_type(&self) -> SocketType {
        SocketType::Raw
    }

    fn address_family(&self) -> AddressFamily {
        AddressFamily::IPv4
    }

    fn state(&self) -> SocketState {
        *self.state.lock()
    }

    fn bind(&self, address: &SocketAddress) -> NetResult<()> {
        let mut state = self.state.lock();
        if *state != SocketState::Open {
            return Err(NetError::SocketAlreadyBound);
        }
        *state = SocketState::Bound;
        Ok(())
    }

    fn connect(&self, _address: &SocketAddress) -> NetResult<()> {
        Err(NetError::NotSupported)
    }

    fn listen(&self, _backlog: u32) -> NetResult<()> {
        Err(NetError::NotSupported)
    }

    fn accept(&self) -> NetResult<Arc<dyn Socket>> {
        Err(NetError::NotSupported)
    }

    fn send(&self, data: &[u8], _flags: SocketFlags) -> NetResult<usize> {
        // TODO: Implement raw socket send
        Ok(data.len())
    }

    fn receive(&self, buffer: &mut [u8], _flags: SocketFlags) -> NetResult<usize> {
        // TODO: Implement raw socket receive
        Err(NetError::WouldBlock)
    }

    fn send_to(&self, _address: &SocketAddress, data: &[u8], _flags: SocketFlags) -> NetResult<usize> {
        // TODO: Implement raw socket send to
        Ok(data.len())
    }

    fn receive_from(&self, _buffer: &mut [u8], _flags: SocketFlags) -> NetResult<(usize, SocketAddress)> {
        // TODO: Implement raw socket receive from
        Err(NetError::WouldBlock)
    }

    fn close(&self) -> NetResult<()> {
        let mut state = self.state.lock();
        *state = SocketState::Closed;
        Ok(())
    }

    fn shutdown(&self, _how: ShutdownHow) -> NetResult<()> {
        Err(NetError::NotSupported)
    }

    fn local_address(&self) -> NetResult<SocketAddress> {
        Err(NetError::SocketNotBound)
    }

    fn remote_address(&self) -> NetResult<SocketAddress> {
        Err(NetError::SocketNotBound)
    }

    fn set_option(&self, option: SocketOption) -> NetResult<()> {
        let mut flags = self.flags.lock();
        match option {
            SocketOption::ReuseAddress(value) => {
                if value {
                    flags.add(SocketFlags::REUSE_ADDR);
                } else {
                    flags.remove(SocketFlags::REUSE_ADDR);
                }
            }
            _ => return Err(NetError::NotSupported),
        }
        Ok(())
    }

    fn get_option(&self, option: SocketOption) -> NetResult<SocketOption> {
        let flags = self.flags.lock();
        match option {
            SocketOption::ReuseAddress(_) => {
                Ok(SocketOption::ReuseAddress(flags.has(SocketFlags::REUSE_ADDR)))
            }
            _ => Err(NetError::NotSupported),
        }
    }
}

/// Socket factory
pub struct SocketFactory;

impl SocketFactory {
    /// Create a new socket
    pub fn create_socket(
        family: AddressFamily,
        sock_type: SocketType,
        protocol: u32,
    ) -> NetResult<Arc<dyn Socket>> {
        // Generate a unique socket ID
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);

        match (family, sock_type) {
            (AddressFamily::IPv4 | AddressFamily::IPv6, SocketType::Stream) => {
                // TCP socket
                Ok(Arc::new(TcpSocket::new(id)))
            }
            (AddressFamily::IPv4 | AddressFamily::IPv6, SocketType::Datagram) => {
                // UDP socket
                Ok(Arc::new(UdpSocket::new(id)))
            }
            (AddressFamily::IPv4 | AddressFamily::IPv6, SocketType::Raw) => {
                // Raw socket
                Ok(Arc::new(RawSocket::new(id, protocol as u16)))
            }
            _ => Err(NetError::AddressFamilyNotSupported),
        }
    }
}

/// Global socket manager
pub struct SocketManager {
    /// Active sockets
    sockets: Vec<Arc<dyn Socket>>,
    /// Maximum sockets
    max_sockets: usize,
}

impl SocketManager {
    /// Create a new socket manager
    pub const fn new() -> Self {
        Self {
            sockets: Vec::new(),
            max_sockets: 1024,
        }
    }

    /// Add a socket
    pub fn add_socket(&mut self, socket: Arc<dyn Socket>) -> NetResult<()> {
        if self.sockets.len() >= self.max_sockets {
            return Err(NetError::NoBufferSpace);
        }
        self.sockets.push(socket);
        Ok(())
    }

    /// Remove a socket
    pub fn remove_socket(&mut self, id: SocketId) -> NetResult<()> {
        let index = self.sockets.iter().position(|s| s.id() == id);
        if let Some(idx) = index {
            self.sockets.remove(idx);
            Ok(())
        } else {
            Err(NetError::InvalidSocket)
        }
    }

    /// Get a socket by ID
    pub fn get_socket(&self, id: SocketId) -> Option<Arc<dyn Socket>> {
        self.sockets.iter().find(|s| s.id() == id).cloned()
    }

    /// Get all sockets
    pub fn sockets(&self) -> &[Arc<dyn Socket>] {
        &self.sockets
    }

    /// Get the number of sockets
    pub fn len(&self) -> usize {
        self.sockets.len()
    }

    /// Check if there are any sockets
    pub fn is_empty(&self) -> bool {
        self.sockets.is_empty()
    }
}

/// Global socket manager
lazy_static! {
    static ref SOCKET_MANAGER: Mutex<SocketManager> =
        Mutex::new(SocketManager::new());
}

/// Initialize socket subsystem
pub fn init() {
    log::debug!("Socket subsystem initialized");
}

/// Create a new socket
pub fn create_socket(
    family: AddressFamily,
    sock_type: SocketType,
    protocol: u32,
) -> NetResult<Arc<dyn Socket>> {
    let socket = SocketFactory::create_socket(family, sock_type, protocol)?;
    SOCKET_MANAGER.lock().add_socket(socket.clone())?;
    Ok(socket)
}

/// Close a socket
pub fn close_socket(id: SocketId) -> NetResult<()> {
    SOCKET_MANAGER.lock().remove_socket(id)
}

/// Get a socket by ID
pub fn get_socket(id: SocketId) -> Option<Arc<dyn Socket>> {
    SOCKET_MANAGER.lock().get_socket(id)
}

/// Get all sockets
pub fn sockets() -> Vec<Arc<dyn Socket>> {
    SOCKET_MANAGER.lock().sockets().to_vec()
}

/// Get the number of active sockets
pub fn socket_count() -> usize {
    SOCKET_MANAGER.lock().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tcp_socket() {
        let socket = TcpSocket::new(1);
        assert_eq!(socket.id(), 1);
        assert_eq!(socket.socket_type(), SocketType::Stream);
        assert_eq!(socket.state(), SocketState::Open);

        let addr = SocketAddress::ipv4([127, 0, 0, 1], 8080);
        assert!(socket.bind(&addr).is_ok());
        assert_eq!(socket.state(), SocketState::Bound);
    }

    #[test]
    fn test_udp_socket() {
        let socket = UdpSocket::new(2);
        assert_eq!(socket.id(), 2);
        assert_eq!(socket.socket_type(), SocketType::Datagram);

        let addr = SocketAddress::ipv4([127, 0, 0, 1], 8080);
        assert!(socket.bind(&addr).is_ok());
    }

    #[test]
    fn test_socket_factory() {
        let tcp = SocketFactory::create_socket(AddressFamily::IPv4, SocketType::Stream, 0);
        assert!(tcp.is_ok());

        let udp = SocketFactory::create_socket(AddressFamily::IPv4, SocketType::Datagram, 0);
        assert!(udp.is_ok());

        let raw = SocketFactory::create_socket(AddressFamily::IPv4, SocketType::Raw, 1);
        assert!(raw.is_ok());

        let unsupported = SocketFactory::create_socket(AddressFamily::Unix, SocketType::Stream, 0);
        assert!(unsupported.is_err());
    }

    #[test]
    fn test_socket_manager() {
        let mut manager = SocketManager::new();
        assert!(manager.is_empty());

        let socket = SocketFactory::create_socket(AddressFamily::IPv4, SocketType::Stream, 0).unwrap();
        assert!(manager.add_socket(socket).is_ok());
        assert_eq!(manager.len(), 1);

        let id = manager.sockets()[0].id();
        assert!(manager.remove_socket(id).is_ok());
        assert!(manager.is_empty());
    }
}