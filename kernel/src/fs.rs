//! VFS: in-memory ramfs root (initrd) + persistent SyroFS on virtio-blk (/disk).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use syro_abi::{errno, Dirent, Stat, FT_DIR, FT_FILE, O_APPEND, O_CREAT, O_DIRECTORY, O_TRUNC};

use crate::sync::Global;
use crate::virtio;

pub const BLOCK_SIZE: usize = 4096;
pub const DISK_MOUNT: &str = "/disk";

// ---- Ramfs -----------------------------------------------------------------

struct RamNode {
    kind: u32, // 1 file, 2 dir
    data: Vec<u8>,
    children: BTreeMap<String, usize>,
}

struct RamFs {
    nodes: Vec<RamNode>,
}

static RAMFS: Global<RamFs> = Global::new(RamFs { nodes: Vec::new() });

fn ram_init() {
    unsafe {
        let fs = RAMFS.m();
        if fs.nodes.is_empty() {
            fs.nodes.push(RamNode {
                kind: FT_DIR,
                data: Vec::new(),
                children: BTreeMap::new(),
            });
        }
    }
}

fn ram_split(path: &str) -> Vec<&str> {
    path.split('/').filter(|s| !s.is_empty()).collect()
}

fn ram_lookup(path: &str) -> Option<usize> {
    unsafe {
        let fs = RAMFS.r();
        if fs.nodes.is_empty() {
            return None;
        }
        let mut cur = 0usize;
        for seg in ram_split(path) {
            let node = &fs.nodes[cur];
            if node.kind != FT_DIR {
                return None;
            }
            cur = *node.children.get(seg)?;
        }
        Some(cur)
    }
}

fn ram_lookup_parent(path: &str) -> Option<(usize, String)> {
    let segs = ram_split(path);
    if segs.is_empty() {
        return None;
    }
    let name = String::from(*segs.last().unwrap());
    let parent_path = if segs.len() == 1 {
        String::from("/")
    } else {
        let mut p = String::new();
        for s in &segs[..segs.len() - 1] {
            p.push('/');
            p.push_str(s);
        }
        p
    };
    let parent = ram_lookup(&parent_path)?;
    Some((parent, name))
}

pub fn ram_mkdir(path: &str) -> Result<(), i64> {
    ram_init();
    unsafe {
        let fs = RAMFS.m();
        if ram_lookup(path).is_some() {
            return Err(-errno::EXIST);
        }
        let (parent, name) = ram_lookup_parent(path).ok_or(-errno::NOENT)?;
        if fs.nodes[parent].kind != FT_DIR {
            return Err(-errno::NOTDIR);
        }
        let idx = fs.nodes.len();
        fs.nodes.push(RamNode {
            kind: FT_DIR,
            data: Vec::new(),
            children: BTreeMap::new(),
        });
        fs.nodes[parent].children.insert(name, idx);
        Ok(())
    }
}

pub fn ram_add_file(path: &str, data: &[u8]) -> Result<(), i64> {
    ram_init();
    // Ensure parent dirs exist
    let segs = ram_split(path);
    let mut acc = String::new();
    for s in &segs[..segs.len().saturating_sub(1)] {
        acc.push('/');
        acc.push_str(s);
        if ram_lookup(&acc).is_none() {
            ram_mkdir(&acc)?;
        }
    }
    unsafe {
        let fs = RAMFS.m();
        let (parent, name) = ram_lookup_parent(path).ok_or(-errno::NOENT)?;
        if let Some(&existing) = fs.nodes[parent].children.get(&name) {
            if fs.nodes[existing].kind == FT_DIR {
                return Err(-errno::ISDIR);
            }
            fs.nodes[existing].data = data.to_vec();
            return Ok(());
        }
        let idx = fs.nodes.len();
        fs.nodes.push(RamNode {
            kind: FT_FILE,
            data: data.to_vec(),
            children: BTreeMap::new(),
        });
        fs.nodes[parent].children.insert(name, idx);
        Ok(())
    }
}

pub fn ram_unlink(path: &str) -> Result<(), i64> {
    unsafe {
        let fs = RAMFS.m();
        let (parent, name) = ram_lookup_parent(path).ok_or(-errno::NOENT)?;
        let target = *fs.nodes[parent].children.get(&name).ok_or(-errno::NOENT)?;
        if fs.nodes[target].kind == FT_DIR && !fs.nodes[target].children.is_empty() {
            return Err(-errno::NOTEMPTY);
        }
        fs.nodes[parent].children.remove(&name);
        fs.nodes[target].kind = 0;
        fs.nodes[target].data.clear();
        Ok(())
    }
}

pub fn ram_rename(old: &str, new: &str) -> Result<(), i64> {
    unsafe {
        let fs = RAMFS.m();
        let (p1, n1) = ram_lookup_parent(old).ok_or(-errno::NOENT)?;
        let target = *fs.nodes[p1].children.get(&n1).ok_or(-errno::NOENT)?;
        let (p2, n2) = ram_lookup_parent(new).ok_or(-errno::NOENT)?;
        if fs.nodes[p2].kind != FT_DIR {
            return Err(-errno::NOTDIR);
        }
        if let Some(&old_target) = fs.nodes[p2].children.get(&n2) {
            if old_target != target {
                fs.nodes[old_target].kind = 0;
                fs.nodes[old_target].data.clear();
            }
        }
        fs.nodes[p1].children.remove(&n1);
        fs.nodes[p2].children.insert(n2, target);
        Ok(())
    }
}

fn ram_read(ino: usize, offset: usize, buf: &mut [u8]) -> Result<usize, i64> {
    unsafe {
        let fs = RAMFS.r();
        let node = fs.nodes.get(ino).ok_or(-errno::NOENT)?;
        if offset >= node.data.len() {
            return Ok(0);
        }
        let n = (node.data.len() - offset).min(buf.len());
        buf[..n].copy_from_slice(&node.data[offset..offset + n]);
        Ok(n)
    }
}

fn ram_write(ino: usize, offset: usize, data: &[u8], append: bool) -> Result<usize, i64> {
    unsafe {
        let fs = RAMFS.m();
        let node = fs.nodes.get_mut(ino).ok_or(-errno::NOENT)?;
        let off = if append { node.data.len() } else { offset };
        if off + data.len() > node.data.len() {
            node.data.resize(off + data.len(), 0);
        }
        node.data[off..off + data.len()].copy_from_slice(data);
        Ok(data.len())
    }
}

fn ram_truncate(ino: usize) -> Result<(), i64> {
    unsafe {
        let fs = RAMFS.m();
        let node = fs.nodes.get_mut(ino).ok_or(-errno::NOENT)?;
        node.data.clear();
        Ok(())
    }
}

fn ram_list(ino: usize, index: usize) -> Option<Dirent> {
    unsafe {
        let fs = RAMFS.r();
        let node = fs.nodes.get(ino)?;
        let mut it = node.children.iter();
        let (name, &child) = it.nth(index)?;
        let mut d = Dirent::default();
        d.ino = child as u64;
        d.mode = fs.nodes[child].kind;
        let nb = name.as_bytes();
        let n = nb.len().min(63);
        d.name[..n].copy_from_slice(&nb[..n]);
        Some(d)
    }
}

// ---- SyroFS on disk --------------------------------------------------------

const SYROFS_MAGIC: &[u8; 8] = b"SYROFS01";
const SYROFS_VERSION: u32 = 1;
const SYROFS_INODES: usize = 1024;
const SYROFS_INODE_SIZE: usize = 128;
const SYROFS_EXTENTS: usize = 8;
const SYROFS_BITMAP_LBA: u32 = 1;
const SYROFS_INODE_TABLE_LBA: u32 = 2;
const SYROFS_INODE_TABLE_BLOCKS: u32 = 32; // 32 * 4096 / 128 = 1024 inodes
const SYROFS_DATA_START: u32 = SYROFS_INODE_TABLE_LBA + SYROFS_INODE_TABLE_BLOCKS; // 34
const SYROFS_MAX_BLOCKS: u32 = 32768; // bitmap covers 1 block = 32768 bits

#[derive(Clone, Copy, Default)]
struct DiskInode {
    mode: u32, // 0 free, 1 file, 2 dir
    size: u64,
    extents: [(u32, u32); SYROFS_EXTENTS], // (lba, block_count)
}

struct SyroFs {
    mounted: bool,
    total_blocks: u32,
    bitmap: [u8; BLOCK_SIZE],
    inodes: Vec<DiskInode>,
}

static SYROFS: Global<SyroFs> = Global::new(SyroFs {
    mounted: false,
    total_blocks: 0,
    bitmap: [0; BLOCK_SIZE],
    inodes: Vec::new(),
});

fn disk_read_block(lba: u32, buf: &mut [u8; BLOCK_SIZE]) -> bool {
    virtio::blk_read((lba as u64) * 8, 8, buf.as_mut_ptr())
}

fn disk_write_block(lba: u32, buf: &[u8; BLOCK_SIZE]) -> bool {
    virtio::blk_write((lba as u64) * 8, 8, buf.as_ptr())
}

fn read_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}
fn write_u32(b: &mut [u8], off: usize, v: u32) {
    b[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn inode_serialize(ino: &DiskInode, out: &mut [u8; SYROFS_INODE_SIZE]) {
    out.fill(0);
    write_u32(out, 0, ino.mode);
    out[8..16].copy_from_slice(&ino.size.to_le_bytes());
    for (i, (lba, cnt)) in ino.extents.iter().enumerate() {
        write_u32(out, 16 + i * 8, *lba);
        write_u32(out, 20 + i * 8, *cnt);
    }
}

fn inode_deserialize(b: &[u8]) -> DiskInode {
    let mut ino = DiskInode::default();
    ino.mode = read_u32(b, 0);
    ino.size = u64::from_le_bytes([
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15],
    ]);
    for i in 0..SYROFS_EXTENTS {
        ino.extents[i] = (read_u32(b, 16 + i * 8), read_u32(b, 20 + i * 8));
    }
    ino
}

fn syrofs_write_super(st: &SyroFs) -> bool {
    let mut b = [0u8; BLOCK_SIZE];
    b[..8].copy_from_slice(SYROFS_MAGIC);
    write_u32(&mut b, 8, SYROFS_VERSION);
    write_u32(&mut b, 12, BLOCK_SIZE as u32);
    write_u32(&mut b, 16, st.total_blocks);
    write_u32(&mut b, 20, SYROFS_INODES as u32);
    write_u32(&mut b, 24, SYROFS_BITMAP_LBA);
    write_u32(&mut b, 28, SYROFS_INODE_TABLE_LBA);
    write_u32(&mut b, 32, SYROFS_DATA_START);
    write_u32(&mut b, 36, 1); // root inode
    disk_write_block(0, &b)
}

pub fn syrofs_mount() -> bool {
    if !virtio::blk_ready() {
        return false;
    }
    unsafe {
        let st = SYROFS.m();
        let cap = virtio::blk_capacity();
        let total = (cap / 8).min(SYROFS_MAX_BLOCKS as u64) as u32;
        if total <= SYROFS_DATA_START + 4 {
            return false;
        }
        let mut sb = [0u8; BLOCK_SIZE];
        let mut ok = disk_read_block(0, &mut sb) && &sb[..8] == SYROFS_MAGIC;
        if ok {
            let version = read_u32(&sb, 8);
            let bsize = read_u32(&sb, 12);
            let tblocks = read_u32(&sb, 16);
            if version != SYROFS_VERSION || bsize != BLOCK_SIZE as u32 || tblocks > total {
                ok = false;
            }
        }
        if !ok {
            // Format a fresh filesystem.
            crate::kprintln!("[fs] formatting SyroFS on /dev/vblk0 ({} blocks)", total);
            st.total_blocks = total;
            st.bitmap = [0; BLOCK_SIZE];
            // Mark metadata blocks as used
            for b in 0..SYROFS_DATA_START {
                st.bitmap[(b / 8) as usize] |= 1 << (b % 8);
            }
            disk_write_block(SYROFS_BITMAP_LBA, &st.bitmap);
            st.inodes = vec![DiskInode::default(); SYROFS_INODES];
            st.inodes[1].mode = FT_DIR;
            st.inodes[1].size = 0;
            // Write inode table
            let mut block = [0u8; BLOCK_SIZE];
            for i in 0..SYROFS_INODES {
                let off = (i * SYROFS_INODE_SIZE) % BLOCK_SIZE;
                let blk = SYROFS_INODE_TABLE_LBA + (i * SYROFS_INODE_SIZE / BLOCK_SIZE) as u32;
                if off == 0 {
                    block = [0u8; BLOCK_SIZE];
                }
                let mut raw = [0u8; SYROFS_INODE_SIZE];
                inode_serialize(&st.inodes[i], &mut raw);
                block[off..off + SYROFS_INODE_SIZE].copy_from_slice(&raw);
                if off + SYROFS_INODE_SIZE == BLOCK_SIZE {
                    disk_write_block(blk, &block);
                }
            }
            st.total_blocks = total;
            st.mounted = true;
            syrofs_write_super(st);
            return true;
        }
        // Mount existing
        st.total_blocks = read_u32(&sb, 16);
        let mut bitmap = [0u8; BLOCK_SIZE];
        if !disk_read_block(SYROFS_BITMAP_LBA, &mut bitmap) {
            return false;
        }
        st.bitmap = bitmap;
        st.inodes = vec![DiskInode::default(); SYROFS_INODES];
        let mut block = [0u8; BLOCK_SIZE];
        for blk_i in 0..SYROFS_INODE_TABLE_BLOCKS {
            if !disk_read_block(SYROFS_INODE_TABLE_LBA + blk_i, &mut block) {
                return false;
            }
            let base = blk_i as usize * (BLOCK_SIZE / SYROFS_INODE_SIZE);
            for k in 0..(BLOCK_SIZE / SYROFS_INODE_SIZE) {
                let idx = base + k;
                if idx < SYROFS_INODES {
                    st.inodes[idx] = inode_deserialize(&block[k * SYROFS_INODE_SIZE..]);
                }
            }
        }
        if st.inodes[1].mode != FT_DIR {
            st.inodes[1].mode = FT_DIR;
        }
        st.mounted = true;
        crate::kprintln!(
            "[fs] mounted SyroFS: {} blocks, root inode 1, size={}",
            st.total_blocks,
            st.inodes[1].size
        );
        true
    }
}

pub fn syrofs_mounted() -> bool {
    unsafe { SYROFS.r().mounted }
}

fn syrofs_write_inode(idx: usize, ino: &DiskInode) -> bool {
    let mut block = [0u8; BLOCK_SIZE];
    let byte_off = idx * SYROFS_INODE_SIZE;
    let blk = SYROFS_INODE_TABLE_LBA + (byte_off / BLOCK_SIZE) as u32;
    if !disk_read_block(blk, &mut block) {
        return false;
    }
    let mut raw = [0u8; SYROFS_INODE_SIZE];
    inode_serialize(ino, &mut raw);
    let off = byte_off % BLOCK_SIZE;
    block[off..off + SYROFS_INODE_SIZE].copy_from_slice(&raw);
    disk_write_block(blk, &block)
}

fn syrofs_alloc_block() -> Option<u32> {
    unsafe {
        let st = SYROFS.m();
        for b in SYROFS_DATA_START..st.total_blocks {
            let byte = (b / 8) as usize;
            let bit = b % 8;
            if (st.bitmap[byte] & (1 << bit)) == 0 {
                st.bitmap[byte] |= 1 << bit;
                disk_write_block(SYROFS_BITMAP_LBA, &st.bitmap);
                return Some(b);
            }
        }
        None
    }
}

fn syrofs_free_block(b: u32) {
    unsafe {
        let st = SYROFS.m();
        if b >= SYROFS_DATA_START && b < st.total_blocks {
            let byte = (b / 8) as usize;
            let bit = b % 8;
            st.bitmap[byte] &= !(1 << bit);
            disk_write_block(SYROFS_BITMAP_LBA, &st.bitmap);
        }
    }
}

fn syrofs_alloc_inode() -> Option<usize> {
    unsafe {
        let st = SYROFS.m();
        for i in 2..SYROFS_INODES {
            if st.inodes[i].mode == 0 {
                return Some(i);
            }
        }
        None
    }
}

fn syrofs_free_inode_data(ino: &DiskInode) {
    for (lba, cnt) in ino.extents.iter() {
        if *cnt > 0 {
            for k in 0..*cnt {
                syrofs_free_block(lba + k);
            }
        }
    }
}

fn syrofs_read_data(ino_idx: usize, offset: usize, buf: &mut [u8]) -> Result<usize, i64> {
    unsafe {
        let st = SYROFS.r();
        let ino = st.inodes.get(ino_idx).ok_or(-errno::NOENT)?;
        if offset >= ino.size as usize {
            return Ok(0);
        }
        let total = (ino.size as usize - offset).min(buf.len());
        let mut done = 0usize;
        let mut logical = offset;
        let mut block = [0u8; BLOCK_SIZE];
        while done < total {
            let li = logical / BLOCK_SIZE;
            let boff = logical % BLOCK_SIZE;
            // find extent covering logical block li
            let mut acc = 0usize;
            let mut phys_lba = None;
            for (lba, cnt) in ino.extents.iter() {
                let cnt = *cnt as usize;
                if li < acc + cnt {
                    phys_lba = Some(lba + (li - acc) as u32);
                    break;
                }
                acc += cnt;
            }
            let plba = match phys_lba {
                Some(v) => v,
                None => break,
            };
            if !disk_read_block(plba, &mut block) {
                return Err(-errno::IO);
            }
            let n = (BLOCK_SIZE - boff).min(total - done);
            buf[done..done + n].copy_from_slice(&block[boff..boff + n]);
            done += n;
            logical += n;
        }
        Ok(done)
    }
}

fn syrofs_write_data(ino_idx: usize, data: &[u8]) -> Result<(), i64> {
    unsafe {
        let st = SYROFS.m();
        let old = st.inodes[ino_idx];
        syrofs_free_inode_data(&old);
        let mut ino = DiskInode::default();
        ino.mode = old.mode;
        ino.size = data.len() as u64;
        let blocks_needed = (data.len() + BLOCK_SIZE - 1) / BLOCK_SIZE;
        let mut assigned = 0usize;
        let mut ext_idx = 0usize;
        let mut block = [0u8; BLOCK_SIZE];
        while assigned < blocks_needed {
            if ext_idx >= SYROFS_EXTENTS {
                return Err(-errno::NOSPC);
            }
            // allocate a contiguous run up to 8 blocks
            let want = (blocks_needed - assigned).min(8);
            let mut run_start = None;
            let mut run_len = 0usize;
            let mut cur_run_start = 0u32;
            let mut cur_run_len = 0usize;
            for b in SYROFS_DATA_START..st.total_blocks {
                let byte = (b / 8) as usize;
                let bit = b % 8;
                if (st.bitmap[byte] & (1 << bit)) == 0 {
                    if cur_run_len == 0 {
                        cur_run_start = b;
                    }
                    cur_run_len += 1;
                    if cur_run_len > run_len {
                        run_start = Some(cur_run_start);
                        run_len = cur_run_len;
                    }
                    if cur_run_len >= want {
                        break;
                    }
                } else {
                    cur_run_len = 0;
                }
            }
            let start = match run_start {
                Some(v) => v,
                None => return Err(-errno::NOSPC),
            };
            let take = run_len.min(want);
            // mark blocks used
            for k in 0..take {
                let b = start + k as u32;
                st.bitmap[(b / 8) as usize] |= 1 << (b % 8);
            }
            disk_write_block(SYROFS_BITMAP_LBA, &st.bitmap);
            ino.extents[ext_idx] = (start, take as u32);
            ext_idx += 1;
            // write data blocks
            for k in 0..take {
                block.fill(0);
                let src_off = (assigned + k) * BLOCK_SIZE;
                let n = (data.len() - src_off).min(BLOCK_SIZE);
                block[..n].copy_from_slice(&data[src_off..src_off + n]);
                if !disk_write_block(start + k as u32, &block) {
                    return Err(-errno::IO);
                }
            }
            assigned += take;
        }
        st.inodes[ino_idx] = ino;
        if !syrofs_write_inode(ino_idx, &ino) {
            return Err(-errno::IO);
        }
        Ok(())
    }
}

fn syrofs_read_all(ino_idx: usize) -> Result<Vec<u8>, i64> {
    unsafe {
        let st = SYROFS.r();
        let ino = st.inodes.get(ino_idx).ok_or(-errno::NOENT)?;
        let mut out = vec![0u8; ino.size as usize];
        if !out.is_empty() {
            let mut off = 0;
            while off < out.len() {
                let n = syrofs_read_data(ino_idx, off, &mut out[off..])?;
                if n == 0 {
                    break;
                }
                off += n;
            }
        }
        Ok(out)
    }
}

fn syrofs_dir_lookup(dir_ino: usize, name: &str) -> Option<usize> {
    let data = syrofs_read_all(dir_ino).ok()?;
    let mut i = 0usize;
    while i + 6 <= data.len() {
        let ino = read_u32(&data, i) as usize;
        let nlen = u16::from_le_bytes([data[i + 4], data[i + 5]]) as usize;
        i += 6;
        if i + nlen > data.len() {
            break;
        }
        if &data[i..i + nlen] == name.as_bytes() {
            return Some(ino);
        }
        i += nlen;
    }
    None
}

fn syrofs_dir_list(dir_ino: usize, index: usize) -> Option<Dirent> {
    let data = syrofs_read_all(dir_ino).ok()?;
    let mut i = 0usize;
    let mut count = 0usize;
    while i + 6 <= data.len() {
        let ino = read_u32(&data, i) as usize;
        let nlen = u16::from_le_bytes([data[i + 4], data[i + 5]]) as usize;
        i += 6;
        if i + nlen > data.len() {
            break;
        }
        if count == index {
            let mut d = Dirent::default();
            d.ino = ino as u64;
            d.mode = unsafe { SYROFS.r().inodes.get(ino).map(|x| x.mode).unwrap_or(0) };
            let n = nlen.min(63);
            d.name[..n].copy_from_slice(&data[i..i + n]);
            return Some(d);
        }
        count += 1;
        i += nlen;
    }
    None
}

fn syrofs_dir_add(dir_ino: usize, name: &str, ino: usize) -> Result<(), i64> {
    let mut data = syrofs_read_all(dir_ino).unwrap_or_default();
    // Replace existing entry with same name
    let mut out = Vec::with_capacity(data.len() + name.len() + 6);
    let mut i = 0usize;
    let mut replaced = false;
    while i + 6 <= data.len() {
        let e_ino = read_u32(&data, i) as usize;
        let nlen = u16::from_le_bytes([data[i + 4], data[i + 5]]) as usize;
        let entry_start = i;
        i += 6;
        if i + nlen > data.len() {
            break;
        }
        let entry_end = i + nlen;
        if &data[i..entry_end] == name.as_bytes() {
            out.extend_from_slice(&(ino as u32).to_le_bytes());
            out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(name.as_bytes());
            replaced = true;
        } else {
            out.extend_from_slice(&data[entry_start..entry_end]);
        }
        i = entry_end;
    }
    if !replaced {
        out.extend_from_slice(&(ino as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(name.as_bytes());
    }
    data = out;
    syrofs_write_data(dir_ino, &data)
}

fn syrofs_dir_remove(dir_ino: usize, name: &str) -> Result<(), i64> {
    let data = syrofs_read_all(dir_ino)?;
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0usize;
    let mut found = false;
    while i + 6 <= data.len() {
        let nlen = u16::from_le_bytes([data[i + 4], data[i + 5]]) as usize;
        let entry_start = i;
        i += 6;
        if i + nlen > data.len() {
            break;
        }
        let entry_end = i + nlen;
        if &data[i..entry_end] == name.as_bytes() {
            found = true;
        } else {
            out.extend_from_slice(&data[entry_start..entry_end]);
        }
        i = entry_end;
    }
    if !found {
        return Err(-errno::NOENT);
    }
    syrofs_write_data(dir_ino, &out)
}

fn syrofs_resolve(path: &str) -> Result<usize, i64> {
    let mut cur = 1usize; // root inode
    for seg in path.split('/').filter(|s| !s.is_empty()) {
        let ino = unsafe { SYROFS.r().inodes.get(cur).copied().ok_or(-errno::NOENT)? };
        if ino.mode != FT_DIR {
            return Err(-errno::NOTDIR);
        }
        cur = syrofs_dir_lookup(cur, seg).ok_or(-errno::NOENT)?;
    }
    Ok(cur)
}

fn syrofs_resolve_parent(path: &str) -> Result<(usize, String), i64> {
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segs.is_empty() {
        return Err(-errno::INVAL);
    }
    let name = String::from(*segs.last().unwrap());
    let mut parent_path = String::new();
    for s in &segs[..segs.len() - 1] {
        parent_path.push('/');
        parent_path.push_str(s);
    }
    let parent = syrofs_resolve(&parent_path)?;
    Ok((parent, name))
}

// ---- Path handling ---------------------------------------------------------

pub fn normalize(cwd: &str, path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let base = if path.starts_with('/') { "" } else { cwd };
    for seg in base.split('/').chain(path.split('/')) {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return String::from("/");
    }
    let mut out = String::new();
    for p in parts {
        out.push('/');
        out.push_str(p);
    }
    out
}

fn is_disk_path(path: &str) -> bool {
    path == DISK_MOUNT || path.starts_with("/disk/")
}

fn disk_subpath(path: &str) -> &str {
    if path.len() <= DISK_MOUNT.len() {
        "/"
    } else {
        &path[DISK_MOUNT.len()..]
    }
}

// ---- Open file table -------------------------------------------------------

#[derive(Clone)]
pub struct OpenFile {
    pub disk: bool,
    pub ino: usize, // ram index or disk inode index
    pub is_dir: bool,
    pub offset: usize,
    pub flags: u64,
    pub dir_index: usize,
    pub append: bool,
    pub trunc_pending: bool,
}

struct OpenTable {
    files: Vec<Option<OpenFile>>,
}

static OPEN_FILES: Global<OpenTable> = Global::new(OpenTable { files: Vec::new() });

fn alloc_open_file(of: OpenFile) -> usize {
    unsafe {
        let t = OPEN_FILES.m();
        for (i, slot) in t.files.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(of);
                return i + 1; // fid 0 reserved
            }
        }
        t.files.push(Some(of));
        t.files.len()
    }
}

pub fn open(path: &str, flags: u64) -> Result<usize, i64> {
    let create = (flags & O_CREAT) != 0;
    let trunc = (flags & O_TRUNC) != 0;
    let want_dir = (flags & O_DIRECTORY) != 0;
    if is_disk_path(path) {
        if !syrofs_mounted() {
            return Err(-errno::NOENT);
        }
        let sub = disk_subpath(path);
        let ino = match syrofs_resolve(sub) {
            Ok(i) => i,
            Err(e) => {
                if e == -errno::NOENT && create {
                    let (parent, name) = syrofs_resolve_parent(sub)?;
                    let parent_ino = unsafe { SYROFS.r().inodes[parent].mode };
                    if parent_ino != FT_DIR {
                        return Err(-errno::NOTDIR);
                    }
                    let new_ino = syrofs_alloc_inode().ok_or(-errno::NOSPC)?;
                    unsafe {
                        let st = SYROFS.m();
                        st.inodes[new_ino] = DiskInode::default();
                        st.inodes[new_ino].mode = FT_FILE;
                        st.inodes[new_ino].size = 0;
                        syrofs_write_inode(new_ino, &st.inodes[new_ino]);
                    }
                    syrofs_dir_add(parent, &name, new_ino)?;
                    new_ino
                } else {
                    return Err(e);
                }
            }
        };
        let mode = unsafe { SYROFS.r().inodes.get(ino).map(|x| x.mode).unwrap_or(0) };
        if want_dir && mode != FT_DIR {
            return Err(-errno::NOTDIR);
        }
        if mode == FT_DIR && (flags & 3) != 0 && !want_dir {
            return Err(-errno::ISDIR);
        }
        if trunc && mode == FT_FILE {
            syrofs_write_data(ino, &[])?;
        }
        let fid = alloc_open_file(OpenFile {
            disk: true,
            ino,
            is_dir: mode == FT_DIR,
            offset: 0,
            flags,
            dir_index: 0,
            append: (flags & O_APPEND) != 0,
            trunc_pending: false,
        });
        Ok(fid)
    } else {
        ram_init();
        let ino = match ram_lookup(path) {
            Some(i) => i,
            None => {
                if create {
                    ram_add_file(path, &[])?;
                    ram_lookup(path).ok_or(-errno::NOENT)?
                } else {
                    return Err(-errno::NOENT);
                }
            }
        };
        let mode = unsafe { RAMFS.r().nodes[ino].kind };
        if want_dir && mode != FT_DIR {
            return Err(-errno::NOTDIR);
        }
        if mode == FT_DIR && (flags & 3) != 0 && !want_dir {
            return Err(-errno::ISDIR);
        }
        if trunc && mode == FT_FILE {
            ram_truncate(ino)?;
        }
        let fid = alloc_open_file(OpenFile {
            disk: false,
            ino,
            is_dir: mode == FT_DIR,
            offset: 0,
            flags,
            dir_index: 0,
            append: (flags & O_APPEND) != 0,
            trunc_pending: false,
        });
        Ok(fid)
    }
}

pub fn close(fid: usize) -> Result<(), i64> {
    unsafe {
        let t = OPEN_FILES.m();
        if fid == 0 || fid > t.files.len() || t.files[fid - 1].is_none() {
            return Err(-errno::BADF);
        }
        t.files[fid - 1] = None;
        Ok(())
    }
}

pub fn read(fid: usize, buf: &mut [u8]) -> Result<usize, i64> {
    unsafe {
        let of = {
            let t = OPEN_FILES.r();
            t.files.get(fid - 1).and_then(|x| x.clone()).ok_or(-errno::BADF)?
        };
        if of.is_dir {
            return Err(-errno::ISDIR);
        }
        if of.disk {
            let n = syrofs_read_data(of.ino, of.offset, buf)?;
            if let Some(slot) = OPEN_FILES.m().files.get_mut(fid - 1) {
                if let Some(f) = slot {
                    f.offset += n;
                }
            }
            Ok(n)
        } else {
            let n = ram_read(of.ino, of.offset, buf)?;
            if let Some(slot) = OPEN_FILES.m().files.get_mut(fid - 1) {
                if let Some(f) = slot {
                    f.offset += n;
                }
            }
            Ok(n)
        }
    }
}

pub fn write(fid: usize, data: &[u8]) -> Result<usize, i64> {
    unsafe {
        let of = {
            let t = OPEN_FILES.r();
            t.files.get(fid - 1).and_then(|x| x.clone()).ok_or(-errno::BADF)?
        };
        if of.is_dir {
            return Err(-errno::ISDIR);
        }
        if of.disk {
            let mut content = syrofs_read_all(of.ino)?;
            let off = if of.append { content.len() } else { of.offset };
            if off + data.len() > content.len() {
                content.resize(off + data.len(), 0);
            }
            content[off..off + data.len()].copy_from_slice(data);
            syrofs_write_data(of.ino, &content)?;
            if let Some(slot) = OPEN_FILES.m().files.get_mut(fid - 1) {
                if let Some(f) = slot {
                    f.offset = off + data.len();
                }
            }
            Ok(data.len())
        } else {
            let n = ram_write(of.ino, of.offset, data, of.append)?;
            if let Some(slot) = OPEN_FILES.m().files.get_mut(fid - 1) {
                if let Some(f) = slot {
                    f.offset += n;
                }
            }
            Ok(n)
        }
    }
}

pub fn readdir(fid: usize, index: usize) -> Result<Dirent, i64> {
    unsafe {
        let of = {
            let t = OPEN_FILES.r();
            t.files.get(fid - 1).and_then(|x| x.clone()).ok_or(-errno::BADF)?
        };
        if !of.is_dir {
            return Err(-errno::NOTDIR);
        }
        if of.disk {
            syrofs_dir_list(of.ino, index).ok_or(-errno::NOENT)
        } else {
            ram_list(of.ino, index).ok_or(-errno::NOENT)
        }
    }
}

pub fn stat(path: &str) -> Result<Stat, i64> {
    if is_disk_path(path) {
        if !syrofs_mounted() {
            return Err(-errno::NOENT);
        }
        let ino = syrofs_resolve(disk_subpath(path))?;
        let d = unsafe { SYROFS.r().inodes.get(ino).copied().ok_or(-errno::NOENT)? };
        return Ok(Stat {
            mode: d.mode,
            size: d.size,
            ino: ino as u64,
        });
    }
    ram_init();
    let ino = ram_lookup(path).ok_or(-errno::NOENT)?;
    unsafe {
        let node = &RAMFS.r().nodes[ino];
        Ok(Stat {
            mode: node.kind,
            size: node.data.len() as u64,
            ino: ino as u64,
        })
    }
}

pub fn mkdir(path: &str) -> Result<(), i64> {
    if is_disk_path(path) {
        if !syrofs_mounted() {
            return Err(-errno::NOENT);
        }
        let sub = disk_subpath(path);
        if syrofs_resolve(sub).is_ok() {
            return Err(-errno::EXIST);
        }
        let (parent, name) = syrofs_resolve_parent(sub)?;
        let p = unsafe { SYROFS.r().inodes[parent].mode };
        if p != FT_DIR {
            return Err(-errno::NOTDIR);
        }
        let ino = syrofs_alloc_inode().ok_or(-errno::NOSPC)?;
        unsafe {
            let st = SYROFS.m();
            st.inodes[ino] = DiskInode::default();
            st.inodes[ino].mode = FT_DIR;
            st.inodes[ino].size = 0;
            syrofs_write_inode(ino, &st.inodes[ino]);
        }
        syrofs_dir_add(parent, &name, ino)?;
        Ok(())
    } else {
        ram_mkdir(path)
    }
}

pub fn unlink(path: &str) -> Result<(), i64> {
    if is_disk_path(path) {
        if !syrofs_mounted() {
            return Err(-errno::NOENT);
        }
        let sub = disk_subpath(path);
        let (parent, name) = syrofs_resolve_parent(sub)?;
        let ino = syrofs_dir_lookup(parent, &name).ok_or(-errno::NOENT)?;
        let inode = unsafe { SYROFS.r().inodes[ino] };
        if inode.mode == FT_DIR && inode.size > 0 {
            return Err(-errno::NOTEMPTY);
        }
        syrofs_dir_remove(parent, &name)?;
        syrofs_free_inode_data(&inode);
        unsafe {
            let st = SYROFS.m();
            st.inodes[ino] = DiskInode::default();
            syrofs_write_inode(ino, &st.inodes[ino]);
        }
        Ok(())
    } else {
        ram_unlink(path)
    }
}

pub fn rename(old: &str, new: &str) -> Result<(), i64> {
    if is_disk_path(old) && is_disk_path(new) {
        if !syrofs_mounted() {
            return Err(-errno::NOENT);
        }
        let old_sub = disk_subpath(old);
        let new_sub = disk_subpath(new);
        let (old_parent, old_name) = syrofs_resolve_parent(old_sub)?;
        let ino = syrofs_dir_lookup(old_parent, &old_name).ok_or(-errno::NOENT)?;
        let (new_parent, new_name) = syrofs_resolve_parent(new_sub)?;
        let p = unsafe { SYROFS.r().inodes[new_parent].mode };
        if p != FT_DIR {
            return Err(-errno::NOTDIR);
        }
        syrofs_dir_add(new_parent, &new_name, ino)?;
        syrofs_dir_remove(old_parent, &old_name)?;
        Ok(())
    } else if !is_disk_path(old) && !is_disk_path(new) {
        ram_rename(old, new)
    } else {
        // Cross-filesystem move: copy then delete
        let data = read_file_all(old)?;
        write_file_all(new, &data)?;
        unlink(old)?;
        Ok(())
    }
}

pub fn read_file_all(path: &str) -> Result<Vec<u8>, i64> {
    if is_disk_path(path) {
        if !syrofs_mounted() {
            return Err(-errno::NOENT);
        }
        let ino = syrofs_resolve(disk_subpath(path))?;
        return syrofs_read_all(ino);
    }
    ram_init();
    let ino = ram_lookup(path).ok_or(-errno::NOENT)?;
    unsafe {
        let node = &RAMFS.r().nodes[ino];
        if node.kind != FT_FILE {
            return Err(-errno::ISDIR);
        }
        Ok(node.data.clone())
    }
}

pub fn write_file_all(path: &str, data: &[u8]) -> Result<(), i64> {
    if is_disk_path(path) {
        if !syrofs_mounted() {
            return Err(-errno::NOENT);
        }
        let sub = disk_subpath(path);
        let ino = match syrofs_resolve(sub) {
            Ok(i) => i,
            Err(_) => {
                let (parent, name) = syrofs_resolve_parent(sub)?;
                let p = unsafe { SYROFS.r().inodes[parent].mode };
                if p != FT_DIR {
                    return Err(-errno::NOTDIR);
                }
                let ino = syrofs_alloc_inode().ok_or(-errno::NOSPC)?;
                unsafe {
                    let st = SYROFS.m();
                    st.inodes[ino] = DiskInode::default();
                    st.inodes[ino].mode = FT_FILE;
                    st.inodes[ino].size = 0;
                    syrofs_write_inode(ino, &st.inodes[ino]);
                }
                syrofs_dir_add(parent, &name, ino)?;
                ino
            }
        };
        return syrofs_write_data(ino, data);
    }
    ram_add_file(path, data)
}

// ---- Initrd unpack ---------------------------------------------------------

pub fn unpack_initrd(addr: usize, size: usize) -> Result<usize, i64> {
    if addr == 0 || size < 12 {
        return Err(-errno::INVAL);
    }
    unsafe {
        let bytes = core::slice::from_raw_parts(addr as *const u8, size);
        if &bytes[..8] != b"SYROAR01" {
            return Err(-errno::INVAL);
        }
        let count = read_u32(bytes, 8) as usize;
        let mut off = 12usize;
        let mut entries = 0usize;
        for _ in 0..count {
            if off + 7 > size {
                break;
            }
            let nlen = u16::from_le_bytes([bytes[off], bytes[off + 1]]) as usize;
            let kind = bytes[off + 2];
            let dlen = read_u32(bytes, off + 3) as usize;
            off += 7;
            if off + nlen + dlen > size {
                break;
            }
            let name = core::str::from_utf8(&bytes[off..off + nlen]).map_err(|_| -errno::INVAL)?;
            off += nlen;
            let data = &bytes[off..off + dlen];
            off += dlen;
            let path = alloc::format!("/{}", name);
            if kind == 2 {
                if ram_lookup(&path).is_none() {
                    let _ = ram_mkdir(&path);
                }
            } else {
                let _ = ram_add_file(&path, data);
            }
            entries += 1;
        }
        Ok(entries)
    }
}

pub fn init() {
    ram_init();
}
