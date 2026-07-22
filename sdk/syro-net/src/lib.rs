//! Syro OS Networking SDK
//!
//! This crate provides networking functionality for Syro OS applications including:
//! - HTTP client and server
//! - TCP and UDP sockets
//! - DNS resolution
//! - URL parsing
//! - Network utilities

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod http;
pub mod socket;

// Re-export for convenience
pub use http::{HttpClient, HttpRequest, HttpResponse, HttpMethod, HttpHeaders, HttpStatus};
pub use socket::{TcpStream, TcpListener, UdpSocket, SocketAddress, AddressFamily, SocketType};

// Re-export SDK types
pub use syro_sdk::{SdkResult, SdkError};

/// Networking version
pub const NET_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Networking initialization state
static NET_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the networking SDK
pub fn init() -> Result<(), NetError> {
    if NET_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize networking
    // TODO: Initialize networking

    NET_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Networking SDK initialized");
    Ok(())
}

/// Shutdown the networking SDK
pub fn shutdown() {
    if !NET_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    NET_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Networking SDK shutdown");
}

/// Check if the networking SDK is initialized
pub fn is_initialized() -> bool {
    NET_INITIALIZED.load(Ordering::Acquire)
}

/// Networking error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Invalid address
    InvalidAddress,
    /// Invalid port
    InvalidPort,
    /// Connection refused
    ConnectionRefused,
    /// Connection reset
    ConnectionReset,
    /// Connection timeout
    ConnectionTimeout,
    /// Host unreachable
    HostUnreachable,
    /// Network unreachable
    NetworkUnreachable,
    /// Address already in use
    AddressInUse,
    /// Address not available
    AddressNotAvailable,
    /// Socket not found
    SocketNotFound,
    /// Socket already bound
    SocketAlreadyBound,
    /// Socket not bound
    SocketNotBound,
    /// Socket not connected
    SocketNotConnected,
    /// Socket closed
    SocketClosed,
    /// Would block
    WouldBlock,
    /// Operation in progress
    OperationInProgress,
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// Permission denied
    PermissionDenied,
    /// Protocol error
    ProtocolError,
    /// Not implemented
    NotImplemented,
    /// DNS resolution failed
    DnsFailed,
    /// TLS error
    TlsError,
    /// HTTP error
    HttpError,
}

impl core::fmt::Display for NetError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Networking SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "Networking SDK already initialized"),
            Self::InvalidAddress => write!(f, "Invalid address"),
            Self::InvalidPort => write!(f, "Invalid port"),
            Self::ConnectionRefused => write!(f, "Connection refused"),
            Self::ConnectionReset => write!(f, "Connection reset"),
            Self::ConnectionTimeout => write!(f, "Connection timeout"),
            Self::HostUnreachable => write!(f, "Host unreachable"),
            Self::NetworkUnreachable => write!(f, "Network unreachable"),
            Self::AddressInUse => write!(f, "Address already in use"),
            Self::AddressNotAvailable => write!(f, "Address not available"),
            Self::SocketNotFound => write!(f, "Socket not found"),
            Self::SocketAlreadyBound => write!(f, "Socket already bound"),
            Self::SocketNotBound => write!(f, "Socket not bound"),
            Self::SocketNotConnected => write!(f, "Socket not connected"),
            Self::SocketClosed => write!(f, "Socket closed"),
            Self::WouldBlock => write!(f, "Would block"),
            Self::OperationInProgress => write!(f, "Operation in progress"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::ProtocolError => write!(f, "Protocol error"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::DnsFailed => write!(f, "DNS resolution failed"),
            Self::TlsError => write!(f, "TLS error"),
            Self::HttpError => write!(f, "HTTP error"),
        }
    }
}

/// Networking result type
pub type NetResult<T> = core::result::Result<T, NetError>;

/// Convert NetError to SdkError
impl From<NetError> for syro_sdk::SdkError {
    fn from(err: NetError) -> Self {
        match err {
            NetError::NotInitialized => syro_sdk::SdkError::NotInitialized,
            NetError::AlreadyInitialized => syro_sdk::SdkError::AlreadyInitialized,
            NetError::InvalidAddress => syro_sdk::SdkError::InvalidArgument,
            NetError::InvalidPort => syro_sdk::SdkError::InvalidArgument,
            NetError::ConnectionRefused => syro_sdk::SdkError::PermissionDenied,
            NetError::ConnectionReset => syro_sdk::SdkError::InvalidState,
            NetError::ConnectionTimeout => syro_sdk::SdkError::InvalidState,
            NetError::HostUnreachable => syro_sdk::SdkError::InvalidState,
            NetError::NetworkUnreachable => syro_sdk::SdkError::InvalidState,
            NetError::AddressInUse => syro_sdk::SdkError::PermissionDenied,
            NetError::AddressNotAvailable => syro_sdk::SdkError::InvalidArgument,
            NetError::SocketNotFound => syro_sdk::SdkError::ServiceNotFound,
            NetError::SocketAlreadyBound => syro_sdk::SdkError::InvalidState,
            NetError::SocketNotBound => syro_sdk::SdkError::InvalidState,
            NetError::SocketNotConnected => syro_sdk::SdkError::InvalidState,
            NetError::SocketClosed => syro_sdk::SdkError::InvalidState,
            NetError::WouldBlock => syro_sdk::SdkError::InvalidState,
            NetError::OperationInProgress => syro_sdk::SdkError::InvalidState,
            NetError::InvalidArgument => syro_sdk::SdkError::InvalidArgument,
            NetError::OutOfMemory => syro_sdk::SdkError::OutOfMemory,
            NetError::PermissionDenied => syro_sdk::SdkError::PermissionDenied,
            NetError::ProtocolError => syro_sdk::SdkError::InvalidState,
            NetError::NotImplemented => syro_sdk::SdkError::NotImplemented,
            NetError::DnsFailed => syro_sdk::SdkError::InvalidArgument,
            NetError::TlsError => syro_sdk::SdkError::InvalidState,
            NetError::HttpError => syro_sdk::SdkError::InvalidState,
        }
    }
}

/// IP address
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpAddress {
    /// IPv4 address
    V4([u8; 4]),
    /// IPv6 address
    V6([u8; 16]),
}

impl IpAddress {
    /// Create an IPv4 address
    pub const fn v4(a: u8, b: u8, c: u8, d: u8) -> Self {
        Self::V4([a, b, c, d])
    }

    /// Create an IPv6 address
    pub const fn v6(addr: [u8; 16]) -> Self {
        Self::V6(addr)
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
        }
    }

    /// Check if the address is IPv4
    pub fn is_v4(&self) -> bool {
        matches!(self, Self::V4(_))
    }

    /// Check if the address is IPv6
    pub fn is_v6(&self) -> bool {
        matches!(self, Self::V6(_))
    }

    /// Check if the address is loopback (127.0.0.1 or ::1)
    pub fn is_loopback(&self) -> bool {
        match self {
            Self::V4(octets) => octets[0] == 127,
            Self::V6(octets) => octets == &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
        }
    }

    /// Check if the address is broadcast (255.255.255.255)
    pub fn is_broadcast(&self) -> bool {
        match self {
            Self::V4(octets) => octets == &[255, 255, 255, 255],
            Self::V6(_) => false,
        }
    }
}

/// DNS resolution
pub fn resolve_hostname(hostname: &str) -> NetResult<IpAddress> {
    // TODO: Implement DNS resolution
    log::debug!("Resolving hostname: {}", hostname);
    
    // For now, try to parse as IP address
    if let Ok(ip) = parse_ipv4(hostname) {
        return Ok(IpAddress::V4(ip));
    }
    
    Err(NetError::DnsFailed)
}

/// Parse an IPv4 address from a string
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
    fn test_net_init() {
        assert!(!is_initialized());

        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }

    #[test]
    fn test_ip_address() {
        let ip = IpAddress::v4(192, 168, 1, 1);
        assert_eq!(ip.to_string(), "192.168.1.1");
        assert!(ip.is_v4());
        assert!(!ip.is_v6());
        assert!(!ip.is_loopback());

        let ip = IpAddress::v6([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        assert!(ip.is_loopback());

        let ip = IpAddress::v4(127, 0, 0, 1);
        assert!(ip.is_loopback());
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