//! Minimal IPv4 stack: Ethernet, ARP, ICMP, UDP, DHCP-friendly, TCP client.

use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use syro_abi::{errno, NetConfig};

use crate::cpu::TICKS;
use crate::sync::Global;
use crate::virtio;

pub const PROTO_ICMP: u8 = 1;
pub const PROTO_TCP: u8 = 6;
pub const PROTO_UDP: u8 = 17;

#[derive(Clone, Copy)]
struct ArpEntry {
    ip: [u8; 4],
    mac: [u8; 6],
    valid: bool,
    tick: u64,
}

#[derive(Clone, Copy)]
struct PendingPkt {
    next_hop: [u8; 4],
    len: usize,
    data: [u8; 1536],
    used: bool,
}

struct NetState {
    ip: [u8; 4],
    mask: [u8; 4],
    gw: [u8; 4],
    dns: [u8; 4],
    configured: bool,
    arp: [ArpEntry; 16],
    pending: [PendingPkt; 4],
    tx_buf: [u8; 1600],
}

static NET: Global<NetState> = Global::new(NetState {
    ip: [0; 4],
    mask: [0; 4],
    gw: [0; 4],
    dns: [0; 4],
    configured: false,
    arp: [ArpEntry {
        ip: [0; 4],
        mac: [0; 6],
        valid: false,
        tick: 0,
    }; 16],
    pending: [PendingPkt {
        next_hop: [0; 4],
        len: 0,
        data: [0; 1536],
        used: false,
    }; 4],
    tx_buf: [0; 1600],
});

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SockKind {
    Udp,
    Tcp,
    Icmp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TcpState {
    Closed,
    SynSent,
    Established,
    FinWait,
    CloseWait,
}

pub struct TcpInfo {
    pub state: TcpState,
    pub snd_nxt: u32,
    pub snd_una: u32,
    pub rcv_nxt: u32,
    pub iss: u32,
    pub unacked: Vec<u8>,
    pub retrans_tick: u64,
    pub retries: u32,
    pub remote_closed: bool,
    pub refused: bool,
    pub fin_sent: bool,
}

pub struct Socket {
    pub id: u32,
    pub kind: SockKind,
    pub local_port: u16,
    pub remote_ip: [u8; 4],
    pub remote_port: u16,
    pub rx: VecDeque<(Vec<u8>, [u8; 4], u16)>,
    pub tcp: TcpInfo,
    pub icmp_id: u16,
    pub icmp_seq: u16,
    pub bound: bool,
}

struct SockTable {
    socks: Vec<Socket>,
    next_id: u32,
    next_port: u16,
}

static SOCKS: Global<SockTable> = Global::new(SockTable {
    socks: Vec::new(),
    next_id: 1,
    next_port: 40000,
});

fn checksum(data: &[u8]) -> u16 {
    let mut sum = 0u32;
    let mut i = 0;
    while i + 1 < data.len() {
        sum += ((data[i] as u32) << 8) | data[i + 1] as u32;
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

fn checksum_partial(sum: &mut u32, data: &[u8]) {
    let mut i = 0;
    while i + 1 < data.len() {
        *sum += ((data[i] as u32) << 8) | data[i + 1] as u32;
        i += 2;
    }
    if i < data.len() {
        *sum += (data[i] as u32) << 8;
    }
}

fn fold(mut sum: u32) -> u16 {
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

fn ipv4_checksum(hdr: &[u8]) -> u16 {
    checksum(hdr)
}

pub fn mac() -> [u8; 6] {
    virtio::net_mac()
}

pub fn config() -> NetConfig {
    unsafe {
        let n = NET.r();
        NetConfig {
            ip: n.ip,
            mask: n.mask,
            gw: n.gw,
            dns: n.dns,
            mac: virtio::net_mac(),
            up: if n.configured { 1 } else { 0 },
            link: if virtio::net_ready() { 1 } else { 0 },
        }
    }
}

pub fn set_config(ip: [u8; 4], mask: [u8; 4], gw: [u8; 4], dns: [u8; 4]) {
    unsafe {
        let n = NET.m();
        n.ip = ip;
        n.mask = mask;
        n.gw = gw;
        n.dns = dns;
        n.configured = true;
    }
}

pub fn init() {
    if !virtio::init_net() {
        return;
    }
    // Send a gratuitous ARP-ish probe for the gateway once configured later.
}

fn arp_lookup(ip: [u8; 4]) -> Option<[u8; 6]> {
    unsafe {
        let n = NET.r();
        for e in n.arp.iter() {
            if e.valid && e.ip == ip {
                return Some(e.mac);
            }
        }
        None
    }
}

fn arp_update(ip: [u8; 4], mac: [u8; 6]) {
    unsafe {
        let n = NET.m();
        let tick = TICKS.load(core::sync::atomic::Ordering::Relaxed);
        for e in n.arp.iter_mut() {
            if e.valid && e.ip == ip {
                e.mac = mac;
                e.tick = tick;
                return;
            }
        }
        for e in n.arp.iter_mut() {
            if !e.valid {
                e.ip = ip;
                e.mac = mac;
                e.valid = true;
                e.tick = tick;
                return;
            }
        }
        n.arp[0].ip = ip;
        n.arp[0].mac = mac;
        n.arp[0].valid = true;
        n.arp[0].tick = tick;
    }
}

fn send_eth(dst_mac: [u8; 6], ethertype: u16, payload: &[u8]) {
    if !virtio::net_ready() {
        return;
    }
    unsafe {
        let n = NET.m();
        let src = virtio::net_mac();
        let frame = &mut n.tx_buf;
        if payload.len() + 14 > frame.len() {
            return;
        }
        frame[0..6].copy_from_slice(&dst_mac);
        frame[6..12].copy_from_slice(&src);
        frame[12..14].copy_from_slice(&ethertype.to_be_bytes());
        frame[14..14 + payload.len()].copy_from_slice(payload);
        virtio::net_send(&frame[..14 + payload.len()]);
    }
}

fn send_arp_request(target_ip: [u8; 4]) {
    let mut pkt = [0u8; 28];
    pkt[0..2].copy_from_slice(&1u16.to_be_bytes()); // ethernet
    pkt[2..4].copy_from_slice(&0x0800u16.to_be_bytes());
    pkt[4] = 6;
    pkt[5] = 4;
    pkt[6..8].copy_from_slice(&1u16.to_be_bytes()); // request
    let mac = virtio::net_mac();
    let ip = unsafe { NET.r().ip };
    pkt[8..14].copy_from_slice(&mac);
    pkt[14..18].copy_from_slice(&ip);
    pkt[18..24].copy_from_slice(&[0; 6]);
    pkt[24..28].copy_from_slice(&target_ip);
    send_eth([0xFF; 6], 0x0806, &pkt);
}

fn send_arp_reply(dst_mac: [u8; 6], dst_ip: [u8; 4]) {
    let mut pkt = [0u8; 28];
    pkt[0..2].copy_from_slice(&1u16.to_be_bytes());
    pkt[2..4].copy_from_slice(&0x0800u16.to_be_bytes());
    pkt[4] = 6;
    pkt[5] = 4;
    pkt[6..8].copy_from_slice(&2u16.to_be_bytes());
    let mac = virtio::net_mac();
    let ip = unsafe { NET.r().ip };
    pkt[8..14].copy_from_slice(&mac);
    pkt[14..18].copy_from_slice(&ip);
    pkt[18..24].copy_from_slice(&dst_mac);
    pkt[24..28].copy_from_slice(&dst_ip);
    send_eth(dst_mac, 0x0806, &pkt);
}

fn next_hop(dst: [u8; 4]) -> [u8; 4] {
    unsafe {
        let n = NET.r();
        if !n.configured {
            return dst;
        }
        if dst == [255, 255, 255, 255] {
            return dst;
        }
        let same = (0..4).all(|i| (dst[i] & n.mask[i]) == (n.ip[i] & n.mask[i]));
        if same {
            dst
        } else {
            n.gw
        }
    }
}

fn ip_send(dst: [u8; 4], proto: u8, payload: &[u8]) {
    if !virtio::net_ready() {
        return;
    }
    let total = 20 + payload.len();
    if total > 1500 {
        return;
    }
    let mut pkt = [0u8; 1500];
    pkt[0] = 0x45;
    pkt[1] = 0;
    pkt[2..4].copy_from_slice(&(total as u16).to_be_bytes());
    let id = (TICKS.load(core::sync::atomic::Ordering::Relaxed) as u16).wrapping_add(1);
    pkt[4..6].copy_from_slice(&id.to_be_bytes());
    pkt[6..8].copy_from_slice(&0u16.to_be_bytes());
    pkt[8] = 64;
    pkt[9] = proto;
    pkt[10..12].copy_from_slice(&0u16.to_be_bytes());
    let src = unsafe { NET.r().ip };
    pkt[12..16].copy_from_slice(&src);
    pkt[16..20].copy_from_slice(&dst);
    let csum = ipv4_checksum(&pkt[..20]);
    pkt[10..12].copy_from_slice(&csum.to_be_bytes());
    pkt[20..20 + payload.len()].copy_from_slice(payload);
    let frame_payload = &pkt[..total];

    let broadcast = dst == [255, 255, 255, 255]
        || (unsafe {
            let n = NET.r();
            n.configured && dst[0..4] == [n.ip[0] | !n.mask[0], n.ip[1] | !n.mask[1], n.ip[2] | !n.mask[2], n.ip[3] | !n.mask[3]]
        });
    let mac = if broadcast {
        Some([0xFF; 6])
    } else {
        let nh = next_hop(dst);
        match arp_lookup(nh) {
            Some(m) => Some(m),
            None => {
                send_arp_request(nh);
                // Queue the packet until ARP resolves
                unsafe {
                    let n = NET.m();
                    for p in n.pending.iter_mut() {
                        if !p.used {
                            p.used = true;
                            p.next_hop = nh;
                            p.len = frame_payload.len();
                            p.data[..frame_payload.len()].copy_from_slice(frame_payload);
                            break;
                        }
                    }
                }
                None
            }
        }
    };
    if let Some(m) = mac {
        send_eth(m, 0x0800, frame_payload);
    }
}

pub fn on_packet(pkt: &[u8]) {
    if pkt.len() < 14 {
        return;
    }
    let ethertype = u16::from_be_bytes([pkt[12], pkt[13]]);
    let payload = &pkt[14..];
    match ethertype {
        0x0806 => handle_arp(payload),
        0x0800 => handle_ip(payload),
        _ => {}
    }
}

fn handle_arp(p: &[u8]) {
    if p.len() < 28 {
        return;
    }
    let op = u16::from_be_bytes([p[6], p[7]]);
    let sha = [p[8], p[9], p[10], p[11], p[12], p[13]];
    let spa = [p[14], p[15], p[16], p[17]];
    let tpa = [p[24], p[25], p[26], p[27]];
    let my_ip = unsafe { NET.r().ip };
    if op == 1 && tpa == my_ip {
        send_arp_reply(sha, spa);
        arp_update(spa, sha);
    } else if op == 2 {
        arp_update(spa, sha);
    }
    // Flush any pending packets for this next hop
    if op == 2 {
        for i in 0..4 {
            let (matched, len) = unsafe {
                let n = NET.m();
                if n.pending[i].used && n.pending[i].next_hop == spa {
                    n.pending[i].used = false;
                    (true, n.pending[i].len)
                } else {
                    (false, 0)
                }
            };
            if matched {
                let mut tmp = [0u8; 1536];
                unsafe {
                    let n = NET.r();
                    tmp[..len].copy_from_slice(&n.pending[i].data[..len]);
                }
                send_eth(sha, 0x0800, &tmp[..len]);
            }
        }
    }
}

fn handle_ip(p: &[u8]) {
    if p.len() < 20 {
        return;
    }
    let ihl = (p[0] & 0x0F) as usize * 4;
    if ihl < 20 || p.len() < ihl {
        return;
    }
    let total = u16::from_be_bytes([p[2], p[3]]) as usize;
    let total = total.min(p.len());
    let proto = p[9];
    let src_ip = [p[12], p[13], p[14], p[15]];
    let dst_ip = [p[16], p[17], p[18], p[19]];
    let _ = dst_ip;
    let payload = &p[ihl..total];
    match proto {
        PROTO_ICMP => handle_icmp(src_ip, payload),
        PROTO_UDP => handle_udp(src_ip, payload),
        PROTO_TCP => handle_tcp(src_ip, payload),
        _ => {}
    }
}

fn handle_icmp(src_ip: [u8; 4], p: &[u8]) {
    if p.len() < 8 {
        return;
    }
    let ty = p[0];
    if ty == 8 {
        // Echo request -> reply
        let mut reply = Vec::from(p);
        reply[0] = 0;
        reply[2] = 0;
        reply[3] = 0;
        let csum = checksum(&reply);
        reply[2..4].copy_from_slice(&csum.to_be_bytes());
        let dst = src_ip;
        ip_send(dst, PROTO_ICMP, &reply);
    } else if ty == 0 {
        // Echo reply -> deliver to matching ICMP socket
        let id = u16::from_be_bytes([p[4], p[5]]);
        unsafe {
            let t = SOCKS.m();
            for s in t.socks.iter_mut() {
                if s.kind == SockKind::Icmp && s.icmp_id == id {
                    s.rx.push_back((Vec::from(p), src_ip, 0));
                    let sid = s.id;
                    crate::sched::wake_reason(crate::sched::BlockReason::Net(sid));
                    break;
                }
            }
        }
    }
}

fn handle_udp(src_ip: [u8; 4], p: &[u8]) {
    if p.len() < 8 {
        return;
    }
    let src_port = u16::from_be_bytes([p[0], p[1]]);
    let dst_port = u16::from_be_bytes([p[2], p[3]]);
    let len = u16::from_be_bytes([p[4], p[5]]) as usize;
    if len < 8 || len > p.len() {
        return;
    }
    let payload = &p[8..len];
    unsafe {
        let t = SOCKS.m();
        for s in t.socks.iter_mut() {
            if s.kind == SockKind::Udp && s.local_port == dst_port {
                s.rx.push_back((Vec::from(payload), src_ip, src_port));
                let sid = s.id;
                crate::sched::wake_reason(crate::sched::BlockReason::Net(sid));
                break;
            }
        }
    }
}

fn tcp_checksum(src: [u8; 4], dst: [u8; 4], seg: &[u8]) -> u16 {
    let mut sum = 0u32;
    sum += ((src[0] as u32) << 8) | src[1] as u32;
    sum += ((src[2] as u32) << 8) | src[3] as u32;
    sum += ((dst[0] as u32) << 8) | dst[1] as u32;
    sum += ((dst[2] as u32) << 8) | dst[3] as u32;
    sum += 6u32;
    sum += seg.len() as u32;
    checksum_partial(&mut sum, seg);
    fold(sum)
}

fn tcp_send_seg(sock_idx: usize, seq: u32, ack: u32, flags: u8, data: &[u8]) {
    unsafe {
        let (local_port, remote_ip, remote_port) = {
            let t = SOCKS.r();
            let s = &t.socks[sock_idx];
            (s.local_port, s.remote_ip, s.remote_port)
        };
        let src_ip = NET.r().ip;
        let hlen = 20usize;
        let total = hlen + data.len();
        let mut seg = vec![0u8; total];
        seg[0..2].copy_from_slice(&local_port.to_be_bytes());
        seg[2..4].copy_from_slice(&remote_port.to_be_bytes());
        seg[4..8].copy_from_slice(&seq.to_be_bytes());
        seg[8..12].copy_from_slice(&ack.to_be_bytes());
        seg[12] = 0x50; // data offset 5
        seg[13] = flags;
        seg[14..16].copy_from_slice(&8192u16.to_be_bytes()); // window
        seg[16..18].copy_from_slice(&0u16.to_be_bytes());
        seg[18..20].copy_from_slice(&0u16.to_be_bytes());
        if !data.is_empty() {
            seg[20..].copy_from_slice(data);
        }
        let csum = tcp_checksum(src_ip, remote_ip, &seg);
        seg[16..18].copy_from_slice(&csum.to_be_bytes());
        ip_send(remote_ip, PROTO_TCP, &seg);
    }
}

fn handle_tcp(src_ip: [u8; 4], p: &[u8]) {
    if p.len() < 20 {
        return;
    }
    let src_port = u16::from_be_bytes([p[0], p[1]]);
    let dst_port = u16::from_be_bytes([p[2], p[3]]);
    let seq = u32::from_be_bytes([p[4], p[5], p[6], p[7]]);
    let ack = u32::from_be_bytes([p[8], p[9], p[10], p[11]]);
    let data_off = ((p[12] >> 4) as usize) * 4;
    let flags = p[13];
    if data_off < 20 || data_off > p.len() {
        return;
    }
    let payload = &p[data_off..];
    let fin = flags & 0x01 != 0;
    let syn = flags & 0x02 != 0;
    let rst = flags & 0x04 != 0;
    let ackf = flags & 0x10 != 0;

    unsafe {
        let idx = {
            let t = SOCKS.m();
            let mut found = None;
            for (i, s) in t.socks.iter().enumerate() {
                if s.kind == SockKind::Tcp && s.local_port == dst_port {
                    if (s.remote_ip == src_ip && s.remote_port == src_port)
                        || (s.tcp.state == TcpState::SynSent && s.remote_port == src_port)
                    {
                        found = Some(i);
                        break;
                    }
                }
            }
            found
        };
        let idx = match idx {
            Some(i) => i,
            None => return,
        };
        let sid;
        {
            let t = SOCKS.m();
            let s = &mut t.socks[idx];
            sid = s.id;
            if rst {
                s.tcp.state = TcpState::Closed;
                s.tcp.refused = true;
                crate::sched::wake_reason(crate::sched::BlockReason::Net(sid));
                return;
            }
            match s.tcp.state {
                TcpState::SynSent => {
                    if syn && ackf && ack == s.tcp.snd_nxt {
                        s.remote_ip = src_ip;
                        s.remote_port = src_port;
                        s.tcp.rcv_nxt = seq.wrapping_add(1);
                        s.tcp.snd_una = ack;
                        s.tcp.state = TcpState::Established;
                        s.tcp.retries = 0;
                        // Send ACK
                        tcp_send_seg(idx, s.tcp.snd_nxt, s.tcp.rcv_nxt, 0x10, &[]);
                        crate::sched::wake_reason(crate::sched::BlockReason::Net(sid));
                    }
                }
                TcpState::Established | TcpState::CloseWait | TcpState::FinWait => {
                    if ackf {
                        let una = s.tcp.snd_una;
                        let diff = ack.wrapping_sub(una);
                        if diff > 0 && diff <= s.tcp.unacked.len() as u32 {
                            s.tcp.unacked.drain(0..diff as usize);
                            s.tcp.snd_una = ack;
                        }
                    }
                    if !payload.is_empty() && seq == s.tcp.rcv_nxt {
                        s.tcp.rcv_nxt = s.tcp.rcv_nxt.wrapping_add(payload.len() as u32);
                        s.rx.push_back((Vec::from(payload), src_ip, src_port));
                        tcp_send_seg(idx, s.tcp.snd_nxt, s.tcp.rcv_nxt, 0x10, &[]);
                        crate::sched::wake_reason(crate::sched::BlockReason::Net(sid));
                    } else if !payload.is_empty() {
                        // Out of order or duplicate: send ACK for expected sequence
                        tcp_send_seg(idx, s.tcp.snd_nxt, s.tcp.rcv_nxt, 0x10, &[]);
                    }
                    if fin {
                        s.tcp.rcv_nxt = s.tcp.rcv_nxt.wrapping_add(1);
                        s.tcp.remote_closed = true;
                        s.tcp.state = TcpState::CloseWait;
                        tcp_send_seg(idx, s.tcp.snd_nxt, s.tcp.rcv_nxt, 0x10, &[]);
                        crate::sched::wake_reason(crate::sched::BlockReason::Net(sid));
                    }
                }
                _ => {}
            }
        }
    }
}

// ---- Socket API ------------------------------------------------------------

pub fn socket_create(kind: SockKind) -> u32 {
    unsafe {
        let t = SOCKS.m();
        let id = t.next_id;
        t.next_id += 1;
        let port = t.next_port;
        t.next_port = if t.next_port == 60000 { 40000 } else { t.next_port + 1 };
        t.socks.push(Socket {
            id,
            kind,
            local_port: port,
            remote_ip: [0; 4],
            remote_port: 0,
            rx: VecDeque::new(),
            tcp: TcpInfo {
                state: TcpState::Closed,
                snd_nxt: 0,
                snd_una: 0,
                rcv_nxt: 0,
                iss: 0,
                unacked: Vec::new(),
                retrans_tick: 0,
                retries: 0,
                remote_closed: false,
                refused: false,
                fin_sent: false,
            },
            icmp_id: (id as u16).wrapping_add(0x1000),
            icmp_seq: 0,
            bound: false,
        });
        id
    }
}

fn sock_index(id: u32) -> Option<usize> {
    unsafe {
        let t = SOCKS.r();
        t.socks.iter().position(|s| s.id == id)
    }
}

pub fn bind(id: u32, port: u16) -> Result<(), i64> {
    let idx = sock_index(id).ok_or(-errno::BADF)?;
    unsafe {
        let t = SOCKS.m();
        t.socks[idx].local_port = port;
        t.socks[idx].bound = true;
    }
    Ok(())
}

pub fn sendto(id: u32, data: &[u8], dst_ip: [u8; 4], dst_port: u16) -> Result<usize, i64> {
    let idx = sock_index(id).ok_or(-errno::BADF)?;
    let kind = unsafe { SOCKS.r().socks[idx].kind };
    match kind {
        SockKind::Udp => {
            let src_port = unsafe { SOCKS.r().socks[idx].local_port };
            let mut seg = vec![0u8; 8 + data.len()];
            seg[0..2].copy_from_slice(&src_port.to_be_bytes());
            seg[2..4].copy_from_slice(&dst_port.to_be_bytes());
            seg[4..6].copy_from_slice(&((8 + data.len()) as u16).to_be_bytes());
            seg[6..8].copy_from_slice(&0u16.to_be_bytes());
            seg[8..].copy_from_slice(data);
            ip_send(dst_ip, PROTO_UDP, &seg);
            Ok(data.len())
        }
        SockKind::Icmp => {
            // Build an ICMP echo request: type 8, code 0, checksum, id, seq, payload.
            let (id16, seq) = unsafe {
                let t = SOCKS.m();
                t.socks[idx].icmp_seq = t.socks[idx].icmp_seq.wrapping_add(1);
                (t.socks[idx].icmp_id, t.socks[idx].icmp_seq)
            };
            let mut pkt = vec![0u8; 8 + data.len()];
            pkt[0] = 8;
            pkt[1] = 0;
            pkt[4..6].copy_from_slice(&id16.to_be_bytes());
            pkt[6..8].copy_from_slice(&seq.to_be_bytes());
            pkt[8..].copy_from_slice(data);
            let csum = checksum(&pkt);
            pkt[2..4].copy_from_slice(&csum.to_be_bytes());
            ip_send(dst_ip, PROTO_ICMP, &pkt);
            Ok(data.len())
        }
        SockKind::Tcp => {
            unsafe {
                let t = SOCKS.m();
                t.socks[idx].remote_ip = dst_ip;
                t.socks[idx].remote_port = dst_port;
            }
            send(id, data)
        }
    }
}

pub fn recvfrom(id: u32, buf: &mut [u8]) -> Result<Option<(usize, [u8; 4], u16)>, i64> {
    let idx = sock_index(id).ok_or(-errno::BADF)?;
    unsafe {
        let t = SOCKS.m();
        let s = &mut t.socks[idx];
        if let Some((data, ip, port)) = s.rx.pop_front() {
            let n = data.len().min(buf.len());
            buf[..n].copy_from_slice(&data[..n]);
            Ok(Some((n, ip, port)))
        } else if s.kind == SockKind::Tcp && (s.tcp.remote_closed || s.tcp.refused) {
            Ok(Some((0, s.remote_ip, s.remote_port)))
        } else {
            Ok(None)
        }
    }
}

pub fn connect(id: u32, dst_ip: [u8; 4], dst_port: u16) -> Result<(), i64> {
    let idx = sock_index(id).ok_or(-errno::BADF)?;
    unsafe {
        let t = SOCKS.m();
        let s = &mut t.socks[idx];
        if s.kind != SockKind::Tcp {
            return Err(-errno::INVAL);
        }
        let ticks = TICKS.load(core::sync::atomic::Ordering::Relaxed);
        s.remote_ip = dst_ip;
        s.remote_port = dst_port;
        s.tcp.iss = ((ticks as u32) << 8) ^ (s.id.wrapping_mul(2654435761));
        s.tcp.snd_nxt = s.tcp.iss.wrapping_add(1);
        s.tcp.snd_una = s.tcp.iss;
        s.tcp.state = TcpState::SynSent;
        s.tcp.retrans_tick = ticks;
        s.tcp.retries = 0;
        tcp_send_seg(idx, s.tcp.iss, 0, 0x02, &[]);
    }
    Ok(())
}

pub fn tcp_state(id: u32) -> TcpState {
    match sock_index(id) {
        Some(idx) => unsafe { SOCKS.r().socks[idx].tcp.state },
        None => TcpState::Closed,
    }
}

pub fn tcp_refused(id: u32) -> bool {
    match sock_index(id) {
        Some(idx) => unsafe { SOCKS.r().socks[idx].tcp.refused },
        None => true,
    }
}

pub fn send(id: u32, data: &[u8]) -> Result<usize, i64> {
    let idx = sock_index(id).ok_or(-errno::BADF)?;
    unsafe {
        let state = SOCKS.r().socks[idx].tcp.state;
        if state != TcpState::Established && state != TcpState::CloseWait {
            return Err(-errno::NOTCONN);
        }
        let mut sent = 0usize;
        while sent < data.len() {
            let n = (data.len() - sent).min(1400);
            let t = SOCKS.m();
            let s = &mut t.socks[idx];
            let seq = s.tcp.snd_nxt;
            let chunk = &data[sent..sent + n];
            s.tcp.unacked.extend_from_slice(chunk);
            s.tcp.snd_nxt = s.tcp.snd_nxt.wrapping_add(n as u32);
            let ticks = TICKS.load(core::sync::atomic::Ordering::Relaxed);
            s.tcp.retrans_tick = ticks;
            let ack = s.tcp.rcv_nxt;
            tcp_send_seg(idx, seq, ack, 0x18, chunk); // PSH|ACK
            sent += n;
        }
        Ok(sent)
    }
}

pub fn tcp_close(id: u32) {
    if let Some(idx) = sock_index(id) {
        unsafe {
            let t = SOCKS.m();
            let s = &mut t.socks[idx];
            if s.tcp.state == TcpState::Established || s.tcp.state == TcpState::CloseWait {
                let seq = s.tcp.snd_nxt;
                s.tcp.snd_nxt = s.tcp.snd_nxt.wrapping_add(1);
                let ack = s.tcp.rcv_nxt;
                s.tcp.state = TcpState::FinWait;
                tcp_send_seg(idx, seq, ack, 0x11, &[]); // FIN|ACK
            }
            s.tcp.state = TcpState::Closed;
        }
    }
}

pub fn socket_close(id: u32) {
    if let Some(idx) = sock_index(id) {
        let kind = unsafe { SOCKS.r().socks[idx].kind };
        if kind == SockKind::Tcp {
            tcp_close(id);
        }
        unsafe {
            let t = SOCKS.m();
            if let Some(pos) = t.socks.iter().position(|s| s.id == id) {
                t.socks.remove(pos);
            }
        }
    }
}

pub fn tcp_local_port(id: u32) -> u16 {
    match sock_index(id) {
        Some(idx) => unsafe { SOCKS.r().socks[idx].local_port },
        None => 0,
    }
}

/// Periodic network polling, called from the timer interrupt.
pub fn poll() {
    if !virtio::net_ready() {
        return;
    }
    virtio::net_poll_rx();
    let ticks = TICKS.load(core::sync::atomic::Ordering::Relaxed);
    unsafe {
        let t = SOCKS.m();
        let n = t.socks.len();
        for i in 0..n {
            let kind = t.socks[i].kind;
            if kind != SockKind::Tcp {
                continue;
            }
            let state = t.socks[i].tcp.state;
            let last = t.socks[i].tcp.retrans_tick;
            if ticks.saturating_sub(last) < 30 {
                continue;
            }
            if state == TcpState::SynSent {
                let retries = t.socks[i].tcp.retries;
                if retries >= 8 {
                    t.socks[i].tcp.state = TcpState::Closed;
                    t.socks[i].tcp.refused = true;
                    let sid = t.socks[i].id;
                    crate::sched::wake_reason(crate::sched::BlockReason::Net(sid));
                } else {
                    let iss = t.socks[i].tcp.iss;
                    t.socks[i].tcp.retries = retries + 1;
                    t.socks[i].tcp.retrans_tick = ticks;
                    tcp_send_seg(i, iss, 0, 0x02, &[]);
                }
            } else if state == TcpState::Established && !t.socks[i].tcp.unacked.is_empty() {
                let seq = t.socks[i].tcp.snd_una;
                let ack = t.socks[i].tcp.rcv_nxt;
                let data = t.socks[i].tcp.unacked.clone();
                let chunk = &data[..data.len().min(1400)];
                t.socks[i].tcp.retrans_tick = ticks;
                tcp_send_seg(i, seq, ack, 0x18, chunk);
            }
        }
    }
    // Expire ARP entries
    unsafe {
        let n = NET.m();
        for e in n.arp.iter_mut() {
            if e.valid && ticks.saturating_sub(e.tick) > 6000 {
                e.valid = false;
            }
        }
    }
}
