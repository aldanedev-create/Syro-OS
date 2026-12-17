//! Kernel IPC ports and shared memory.

use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

use syro_abi::{errno, MSG_MAX};

use crate::mem;
use crate::sync::Global;

pub struct Message {
    pub from: i32,
    pub len: usize,
    pub data: [u8; MSG_MAX],
}

struct Port {
    id: u32,
    name: String,
    owner: i32,
    queue: VecDeque<Message>,
}

struct PortTable {
    ports: Vec<Port>,
    next_id: u32,
}

static PORTS: Global<PortTable> = Global::new(PortTable {
    ports: Vec::new(),
    next_id: 1,
});

pub fn port_create(name: &str, owner: i32) -> u32 {
    unsafe {
        let t = PORTS.m();
        // Reuse existing named port owned by the same process.
        for p in t.ports.iter() {
            if p.name == name && p.owner == owner {
                return p.id;
            }
        }
        let id = t.next_id;
        t.next_id += 1;
        t.ports.push(Port {
            id,
            name: String::from(name),
            owner,
            queue: VecDeque::new(),
        });
        id
    }
}

pub fn port_lookup(name: &str) -> Option<u32> {
    unsafe {
        let t = PORTS.r();
        for p in t.ports.iter() {
            if p.name == name {
                return Some(p.id);
            }
        }
        None
    }
}

pub fn port_owner(port: u32) -> Option<i32> {
    unsafe {
        let t = PORTS.r();
        t.ports.iter().find(|p| p.id == port).map(|p| p.owner)
    }
}

pub fn send(port: u32, from: i32, data: &[u8]) -> Result<(), i64> {
    if data.len() > MSG_MAX {
        return Err(-errno::INVAL);
    }
    unsafe {
        let t = PORTS.m();
        let p = t.ports.iter_mut().find(|p| p.id == port).ok_or(-errno::NOENT)?;
        if p.queue.len() >= 64 {
            return Err(-errno::AGAIN);
        }
        let mut msg = Message {
            from,
            len: data.len(),
            data: [0; MSG_MAX],
        };
        msg.data[..data.len()].copy_from_slice(data);
        p.queue.push_back(msg);
    }
    crate::sched::wake_reason(crate::sched::BlockReason::Port(port));
    Ok(())
}

pub fn recv(port: u32, out: &mut [u8]) -> Result<Option<(i32, usize)>, i64> {
    unsafe {
        let t = PORTS.m();
        let p = t.ports.iter_mut().find(|p| p.id == port).ok_or(-errno::NOENT)?;
        match p.queue.pop_front() {
            Some(msg) => {
                let n = msg.len.min(out.len());
                out[..n].copy_from_slice(&msg.data[..n]);
                Ok(Some((msg.from, msg.len)))
            }
            None => Ok(None),
        }
    }
}

pub fn close_owned(pid: i32) {
    unsafe {
        let t = PORTS.m();
        t.ports.retain(|p| p.owner != pid);
    }
}

// ---- Shared memory ---------------------------------------------------------

pub struct Shm {
    pub id: u32,
    pub size: usize,
    pub pages: Vec<usize>,
}

struct ShmTable {
    shms: Vec<Shm>,
    next_id: u32,
}

static SHMS: Global<ShmTable> = Global::new(ShmTable {
    shms: Vec::new(),
    next_id: 1,
});

pub fn shm_create(size: usize) -> Result<u32, i64> {
    let size = (size + mem::PAGE_SIZE - 1) & mem::PAGE_MASK;
    if size == 0 || size > 32 * 1024 * 1024 {
        return Err(-errno::INVAL);
    }
    let npages = size / mem::PAGE_SIZE;
    let mut pages = Vec::with_capacity(npages);
    for _ in 0..npages {
        pages.push(mem::alloc_frame());
    }
    unsafe {
        let t = SHMS.m();
        let id = t.next_id;
        t.next_id += 1;
        t.shms.push(Shm { id, size, pages });
        Ok(id)
    }
}

pub fn shm_get(id: u32) -> Option<(usize, Vec<usize>)> {
    unsafe {
        let t = SHMS.r();
        t.shms
            .iter()
            .find(|s| s.id == id)
            .map(|s| (s.size, s.pages.clone()))
    }
}

pub fn shm_destroy(id: u32) {
    unsafe {
        let t = SHMS.m();
        if let Some(pos) = t.shms.iter().position(|s| s.id == id) {
            let s = t.shms.remove(pos);
            for p in s.pages {
                mem::free_frame(p);
            }
        }
    }
}
