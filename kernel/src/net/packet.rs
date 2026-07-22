//! Network packet handling
//!
//! This module provides packet structures and manipulation for
//! network communication.

use alloc::vec::Vec;
use alloc::string::String;

/// Network packet structure
#[derive(Debug, Clone)]
pub struct Packet {
    /// Packet data
    data: Vec<u8>,
    /// Packet length
    length: usize,
    /// Packet metadata
    metadata: PacketMetadata,
}

/// Packet metadata
#[derive(Debug, Clone, Copy)]
pub struct PacketMetadata {
    /// Source address
    pub source: PacketAddress,
    /// Destination address
    pub destination: PacketAddress,
    /// Protocol type
    pub protocol: ProtocolType,
    /// Interface index
    pub interface_index: u32,
    /// Timestamp
    pub timestamp: u64,
}

impl PacketMetadata {
    /// Create new packet metadata
    pub const fn new() -> Self {
        Self {
            source: PacketAddress::None,
            destination: PacketAddress::None,
            protocol: ProtocolType::Unknown,
            interface_index: 0,
            timestamp: 0,
        }
    }

    /// Set the source address
    pub fn with_source(mut self, source: PacketAddress) -> Self {
        self.source = source;
        self
    }

    /// Set the destination address
    pub fn with_destination(mut self, destination: PacketAddress) -> Self {
        self.destination = destination;
        self
    }

    /// Set the protocol
    pub fn with_protocol(mut self, protocol: ProtocolType) -> Self {
        self.protocol = protocol;
        self
    }
}

/// Packet address
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketAddress {
    /// Ethernet MAC address
    Mac([u8; 6]),
    /// IPv4 address
    Ipv4([u8; 4]),
    /// IPv6 address
    Ipv6([u8; 16]),
    /// None
    None,
}

impl PacketAddress {
    /// Create a MAC address
    pub fn mac(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8) -> Self {
        Self::Mac([a, b, c, d, e, f])
    }

    /// Create an IPv4 address
    pub fn ipv4(a: u8, b: u8, c: u8, d: u8) -> Self {
        Self::Ipv4([a, b, c, d])
    }

    /// Get the address as a string
    pub fn to_string(&self) -> String {
        match self {
            Self::Mac(octets) => {
                format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                        octets[0], octets[1], octets[2],
                        octets[3], octets[4], octets[5])
            }
            Self::Ipv4(octets) => {
                format!("{}.{}.{}.{}", octets[0], octets[1], octets[2], octets[3])
            }
            Self::Ipv6(octets) => {
                let mut s = String::new();
                for i in (0..16).step_by(2) {
                    if i > 0 {
                        s.push(':');
                    }
                    s.push_str(&format!("{:02x}{:02x}", octets[i], octets[i + 1]));
                }
                s
            }
            Self::None => "none".to_string(),
        }
    }

    /// Check if the address is broadcast
    pub fn is_broadcast(&self) -> bool {
        match self {
            Self::Mac(octets) => octets.iter().all(|&b| b == 0xFF),
            Self::Ipv4(octets) => octets.iter().all(|&b| b == 0xFF),
            _ => false,
        }
    }

    /// Check if the address is multicast
    pub fn is_multicast(&self) -> bool {
        match self {
            Self::Mac(octets) => (octets[0] & 0x01) != 0,
            Self::Ipv4(octets) => (octets[0] & 0xF0) == 0xE0,
            Self::Ipv6(octets) => octets[0] == 0xFF,
            _ => false,
        }
    }
}

/// Protocol type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolType {
    /// Ethernet protocol
    Ethernet(EtherType),
    /// IPv4 protocol
    IPv4(IPv4Protocol),
    /// IPv6 protocol
    IPv6(IPv6Protocol),
    /// Unknown protocol
    Unknown,
}

/// Ethernet protocol type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtherType {
    /// IPv4
    Ipv4 = 0x0800,
    /// IPv6
    Ipv6 = 0x86DD,
    /// ARP
    Arp = 0x0806,
    /// VLAN
    Vlan = 0x8100,
    /// PPPoE
    Pppoe = 0x8864,
    /// MPLS
    Mpls = 0x8847,
    /// Jumbo frame
    Jumbo = 0x8870,
}

impl EtherType {
    /// Get the EtherType value
    pub const fn value(&self) -> u16 {
        *self as u16
    }

    /// Get the EtherType from a value
    pub const fn from_value(value: u16) -> Option<Self> {
        match value {
            0x0800 => Some(Self::Ipv4),
            0x86DD => Some(Self::Ipv6),
            0x0806 => Some(Self::Arp),
            0x8100 => Some(Self::Vlan),
            0x8864 => Some(Self::Pppoe),
            0x8847 => Some(Self::Mpls),
            0x8870 => Some(Self::Jumbo),
            _ => None,
        }
    }
}

/// IPv4 protocol type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IPv4Protocol {
    /// ICMP
    Icmp = 1,
    /// TCP
    Tcp = 6,
    /// UDP
    Udp = 17,
    /// IGMP
    Igmp = 2,
    /// ESP
    Esp = 50,
    /// AH
    Ah = 51,
    /// GRE
    Gre = 47,
    /// SCTP
    Sctp = 132,
}

impl IPv4Protocol {
    /// Get the protocol value
    pub const fn value(&self) -> u8 {
        *self as u8
    }

    /// Get the protocol from a value
    pub const fn from_value(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Icmp),
            6 => Some(Self::Tcp),
            17 => Some(Self::Udp),
            2 => Some(Self::Igmp),
            50 => Some(Self::Esp),
            51 => Some(Self::Ah),
            47 => Some(Self::Gre),
            132 => Some(Self::Sctp),
            _ => None,
        }
    }
}

/// IPv6 protocol type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IPv6Protocol {
    /// ICMPv6
    Icmpv6 = 58,
    /// TCP
    Tcp = 6,
    /// UDP
    Udp = 17,
    /// IPv6 over IPv4
    Ipv6 = 41,
    /// Routing header
    Routing = 43,
    /// Fragment header
    Fragment = 44,
    /// ESP
    Esp = 50,
    /// AH
    Ah = 51,
    /// No next header
    NoNext = 59,
}

impl IPv6Protocol {
    /// Get the protocol value
    pub const fn value(&self) -> u8 {
        *self as u8
    }

    /// Get the protocol from a value
    pub const fn from_value(value: u8) -> Option<Self> {
        match value {
            58 => Some(Self::Icmpv6),
            6 => Some(Self::Tcp),
            17 => Some(Self::Udp),
            41 => Some(Self::Ipv6),
            43 => Some(Self::Routing),
            44 => Some(Self::Fragment),
            50 => Some(Self::Esp),
            51 => Some(Self::Ah),
            59 => Some(Self::NoNext),
            _ => None,
        }
    }
}

impl Packet {
    /// Create a new empty packet
    pub const fn new() -> Self {
        Self {
            data: Vec::new(),
            length: 0,
            metadata: PacketMetadata::new(),
        }
    }

    /// Create a new packet with data
    pub fn with_data(data: Vec<u8>) -> Self {
        let length = data.len();
        Self {
            data,
            length,
            metadata: PacketMetadata::new(),
        }
    }

    /// Set the packet data
    pub fn set_data(&mut self, data: Vec<u8>) {
        self.length = data.len();
        self.data = data;
    }

    /// Get the packet data
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Get the packet data as mutable
    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// Get the packet length
    pub fn len(&self) -> usize {
        self.length
    }

    /// Check if the packet is empty
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// Get the packet metadata
    pub fn metadata(&self) -> &PacketMetadata {
        &self.metadata
    }

    /// Get the packet metadata as mutable
    pub fn metadata_mut(&mut self) -> &mut PacketMetadata {
        &mut self.metadata
    }

    /// Set the packet metadata
    pub fn set_metadata(&mut self, metadata: PacketMetadata) {
        self.metadata = metadata;
    }

    /// Get the source address
    pub fn source(&self) -> PacketAddress {
        self.metadata.source
    }

    /// Get the destination address
    pub fn destination(&self) -> PacketAddress {
        self.metadata.destination
    }

    /// Get the protocol
    pub fn protocol(&self) -> ProtocolType {
        self.metadata.protocol
    }

    /// Parse Ethernet frame
    pub fn parse_ethernet(data: &[u8]) -> Option<(EtherType, &[u8])> {
        if data.len() < 14 {
            return None;
        }

        let eth_type = u16::from_be_bytes([data[12], data[13]]);
        let ether_type = EtherType::from_value(eth_type)?;
        let payload = &data[14..];

        Some((ether_type, payload))
    }

    /// Parse IPv4 packet
    pub fn parse_ipv4(data: &[u8]) -> Option<(IPv4Protocol, &[u8], &[u8])> {
        if data.len() < 20 {
            return None;
        }

        let header_len = ((data[0] & 0x0F) * 4) as usize;
        if data.len() < header_len {
            return None;
        }

        let protocol = IPv4Protocol::from_value(data[9])?;
        let src_ip = &data[12..16];
        let dst_ip = &data[16..20];
        let payload = &data[header_len..];

        Some((protocol, src_ip, dst_ip))
    }

    /// Parse TCP segment
    pub fn parse_tcp(data: &[u8]) -> Option<(u16, u16, u32, u32, &[u8])> {
        if data.len() < 20 {
            return None;
        }

        let src_port = u16::from_be_bytes([data[0], data[1]]);
        let dst_port = u16::from_be_bytes([data[2], data[3]]);
        let seq_num = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
        let ack_num = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);
        let data_offset = ((data[12] >> 4) * 4) as usize;
        let payload = &data[data_offset..];

        Some((src_port, dst_port, seq_num, ack_num, payload))
    }

    /// Parse UDP datagram
    pub fn parse_udp(data: &[u8]) -> Option<(u16, u16, &[u8])> {
        if data.len() < 8 {
            return None;
        }

        let src_port = u16::from_be_bytes([data[0], data[1]]);
        let dst_port = u16::from_be_bytes([data[2], data[3]]);
        let payload = &data[8..];

        Some((src_port, dst_port, payload))
    }

    /// Create an Ethernet frame
    pub fn create_ethernet(
        dst_mac: &[u8; 6],
        src_mac: &[u8; 6],
        ether_type: EtherType,
        payload: &[u8],
    ) -> Vec<u8> {
        let mut frame = Vec::with_capacity(14 + payload.len());

        // Destination MAC
        frame.extend_from_slice(dst_mac);
        // Source MAC
        frame.extend_from_slice(src_mac);
        // EtherType
        frame.extend_from_slice(&ether_type.value().to_be_bytes());
        // Payload
        frame.extend_from_slice(payload);

        frame
    }

    /// Create an IPv4 packet
    pub fn create_ipv4(
        src_ip: &[u8; 4],
        dst_ip: &[u8; 4],
        protocol: IPv4Protocol,
        payload: &[u8],
    ) -> Vec<u8> {
        let total_len = 20 + payload.len();
        let mut packet = Vec::with_capacity(total_len);

        // Version (4) and Header Length (5)
        packet.push(0x45);
        // DSCP and ECN
        packet.push(0);
        // Total length
        packet.extend_from_slice(&(total_len as u16).to_be_bytes());
        // Identification
        packet.extend_from_slice(&[0, 0]);
        // Flags and Fragment Offset
        packet.extend_from_slice(&[0x40, 0]);
        // TTL
        packet.push(64);
        // Protocol
        packet.push(protocol.value());
        // Header Checksum (placeholder)
        packet.extend_from_slice(&[0, 0]);
        // Source IP
        packet.extend_from_slice(src_ip);
        // Destination IP
        packet.extend_from_slice(dst_ip);
        // Payload
        packet.extend_from_slice(payload);

        // Calculate checksum
        let checksum = ip_checksum(&packet);
        packet[10] = (checksum >> 8) as u8;
        packet[11] = (checksum & 0xFF) as u8;

        packet
    }

    /// Create a TCP segment
    pub fn create_tcp(
        src_port: u16,
        dst_port: u16,
        seq_num: u32,
        ack_num: u32,
        flags: u8,
        window: u16,
        payload: &[u8],
    ) -> Vec<u8> {
        let header_len = 5; // 5 * 4 = 20 bytes
        let total_len = header_len * 4 + payload.len();
        let mut segment = Vec::with_capacity(total_len);

        // Source port
        segment.extend_from_slice(&src_port.to_be_bytes());
        // Destination port
        segment.extend_from_slice(&dst_port.to_be_bytes());
        // Sequence number
        segment.extend_from_slice(&seq_num.to_be_bytes());
        // Acknowledgment number
        segment.extend_from_slice(&ack_num.to_be_bytes());
        // Data offset (5) and flags
        segment.push((header_len << 4) | 0);
        segment.push(flags);
        // Window size
        segment.extend_from_slice(&window.to_be_bytes());
        // Checksum (placeholder)
        segment.extend_from_slice(&[0, 0]);
        // Urgent pointer
        segment.extend_from_slice(&[0, 0]);
        // Payload
        segment.extend_from_slice(payload);

        // Calculate checksum
        let checksum = tcp_checksum(&segment, src_ip, dst_ip);
        segment[16] = (checksum >> 8) as u8;
        segment[17] = (checksum & 0xFF) as u8;

        segment
    }

    /// Create a UDP datagram
    pub fn create_udp(
        src_port: u16,
        dst_port: u16,
        payload: &[u8],
    ) -> Vec<u8> {
        let total_len = 8 + payload.len();
        let mut datagram = Vec::with_capacity(total_len);

        // Source port
        datagram.extend_from_slice(&src_port.to_be_bytes());
        // Destination port
        datagram.extend_from_slice(&dst_port.to_be_bytes());
        // Length
        datagram.extend_from_slice(&(total_len as u16).to_be_bytes());
        // Checksum (placeholder)
        datagram.extend_from_slice(&[0, 0]);
        // Payload
        datagram.extend_from_slice(payload);

        // Calculate checksum
        let checksum = udp_checksum(&datagram, src_ip, dst_ip);
        datagram[6] = (checksum >> 8) as u8;
        datagram[7] = (checksum & 0xFF) as u8;

        datagram
    }
}

impl Default for Packet {
    fn default() -> Self {
        Self::new()
    }
}

/// Calculate IP checksum
fn ip_checksum(data: &[u8]) -> u16 {
    let mut sum = 0u32;
    let mut i = 0;

    while i + 1 < data.len() {
        sum += u16::from_be_bytes([data[i], data[i + 1]]) as u32;
        i += 2;
    }

    if i < data.len() {
        sum += (data[i] as u32) << 8;
    }

    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }

    !(sum as u16)
}

/// Calculate TCP checksum (placeholder)
fn tcp_checksum(_segment: &[u8], _src_ip: &[u8], _dst_ip: &[u8]) -> u16 {
    // TODO: Implement proper TCP checksum
    0
}

/// Calculate UDP checksum (placeholder)
fn udp_checksum(_datagram: &[u8], _src_ip: &[u8], _dst_ip: &[u8]) -> u16 {
    // TODO: Implement proper UDP checksum
    0
}

/// Placeholder source IP for TCP/UDP checksum
const src_ip: [u8; 4] = [0, 0, 0, 0];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_new() {
        let packet = Packet::new();
        assert!(packet.is_empty());
        assert_eq!(packet.len(), 0);
    }

    #[test]
    fn test_packet_with_data() {
        let data = vec![1, 2, 3, 4];
        let packet = Packet::with_data(data.clone());
        assert_eq!(packet.len(), 4);
        assert_eq!(packet.data(), &data);
    }

    #[test]
    fn test_packet_address() {
        let mac = PacketAddress::mac(0x01, 0x02, 0x03, 0x04, 0x05, 0x06);
        assert_eq!(mac.to_string(), "01:02:03:04:05:06");
        assert!(mac.is_multicast());

        let ip = PacketAddress::ipv4(192, 168, 1, 1);
        assert_eq!(ip.to_string(), "192.168.1.1");
    }

    #[test]
    fn test_ether_type() {
        assert_eq!(EtherType::Ipv4.value(), 0x0800);
        assert_eq!(EtherType::Ipv6.value(), 0x86DD);
        assert_eq!(EtherType::Arp.value(), 0x0806);

        assert_eq!(EtherType::from_value(0x0800), Some(EtherType::Ipv4));
        assert_eq!(EtherType::from_value(0x0806), Some(EtherType::Arp));
        assert_eq!(EtherType::from_value(0x1234), None);
    }

    #[test]
    fn test_ipv4_protocol() {
        assert_eq!(IPv4Protocol::Tcp.value(), 6);
        assert_eq!(IPv4Protocol::Udp.value(), 17);
        assert_eq!(IPv4Protocol::Icmp.value(), 1);

        assert_eq!(IPv4Protocol::from_value(6), Some(IPv4Protocol::Tcp));
        assert_eq!(IPv4Protocol::from_value(17), Some(IPv4Protocol::Udp));
        assert_eq!(IPv4Protocol::from_value(99), None);
    }
}