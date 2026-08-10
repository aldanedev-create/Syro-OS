use alloc::string::ToString;
//Networking implementation for the Syro OS standard library

use crate::{StdResult, StdError};
use alloc::string::String;
use alloc::vec::Vec;

use syro_abi::{AddressFamily, SocketType, SocketAddress};
use syro_syscall::user;

/// Network initialization
pub fn init() {
    log::debug!("Network initialized");
}

/// Network finalization
pub fn fini() {
    log::debug!("Network finalized");
}

/// IP address types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpAddr {
    /// IPv4 address
    V4([u8; 4]),
    /// IPv6 address
    V6([u8; 16]),
}

impl IpAddr {
    /// Create an IPv4 address
    pub const fn v4(a: u8, b: u8, c: u8, d: u8) -> Self {
        Self::V4([a, b, c, d])
    }

    /// Create an IPv6 address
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
                let mut s = String::new();
                for i in (0..16).step_by(2) {
                    if i > 0 {
                        s.push(':');
                    }
                    s.push_str(&format!("{:02x}{:02x}", octets[i], octets[i + 1]));
                }
                s
            }
        }
    }
}

/// Socket address
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocketAddr {
    /// IP address
    pub ip: IpAddr,
    /// Port number
    pub port: u16,
}

impl SocketAddr {
    /// Create a new socket address
    pub const fn new(ip: IpAddr, port: u16) -> Self {
        Self { ip, port }
    }

    /// Convert to syro_abi::SocketAddress
    pub fn to_abi(&self) -> SocketAddress {
        match self.ip {
            IpAddr::V4(octets) => {
                SocketAddress::ipv4(octets[0], octets[1], octets[2], octets[3], self.port)
            }
            IpAddr::V6(octets) => {
                SocketAddress::ipv6(octets, self.port)
            }
        }
    }

    /// Convert from syro_abi::SocketAddress
    pub fn from_abi(addr: &SocketAddress) -> Self {
        match addr.family {
            AddressFamily::IPv4 => {
                let octets = [addr.addr[0], addr.addr[1], addr.addr[2], addr.addr[3]];
                Self {
                    ip: IpAddr::V4(octets),
                    port: addr.port,
                }
            }
            AddressFamily::IPv6 => {
                Self {
                    ip: IpAddr::V6(addr.addr),
                    port: addr.port,
                }
            }
            AddressFamily::Unix => {
                // Unix domain socket - use IPv4 loopback as fallback
                Self {
                    ip: IpAddr::V4([127, 0, 0, 1]),
                    port: addr.port,
                }
            }
        }
    }
}

/// TCP stream
pub struct TcpStream {
    /// File descriptor
    fd: i32,
}

impl TcpStream {
    /// Connect to a remote address
    pub fn connect(addr: &SocketAddr) -> StdResult<Self> {
        let fd = user::socket(AddressFamily::IPv4, SocketType::Stream)
            .map_err(|e| StdError::from(e.to_string().len() as i32))?;

        let addr_abi = addr.to_abi();
        user::bind(fd, &addr_abi)
            .map_err(|e| StdError::from(e.to_string().len() as i32))?;

        user::connect(fd, &addr_abi)
            .map_err(|e| StdError::from(e.to_string().len() as i32))?;

        Ok(Self { fd })
    }

    /// Read from the stream
    pub fn read(&self, buffer: &mut [u8]) -> StdResult<usize> {
        user::receive(self.fd, buffer)
            .map_err(|e| StdError::from(e.to_string().len() as i32))
    }

    /// Write to the stream
    pub fn write(&self, buffer: &[u8]) -> StdResult<usize> {
        user::send(self.fd, buffer)
            .map_err(|e| StdError::from(e.to_string().len() as i32))
    }

    /// Close the stream
    pub fn close(self) -> StdResult<()> {
        user::socket_close(self.fd)
            .map_err(|e| StdError::from(e.to_string().len() as i32))
    }

    /// Get the file descriptor
    pub fn fd(&self) -> i32 {
        self.fd
    }
}

/// TCP listener
pub struct TcpListener {
    /// File descriptor
    fd: i32,
}

impl TcpListener {
    /// Bind and listen on a local address
    pub fn bind(addr: &SocketAddr) -> StdResult<Self> {
        let fd = user::socket(AddressFamily::IPv4, SocketType::Stream)
            .map_err(|e| StdError::from(e.to_string().len() as i32))?;

        let addr_abi = addr.to_abi();
        user::bind(fd, &addr_abi)
            .map_err(|e| StdError::from(e.to_string().len() as i32))?;

        user::listen(fd, 128)
            .map_err(|e| StdError::from(e.to_string().len() as i32))?;

        Ok(Self { fd })
    }

    /// Accept a new connection
    pub fn accept(&self) -> StdResult<TcpStream> {
        let fd = user::accept(self.fd)
            .map_err(|e| StdError::from(e.to_string().len() as i32))?;

        Ok(TcpStream { fd })
    }

    /// Close the listener
    pub fn close(self) -> StdResult<()> {
        user::socket_close(self.fd)
            .map_err(|e| StdError::from(e.to_string().len() as i32))
    }

    /// Get the file descriptor
    pub fn fd(&self) -> i32 {
        self.fd
    }
}

/// UDP socket
pub struct UdpSocket {
    /// File descriptor
    fd: i32,
}

impl UdpSocket {
    /// Create a new UDP socket
    pub fn new() -> StdResult<Self> {
        let fd = user::socket(AddressFamily::IPv4, SocketType::Datagram)
            .map_err(|e| StdError::from(e.as_i32()))?;

        Ok(Self { fd })
    }

    /// Bind to a local address
    pub fn bind(&self, addr: &SocketAddr) -> StdResult<()> {
        let addr_abi = addr.to_abi();
        user::bind(self.fd, &addr_abi)
            .map_err(|e| StdError::from(e.as_i32()))
    }

    /// Send data to a remote address
    pub fn send_to(&self, addr: &SocketAddr, buffer: &[u8]) -> StdResult<usize> {
        let addr_abi = addr.to_abi();
        user::send_to(self.fd, &addr_abi, buffer)
            .map_err(|e| StdError::from(e.as_i32()))
    }

    /// Receive data from a remote address
    pub fn receive_from(&self, buffer: &mut [u8]) -> StdResult<(usize, SocketAddr)> {
        let (bytes, addr_abi) = user::receive_from(self.fd, buffer)
            .map_err(|e| StdError::from(e.as_i32()))?;

        let addr = SocketAddr::from_abi(&addr_abi);
        Ok((bytes, addr))
    }

    /// Close the socket
    pub fn close(self) -> StdResult<()> {
        user::socket_close(self.fd)
            .map_err(|e| StdError::from(e.to_string().len() as i32))
    }

    /// Get the file descriptor
    pub fn fd(&self) -> i32 {
        self.fd
    }
}

/// Resolve a hostname to an IP address
pub fn resolve_hostname(hostname: &str) -> StdResult<IpAddr> {
    // TODO: Implement DNS resolution
    // For now, try to parse as IP address
    if let Ok(ip) = parse_ipv4(hostname) {
        return Ok(IpAddr::V4(ip));
    }

    // TODO: Use DNS service for resolution
    Err(StdError::NotFound)
}

/// Parse an IPv4 address
fn parse_ipv4(s: &str) -> Result<[u8; 4], ()> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return Err(());
    }

    let mut octets = [0u8; 4];
    for (i, part) in parts.iter().enumerate() {
        if let Ok(val) = part.parse::<u8>() {
            octets[i] = val;
        } else {
            return Err(());
        }
    }

    Ok(octets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ip_addr() {
        let ip = IpAddr::v4(192, 168, 1, 1);
        assert_eq!(ip.to_string(), "192.168.1.1");

        let ip = IpAddr::v6([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        assert!(ip.to_string().starts_with("0102:0304"));
    }

    #[test]
    fn test_socket_addr() {
        let addr = SocketAddr::new(IpAddr::v4(127, 0, 0, 1), 8080);
        assert_eq!(addr.ip.to_string(), "127.0.0.1");
        assert_eq!(addr.port, 8080);
    }

    #[test]
    fn test_parse_ipv4() {
        let result = parse_ipv4("192.168.1.1");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), [192, 168, 1, 1]);

        let result = parse_ipv4("invalid");
        assert!(result.is_err());
    }
}