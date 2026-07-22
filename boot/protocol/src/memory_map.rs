//! Memory map handling for boot protocol
//!
//! This module defines the memory map structures and functions for
//! managing physical memory information from the bootloader.

use core::slice;
use core::fmt;

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// Memory region type
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemoryRegionType {
    /// Usable memory for the OS
    Usable = 1,
    /// Reserved memory (do not use)
    Reserved = 2,
    /// ACPI reclaimable memory
    AcpiReclaimable = 3,
    /// ACPI NVS memory
    AcpiNvs = 4,
    /// Bad memory (should not be used)
    BadMemory = 5,
    /// Bootloader reclaimable memory
    BootloaderReclaimable = 6,
    /// Kernel code/data
    Kernel = 7,
    /// Framebuffer memory
    Framebuffer = 8,
    /// Reserved for future use
    ReservedFuture = 9,
}

impl MemoryRegionType {
    /// Check if the region is usable by the OS
    pub fn is_usable(&self) -> bool {
        matches!(self, Self::Usable | Self::BootloaderReclaimable)
    }
    
    /// Check if the region is reserved
    pub fn is_reserved(&self) -> bool {
        matches!(self, Self::Reserved | Self::BadMemory)
    }
    
    /// Check if the region contains ACPI data
    pub fn is_acpi(&self) -> bool {
        matches!(self, Self::AcpiReclaimable | Self::AcpiNvs)
    }
}

impl TryFrom<u32> for MemoryRegionType {
    type Error = u32;
    
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Usable),
            2 => Ok(Self::Reserved),
            3 => Ok(Self::AcpiReclaimable),
            4 => Ok(Self::AcpiNvs),
            5 => Ok(Self::BadMemory),
            6 => Ok(Self::BootloaderReclaimable),
            7 => Ok(Self::Kernel),
            8 => Ok(Self::Framebuffer),
            9 => Ok(Self::ReservedFuture),
            _ => Err(value),
        }
    }
}

impl fmt::Display for MemoryRegionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Usable => "usable",
            Self::Reserved => "reserved",
            Self::AcpiReclaimable => "ACPI reclaimable",
            Self::AcpiNvs => "ACPI NVS",
            Self::BadMemory => "bad memory",
            Self::BootloaderReclaimable => "bootloader reclaimable",
            Self::Kernel => "kernel",
            Self::Framebuffer => "framebuffer",
            Self::ReservedFuture => "reserved future",
        };
        write!(f, "{}", name)
    }
}

/// A single memory region
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct MemoryRegion {
    /// Start address of the region
    pub base: u64,
    /// Length of the region in bytes
    pub length: u64,
    /// Type of the region
    pub region_type: u32,
    /// ACPI 3.0 extended attributes
    pub acpi_attributes: u64,
}

impl MemoryRegion {
    /// Create a new memory region
    pub const fn new(base: u64, length: u64, region_type: MemoryRegionType) -> Self {
        Self {
            base,
            length,
            region_type: region_type as u32,
            acpi_attributes: 0,
        }
    }
    
    /// Get the region type
    pub fn region_type(&self) -> MemoryRegionType {
        MemoryRegionType::try_from(self.region_type).unwrap_or(MemoryRegionType::Reserved)
    }
    
    /// Check if the region is usable
    pub fn is_usable(&self) -> bool {
        self.region_type().is_usable()
    }
    
    /// Get the end address (exclusive)
    pub fn end(&self) -> u64 {
        self.base + self.length
    }
    
    /// Check if this region overlaps with another
    pub fn overlaps(&self, other: &MemoryRegion) -> bool {
        self.base < other.end() && other.base < self.end()
    }
    
    /// Check if the region contains an address
    pub fn contains(&self, address: u64) -> bool {
        self.base <= address && address < self.end()
    }
}

/// Memory map containing multiple regions
#[repr(C)]
#[derive(Debug, Clone)]
pub struct MemoryMap {
    /// Number of entries
    pub entries: usize,
    /// Pointer to entries
    pub entries_ptr: *const MemoryRegion,
    /// Total memory size
    pub total_size: u64,
    /// Usable memory size
    pub usable_size: u64,
}

impl MemoryMap {
    /// Create a new memory map from a slice
    pub fn from_slice(regions: &[MemoryRegion]) -> Self {
        let mut total = 0;
        let mut usable = 0;
        
        for region in regions {
            total += region.length;
            if region.is_usable() {
                usable += region.length;
            }
        }
        
        Self {
            entries: regions.len(),
            entries_ptr: regions.as_ptr(),
            total_size: total,
            usable_size: usable,
        }
    }
    
    /// Get the regions as a slice
    pub fn regions(&self) -> Option<&[MemoryRegion]> {
        if self.entries == 0 || self.entries_ptr.is_null() {
            None
        } else {
            unsafe {
                Some(slice::from_raw_parts(
                    self.entries_ptr,
                    self.entries,
                ))
            }
        }
    }
    
    /// Get an iterator over the memory regions
    pub fn iter(&self) -> MemoryMapIter<'_> {
        MemoryMapIter {
            map: self,
            index: 0,
        }
    }
    
    /// Find a region containing an address
    pub fn find_region(&self, address: u64) -> Option<&MemoryRegion> {
        self.iter().find(|r| r.contains(address))
    }
    
    /// Get the highest usable memory address
    pub fn max_address(&self) -> Option<u64> {
        self.iter()
            .filter(|r| r.is_usable())
            .map(|r| r.end())
            .max()
    }
    
    /// Get the largest usable memory region
    pub fn largest_region(&self) -> Option<&MemoryRegion> {
        self.iter()
            .filter(|r| r.is_usable())
            .max_by(|a, b| a.length.cmp(&b.length))
    }
}

/// Iterator over memory regions
pub struct MemoryMapIter<'a> {
    map: &'a MemoryMap,
    index: usize,
}

impl<'a> Iterator for MemoryMapIter<'a> {
    type Item = &'a MemoryRegion;
    
    fn next(&mut self) -> Option<Self::Item> {
        let regions = self.map.regions()?;
        if self.index < regions.len() {
            let region = &regions[self.index];
            self.index += 1;
            Some(region)
        } else {
            None
        }
    }
}

impl<'a> ExactSizeIterator for MemoryMapIter<'a> {
    fn len(&self) -> usize {
        self.map.entries
    }
}

#[cfg(feature = "alloc")]
impl MemoryMap {
    /// Create a memory map from a vector of regions
    pub fn from_vec(regions: Vec<MemoryRegion>) -> Self {
        let total = regions.iter().map(|r| r.length).sum();
        let usable = regions
            .iter()
            .filter(|r| r.is_usable())
            .map(|r| r.length)
            .sum();
        
        // Note: This leaks memory but is only used during boot
        let ptr = regions.as_ptr();
        core::mem::forget(regions);
        
        Self {
            entries: 0, // We don't know the length anymore
            entries_ptr: ptr,
            total_size: total,
            usable_size: usable,
        }
    }
}

/// Memory map builder for bootloader usage
#[cfg(feature = "alloc")]
#[derive(Debug, Clone)]
pub struct MemoryMapBuilder {
    regions: Vec<MemoryRegion>,
}

#[cfg(feature = "alloc")]
impl MemoryMapBuilder {
    /// Create a new memory map builder
    pub fn new() -> Self {
        Self {
            regions: Vec::new(),
        }
    }
    
    /// Add a memory region
    pub fn add_region(&mut self, base: u64, length: u64, region_type: MemoryRegionType) {
        let region = MemoryRegion::new(base, length, region_type);
        self.regions.push(region);
    }
    
    /// Add a usable memory region
    pub fn add_usable(&mut self, base: u64, length: u64) {
        self.add_region(base, length, MemoryRegionType::Usable);
    }
    
    /// Add a reserved memory region
    pub fn add_reserved(&mut self, base: u64, length: u64) {
        self.add_region(base, length, MemoryRegionType::Reserved);
    }
    
    /// Sort regions by base address
    pub fn sort(&mut self) {
        self.regions.sort_by_key(|r| r.base);
    }
    
    /// Merge adjacent regions of the same type
    pub fn merge(&mut self) {
        if self.regions.is_empty() {
            return;
        }
        
        let mut merged = Vec::new();
        let mut current = self.regions[0];
        
        for region in self.regions.drain(1..) {
            if region.region_type == current.region_type
                && current.end() == region.base
            {
                // Merge adjacent regions
                current.length += region.length;
            } else {
                merged.push(current);
                current = region;
            }
        }
        merged.push(current);
        
        self.regions = merged;
    }
    
    /// Build the memory map
    pub fn build(self) -> MemoryMap {
        MemoryMap::from_vec(self.regions)
    }
    
    /// Get the number of regions
    pub fn len(&self) -> usize {
        self.regions.len()
    }
    
    /// Check if the builder is empty
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }
}

impl Default for MemoryMapBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_memory_region_type() {
        assert!(MemoryRegionType::Usable.is_usable());
        assert!(!MemoryRegionType::Reserved.is_usable());
        assert_eq!(MemoryRegionType::Reserved as u32, 2);
    }
    
    #[test]
    fn test_memory_region() {
        let region = MemoryRegion::new(0x1000, 0x1000, MemoryRegionType::Usable);
        assert_eq!(region.base, 0x1000);
        assert_eq!(region.length, 0x1000);
        assert_eq!(region.end(), 0x2000);
        assert!(region.is_usable());
    }
    
    #[cfg(feature = "alloc")]
    #[test]
    fn test_memory_map_builder() {
        let mut builder = MemoryMapBuilder::new();
        builder.add_usable(0x1000, 0x1000);
        builder.add_reserved(0x2000, 0x1000);
        builder.add_usable(0x3000, 0x1000);
        
        assert_eq!(builder.len(), 3);
        
        builder.sort();
        builder.merge();
        
        let map = builder.build();
        assert_eq!(map.total_size, 0x3000);
        assert_eq!(map.usable_size, 0x2000);
    }
}