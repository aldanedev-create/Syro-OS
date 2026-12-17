//! PCI enumeration and legacy virtio-blk / virtio-net drivers.

use core::sync::atomic::{fence, Ordering};

use crate::mem;
use crate::net;
use crate::serial;
use crate::sync::Global;

const VIRTIO_PCI_VENDOR: u16 = 0x1AF4;
const VIRTIO_NET_DEVICE: u16 = 0x1000;
const VIRTIO_BLK_DEVICE: u16 = 0x1001;

// Legacy virtio PCI I/O register offsets
const REG_DEVICE_FEATURES: u16 = 0x00;
const REG_GUEST_FEATURES: u16 = 0x04;
const REG_QUEUE_PFN: u16 = 0x08;
const REG_QUEUE_SIZE: u16 = 0x0C;
const REG_QUEUE_SELECT: u16 = 0x0E;
const REG_QUEUE_NOTIFY: u16 = 0x10;
const REG_STATUS: u16 = 0x12;
const REG_ISR: u16 = 0x13;
const REG_CONFIG: u16 = 0x14;

const VRING_DESC_F_NEXT: u16 = 1;
const VRING_DESC_F_WRITE: u16 = 2;

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct Desc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PciDev {
    bus: u8,
    dev: u8,
    func: u8,
    io: u16,
    device_id: u16,
    found: bool,
}

static BLK_DEV: Global<PciDev> = Global::new(PciDev {
    bus: 0,
    dev: 0,
    func: 0,
    io: 0,
    device_id: 0,
    found: false,
});
static NET_DEV: Global<PciDev> = Global::new(PciDev {
    bus: 0,
    dev: 0,
    func: 0,
    io: 0,
    device_id: 0,
    found: false,
});

// ---- PCI -------------------------------------------------------------------

unsafe fn pci_read32(bus: u8, dev: u8, func: u8, off: u8) -> u32 {
    let addr = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((dev as u32) << 11)
        | ((func as u32) << 8)
        | (off as u32 & 0xFC);
    unsafe {
        serial::outl(0xCF8, addr);
        serial::inl(0xCFC)
    }
}

unsafe fn pci_write32(bus: u8, dev: u8, func: u8, off: u8, val: u32) {
    let addr = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((dev as u32) << 11)
        | ((func as u32) << 8)
        | (off as u32 & 0xFC);
    unsafe {
        serial::outl(0xCF8, addr);
        serial::outl(0xCFC, val);
    }
}

fn pci_find(device_id: u16) -> Option<PciDev> {
    for bus in 0..4u8 {
        for dev in 0..32u8 {
            for func in 0..8u8 {
                let id = unsafe { pci_read32(bus, dev, func, 0) };
                let vendor = (id & 0xFFFF) as u16;
                let devid = (id >> 16) as u16;
                if vendor == 0xFFFF {
                    if func == 0 {
                        break;
                    }
                    continue;
                }
                if vendor == VIRTIO_PCI_VENDOR && devid == device_id {
                    // Enable I/O space + bus mastering
                    let cmd = unsafe { pci_read32(bus, dev, func, 4) };
                    unsafe {
                        pci_write32(bus, dev, func, 4, cmd | 0x5);
                    }
                    let bar0 = unsafe { pci_read32(bus, dev, func, 0x10) };
                    let io = (bar0 & 0xFFFC) as u16;
                    if (bar0 & 1) == 0 {
                        continue;
                    }
                    return Some(PciDev {
                        bus,
                        dev,
                        func,
                        io,
                        device_id: devid,
                        found: true,
                    });
                }
            }
        }
    }
    None
}

// ---- Virtqueue -------------------------------------------------------------

pub struct VirtQueue {
    base: usize,
    size: u16,
    desc: *mut Desc,
    avail: *mut u16,
    used: *mut u16,
    last_used: u16,
    free_head: u16,
    io: u16,
    index: u16,
}

unsafe impl Send for VirtQueue {}

impl VirtQueue {
    fn new(io: u16, index: u16) -> Self {
        unsafe {
            serial::outw(io + REG_QUEUE_SELECT, index);
            let size = serial::inw(io + REG_QUEUE_SIZE);
            let pages = 4usize;
            let base = mem::alloc_frames(pages);
            let desc = base as *mut Desc;
            let avail = (base + 16 * size as usize) as *mut u16;
            let used_off = (base + 16 * size as usize + 6 + 2 * size as usize + 4095) & !4095;
            let used = used_off as *mut u16;
            // Init descriptor free list
            for i in 0..size as usize {
                let d = desc.add(i);
                (*d).addr = 0;
                (*d).len = 0;
                (*d).flags = 0;
                (*d).next = if i + 1 < size as usize { (i + 1) as u16 } else { 0xFFFF };
            }
            // Publish PFN
            serial::outl(io + REG_QUEUE_PFN, (base as u32) >> 12);
            Self {
                base,
                size,
                desc,
                avail,
                used,
                last_used: 0,
                free_head: 0,
                io,
                index,
            }
        }
    }

    fn alloc_desc(&mut self) -> Option<u16> {
        if self.free_head == 0xFFFF {
            return None;
        }
        let i = self.free_head;
        unsafe {
            self.free_head = (*self.desc.add(i as usize)).next;
            let d = self.desc.add(i as usize);
            (*d).addr = 0;
            (*d).len = 0;
            (*d).flags = 0;
            (*d).next = 0xFFFF;
        }
        Some(i)
    }

    fn free_desc(&mut self, i: u16) {
        unsafe {
            let d = self.desc.add(i as usize);
            (*d).next = self.free_head;
            self.free_head = i;
        }
    }

    fn set_desc(&mut self, i: u16, addr: u64, len: u32, flags: u16, next: u16) {
        unsafe {
            let d = self.desc.add(i as usize);
            (*d).addr = addr;
            (*d).len = len;
            (*d).flags = flags;
            (*d).next = next;
        }
    }

    fn submit(&mut self, head: u16) {
        unsafe {
            let idx_ptr = self.avail.add(1);
            let idx = core::ptr::read_volatile(idx_ptr);
            let slot = self.avail.add(2 + (idx as usize % self.size as usize));
            core::ptr::write_volatile(slot, head);
            fence(Ordering::SeqCst);
            core::ptr::write_volatile(idx_ptr, idx.wrapping_add(1));
            fence(Ordering::SeqCst);
            serial::outw(self.io + REG_QUEUE_NOTIFY, self.index);
        }
    }

    fn pop_used(&mut self) -> Option<(u32, u32)> {
        unsafe {
            // used ring: flags u16 @0, idx u16 @2, then entries {id u32, len u32}.
            let used_idx = core::ptr::read_volatile(self.used.add(1));
            if used_idx == self.last_used {
                return None;
            }
            let base = self.used as *mut u8;
            let slot = base.add(4 + (self.last_used as usize % self.size as usize) * 8) as *mut u32;
            let id = core::ptr::read_volatile(slot);
            let len = core::ptr::read_volatile(slot.add(1));
            self.last_used = self.last_used.wrapping_add(1);
            fence(Ordering::SeqCst);
            Some((id, len))
        }
    }

    fn used_len(&self) -> u32 {
        unsafe { core::ptr::read_volatile(self.used.add(1)) as u32 }
    }
}

// ---- virtio-blk ------------------------------------------------------------

#[repr(C, align(16))]
struct BlkReqHeader {
    req_type: u32,
    reserved: u32,
    sector: u64,
}

struct BlkState {
    io: u16,
    capacity: u64,
    queue: Option<VirtQueue>,
    req: BlkReqHeader,
    status: u8,
    ready: bool,
}

static BLK: Global<BlkState> = Global::new(BlkState {
    io: 0,
    capacity: 0,
    queue: None,
    req: BlkReqHeader {
        req_type: 0,
        reserved: 0,
        sector: 0,
    },
    status: 0xFF,
    ready: false,
});

pub fn init_blk() -> bool {
    let dev = match pci_find(VIRTIO_BLK_DEVICE) {
        Some(d) => d,
        None => {
            crate::kprintln!("[virtio] no virtio-blk device");
            return false;
        }
    };
    unsafe {
        *BLK_DEV.m() = dev;
        let io = dev.io;
        // Reset device
        serial::outb(io + REG_STATUS, 0);
        // ACK | DRIVER
        serial::outb(io + REG_STATUS, 1);
        serial::outb(io + REG_STATUS, 3);
        let _features = serial::inl(io + REG_DEVICE_FEATURES);
        serial::outl(io + REG_GUEST_FEATURES, 0);
        let q = VirtQueue::new(io, 0);
        // Legacy virtio PCI config space is accessed through I/O ports, not memory.
        let cap_lo = serial::inl(io + REG_CONFIG) as u64;
        let cap_hi = serial::inl(io + REG_CONFIG + 4) as u64;
        let capacity = cap_lo | (cap_hi << 32);
        let st = BLK.m();
        st.io = io;
        st.capacity = capacity;
        st.queue = Some(q);
        st.ready = true;
        // DRIVER_OK
        serial::outb(io + REG_STATUS, 7);
        crate::kprintln!(
            "[virtio] virtio-blk io={:#x} capacity={} sectors ({} MiB)",
            io,
            capacity,
            capacity / 2048
        );
        true
    }
}

pub fn blk_ready() -> bool {
    unsafe { BLK.r().ready }
}

pub fn blk_capacity() -> u64 {
    unsafe { BLK.r().capacity }
}

fn blk_request(req_type: u32, lba: u64, count_sectors: u32, buf: *mut u8, write: bool) -> bool {
    unsafe {
        let st = BLK.m();
        if !st.ready {
            return false;
        }
        st.req.req_type = req_type;
        st.req.reserved = 0;
        st.req.sector = lba;
        st.status = 0xFF;
        let q = match st.queue.as_mut() {
            Some(q) => q,
            None => return false,
        };
        let d0 = match q.alloc_desc() {
            Some(d) => d,
            None => return false,
        };
        let d1 = match q.alloc_desc() {
            Some(d) => d,
            None => {
                q.free_desc(d0);
                return false;
            }
        };
        let d2 = match q.alloc_desc() {
            Some(d) => d,
            None => {
                q.free_desc(d0);
                q.free_desc(d1);
                return false;
            }
        };
        let hdr_ptr = &mut st.req as *mut BlkReqHeader as u64;
        let status_ptr = &mut st.status as *mut u8 as u64;
        let data_len = count_sectors * 512;
        q.set_desc(d0, hdr_ptr, 16, VRING_DESC_F_NEXT, d1);
        let data_flags = VRING_DESC_F_NEXT | if write { 0 } else { VRING_DESC_F_WRITE };
        q.set_desc(d1, buf as u64, data_len, data_flags, d2);
        q.set_desc(d2, status_ptr, 1, VRING_DESC_F_WRITE, 0);
        q.submit(d0);
        // Poll for completion
        let mut spins = 0u64;
        loop {
            if let Some((id, _len)) = q.pop_used() {
                if id == d0 as u32 {
                    break;
                }
            }
            spins += 1;
            if spins > 200_000_000 {
                q.free_desc(d0);
                q.free_desc(d1);
                q.free_desc(d2);
                return false;
            }
            core::hint::spin_loop();
        }
        q.free_desc(d0);
        q.free_desc(d1);
        q.free_desc(d2);
        st.status == 0
    }
}

pub fn blk_read(lba: u64, count_sectors: u32, buf: *mut u8) -> bool {
    blk_request(0, lba, count_sectors, buf, false)
}

pub fn blk_write(lba: u64, count_sectors: u32, buf: *const u8) -> bool {
    blk_request(1, lba, count_sectors, buf as *mut u8, true)
}

// ---- virtio-net ------------------------------------------------------------

const NET_RX_BUFS: usize = 64;
const NET_BUF_SIZE: usize = 2048;
const NET_HDR_LEN: usize = 10;

struct NetState {
    io: u16,
    mac: [u8; 6],
    rx_q: Option<VirtQueue>,
    tx_q: Option<VirtQueue>,
    rx_bufs: usize,
    tx_buf: usize,
    tx_hdr: usize,
    ready: bool,
}

static NET: Global<NetState> = Global::new(NetState {
    io: 0,
    mac: [0; 6],
    rx_q: None,
    tx_q: None,
    rx_bufs: 0,
    tx_buf: 0,
    tx_hdr: 0,
    ready: false,
});

pub fn init_net() -> bool {
    let dev = match pci_find(VIRTIO_NET_DEVICE) {
        Some(d) => d,
        None => {
            crate::kprintln!("[virtio] no virtio-net device");
            return false;
        }
    };
    unsafe {
        *NET_DEV.m() = dev;
        let io = dev.io;
        serial::outb(io + REG_STATUS, 0);
        serial::outb(io + REG_STATUS, 1);
        serial::outb(io + REG_STATUS, 3);
        let _features = serial::inl(io + REG_DEVICE_FEATURES);
        serial::outl(io + REG_GUEST_FEATURES, 0);
        let rx_q = VirtQueue::new(io, 0);
        let tx_q = VirtQueue::new(io, 1);
        let mut mac = [0u8; 6];
        for i in 0..6 {
            mac[i] = serial::inb(io + REG_CONFIG + i as u16);
        }
        let st = NET.m();
        st.io = io;
        st.mac = mac;
        st.rx_q = Some(rx_q);
        st.tx_q = Some(tx_q);
        // Allocate RX buffers (64 * 2048 = 128 KiB contiguous)
        let rx_bufs = mem::alloc_frames(NET_RX_BUFS * NET_BUF_SIZE / mem::PAGE_SIZE);
        st.rx_bufs = rx_bufs;
        let tx_buf = mem::alloc_frames(1);
        let tx_hdr = mem::alloc_frames(1);
        st.tx_buf = tx_buf;
        st.tx_hdr = tx_hdr;
        // Post all RX buffers
        if let Some(q) = st.rx_q.as_mut() {
            for i in 0..NET_RX_BUFS {
                if let Some(d) = q.alloc_desc() {
                    q.set_desc(
                        d,
                        (rx_bufs + i * NET_BUF_SIZE) as u64,
                        NET_BUF_SIZE as u32,
                        VRING_DESC_F_WRITE,
                        0,
                    );
                    q.submit(d);
                }
            }
        }
        st.ready = true;
        serial::outb(io + REG_STATUS, 7);
        crate::kprintln!(
            "[virtio] virtio-net io={:#x} mac={:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            io, mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
        );
        true
    }
}

pub fn net_ready() -> bool {
    unsafe { NET.r().ready }
}

pub fn net_mac() -> [u8; 6] {
    unsafe { NET.r().mac }
}

pub fn net_poll_rx() {
    unsafe {
        let st = NET.m();
        if !st.ready {
            return;
        }
        let rx_bufs = st.rx_bufs;
        loop {
            let used = match st.rx_q.as_mut() {
                Some(q) => q.pop_used(),
                None => return,
            };
            let (id, len) = match used {
                Some(v) => v,
                None => return,
            };
            let buf_addr = rx_bufs + id as usize * NET_BUF_SIZE;
            let total = (len as usize).min(NET_BUF_SIZE);
            if total > NET_HDR_LEN {
                let pkt = core::slice::from_raw_parts(
                    (buf_addr + NET_HDR_LEN) as *const u8,
                    total - NET_HDR_LEN,
                );
                net::on_packet(pkt);
            }
            // Re-post the descriptor
            if let Some(q) = st.rx_q.as_mut() {
                q.set_desc(
                    id as u16,
                    buf_addr as u64,
                    NET_BUF_SIZE as u32,
                    VRING_DESC_F_WRITE,
                    0,
                );
                q.submit(id as u16);
            }
        }
    }
}

pub fn net_send(pkt: &[u8]) -> bool {
    unsafe {
        let st = NET.m();
        if !st.ready || pkt.len() > NET_BUF_SIZE - 64 {
            return false;
        }
        let hdr = st.tx_hdr;
        core::ptr::write_bytes(hdr as *mut u8, 0, 16);
        let data = st.tx_buf;
        core::ptr::copy_nonoverlapping(pkt.as_ptr(), data as *mut u8, pkt.len());
        let q = match st.tx_q.as_mut() {
            Some(q) => q,
            None => return false,
        };
        let d0 = match q.alloc_desc() {
            Some(d) => d,
            None => return false,
        };
        let d1 = match q.alloc_desc() {
            Some(d) => d,
            None => {
                q.free_desc(d0);
                return false;
            }
        };
        q.set_desc(d0, hdr as u64, NET_HDR_LEN as u32, VRING_DESC_F_NEXT, d1);
        q.set_desc(d1, data as u64, pkt.len() as u32, 0, 0);
        q.submit(d0);
        // Wait for TX completion
        let mut spins = 0u64;
        loop {
            if let Some((id, _)) = q.pop_used() {
                if id == d0 as u32 {
                    break;
                }
            }
            spins += 1;
            if spins > 50_000_000 {
                q.free_desc(d0);
                q.free_desc(d1);
                return false;
            }
            core::hint::spin_loop();
        }
        q.free_desc(d0);
        q.free_desc(d1);
        true
    }
}
