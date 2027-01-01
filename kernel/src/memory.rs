//! Validated UEFI memory-map parsing and address primitives.
//!
//! This module parses firmware memory maps and provides physical-memory primitives.
//! Only conventional memory is classified as immediately usable. Loader,
//! boot-services, ACPI and runtime regions remain unavailable until a later
//! stage can prove that their contents are no longer needed.

pub mod manager;
pub mod pmm;
pub mod paging;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct PhysAddr(pub u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct VirtAddr(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageRegion {
    pub start: VirtAddr,
    pub page_count: u64,
}

impl PageRegion {
    pub const fn is_empty(self) -> bool {
        self.page_count == 0
    }
}

pub const PAGE_SIZE: u64 = 4096;
const EFI_MEMORY_DESCRIPTOR_VERSION: u32 = 1;
const EFI_MEMORY_DESCRIPTOR_SIZE: usize = 40;
const MAX_MEMORY_MAP_BYTES: usize = 1024 * 1024;
const MAX_DESCRIPTOR_COUNT: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum EfiMemoryType {
    Reserved = 0,
    LoaderCode = 1,
    LoaderData = 2,
    BootServicesCode = 3,
    BootServicesData = 4,
    RuntimeServicesCode = 5,
    RuntimeServicesData = 6,
    Conventional = 7,
    Unusable = 8,
    AcpiReclaim = 9,
    AcpiNvs = 10,
    Mmio = 11,
    MmioPort = 12,
    PalCode = 13,
    Persistent = 14,
    Unaccepted = 15,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionKind {
    /// The only type eligible for physical allocation in this stage.
    Usable,
    /// Potentially reclaimable later; never allocated by this parser.
    Reclaimable,
    /// Firmware, loader, runtime, MMIO, or otherwise reserved memory.
    Reserved,
    /// Memory explicitly reported as unusable by firmware.
    Unusable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryRegion {
    pub start: PhysAddr,
    pub length: u64,
    pub kind: RegionKind,
}

impl MemoryRegion {
    pub fn end_exclusive(self) -> Option<u64> {
        self.start.0.checked_add(self.length)
    }

    pub const fn is_page_aligned(self) -> bool {
        self.start.0 % PAGE_SIZE == 0 && self.length % PAGE_SIZE == 0
    }
}

/// The stable prefix of an EFI_MEMORY_DESCRIPTOR (40 bytes).
/// Firmware may use a larger descriptor stride; only this prefix is read.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct EfiMemoryDescriptor {
    pub memory_type: u32,
    pub _padding: u32,
    pub physical_start: u64,
    pub virtual_start: u64,
    pub number_of_pages: u64,
    pub attribute: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryMapError {
    InvalidBootInfo,
    InvalidFramebuffer,
    NullMemoryMap,
    EmptyMemoryMap,
    MapTooLarge,
    InvalidDescriptorVersion,
    InvalidDescriptorSize,
    MisalignedDescriptorSize,
    TruncatedDescriptor,
    TooManyDescriptors,
    InvalidRegion,
    OverlappingRegions,
}

pub fn validate_boot_info(info: &crate::BootInfo) -> Result<(), MemoryMapError> {
    if info.magic != crate::BootInfo::MAGIC || info.version != crate::BootInfo::VERSION {
        return Err(MemoryMapError::InvalidBootInfo);
    }
    if info.memory_map.is_null() {
        return Err(MemoryMapError::NullMemoryMap);
    }
    validate_map_layout(
        info.memory_map_size,
        info.descriptor_size,
        info.descriptor_version,
    )?;
    crate::graphics::validate(
        info.framebuffer_base,
        info.framebuffer_size,
        info.horizontal_resolution,
        info.vertical_resolution,
        info.pixels_per_scan_line,
        info.pixel_format,
        info.pixel_information,
    )
    .map_err(|_| MemoryMapError::InvalidFramebuffer)
}

fn validate_map_layout(
    map_size: usize,
    descriptor_size: usize,
    descriptor_version: u32,
) -> Result<usize, MemoryMapError> {
    if map_size == 0 {
        return Err(MemoryMapError::EmptyMemoryMap);
    }
    if map_size > MAX_MEMORY_MAP_BYTES {
        return Err(MemoryMapError::MapTooLarge);
    }
    if descriptor_version != EFI_MEMORY_DESCRIPTOR_VERSION {
        return Err(MemoryMapError::InvalidDescriptorVersion);
    }
    if descriptor_size < EFI_MEMORY_DESCRIPTOR_SIZE {
        return Err(MemoryMapError::InvalidDescriptorSize);
    }
    if descriptor_size % 8 != 0 {
        return Err(MemoryMapError::MisalignedDescriptorSize);
    }
    if map_size % descriptor_size != 0 {
        return Err(MemoryMapError::TruncatedDescriptor);
    }
    let count = map_size / descriptor_size;
    if count == 0 {
        return Err(MemoryMapError::EmptyMemoryMap);
    }
    if count > MAX_DESCRIPTOR_COUNT {
        return Err(MemoryMapError::TooManyDescriptors);
    }
    Ok(count)
}

/// A validated, allocation-free view over a UEFI memory map.
pub struct MemoryMapView<'a> {
    bytes: &'a [u8],
    descriptor_size: usize,
    descriptor_count: usize,
}

impl<'a> MemoryMapView<'a> {
    pub fn from_bytes(
        bytes: &'a [u8],
        descriptor_size: usize,
        descriptor_version: u32,
    ) -> Result<Self, MemoryMapError> {
        let count = validate_map_layout(bytes.len(), descriptor_size, descriptor_version)?;
        let view = Self {
            bytes,
            descriptor_size,
            descriptor_count: count,
        };
        view.validate_regions()?;
        Ok(view)
    }

    /// Creates a view over the firmware-owned map supplied in BootInfo.
    ///
    /// # Safety
    /// The caller must guarantee that info.memory_map points to at least
    /// info.memory_map_size readable bytes for the lifetime of the result.
    /// The UEFI handoff currently keeps the map in static loader storage.
    pub unsafe fn from_boot_info(
        info: &'a crate::BootInfo,
    ) -> Result<Self, MemoryMapError> {
        validate_boot_info(info)?;
        // SAFETY: guaranteed by this function's caller and checked metadata.
        let bytes = unsafe {
            core::slice::from_raw_parts(info.memory_map, info.memory_map_size)
        };
        Self::from_bytes(bytes, info.descriptor_size, info.descriptor_version)
    }

    pub const fn descriptor_count(&self) -> usize {
        self.descriptor_count
    }

    pub fn descriptor(&self, index: usize) -> Option<EfiMemoryDescriptor> {
        if index >= self.descriptor_count {
            return None;
        }
        let offset = index.checked_mul(self.descriptor_size)?;
        let end = offset.checked_add(EFI_MEMORY_DESCRIPTOR_SIZE)?;
        let prefix = self.bytes.get(offset..end)?;
        // SAFETY: the range is checked and read_unaligned handles firmware stride.
        Some(unsafe {
            core::ptr::read_unaligned(prefix.as_ptr().cast::<EfiMemoryDescriptor>())
        })
    }

    pub fn region(&self, index: usize) -> Option<MemoryRegion> {
        let descriptor = self.descriptor(index)?;
        let length = descriptor.number_of_pages.checked_mul(PAGE_SIZE)?;
        let region = MemoryRegion {
            start: PhysAddr(descriptor.physical_start),
            length,
            kind: classify_memory_type(descriptor.memory_type),
        };
        if length == 0 || !region.is_page_aligned() || region.end_exclusive().is_none() {
            return None;
        }
        Some(region)
    }

    fn validate_regions(&self) -> Result<(), MemoryMapError> {
        for i in 0..self.descriptor_count {
            let a = self.region(i).ok_or(MemoryMapError::InvalidRegion)?;
            let a_end = a.end_exclusive().ok_or(MemoryMapError::InvalidRegion)?;
            for j in 0..i {
                let b = self.region(j).ok_or(MemoryMapError::InvalidRegion)?;
                let b_end = b.end_exclusive().ok_or(MemoryMapError::InvalidRegion)?;
                if a.start.0 < b_end && b.start.0 < a_end {
                    return Err(MemoryMapError::OverlappingRegions);
                }
            }
        }
        Ok(())
    }
}

pub const fn classify_memory_type(memory_type: u32) -> RegionKind {
    match memory_type {
        7 => RegionKind::Usable,
        9 => RegionKind::Reclaimable,
        8 => RegionKind::Unusable,
        _ => RegionKind::Reserved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;
    use std::vec::Vec;

    fn descriptor(memory_type: u32, base: u64, pages: u64) -> Vec<u8> {
        let mut bytes = vec![0u8; EFI_MEMORY_DESCRIPTOR_SIZE];
        bytes[0..4].copy_from_slice(&memory_type.to_le_bytes());
        bytes[8..16].copy_from_slice(&base.to_le_bytes());
        bytes[16..24].copy_from_slice(&0u64.to_le_bytes());
        bytes[24..32].copy_from_slice(&pages.to_le_bytes());
        bytes[32..40].copy_from_slice(&0u64.to_le_bytes());
        bytes
    }

    #[test]
    fn accepts_conventional_memory_and_classifies_it_usable() {
        let bytes = descriptor(7, 0x10_0000, 16);
        let map = MemoryMapView::from_bytes(&bytes, EFI_MEMORY_DESCRIPTOR_SIZE, 1).unwrap();
        let region = map.region(0).unwrap();
        assert_eq!(region.kind, RegionKind::Usable);
        assert_eq!(region.length, 16 * PAGE_SIZE);
        assert_eq!(region.end_exclusive(), Some(0x11_0000));
    }

    #[test]
    fn loader_and_runtime_memory_are_not_usable() {
        for kind in [1, 2, 3, 4, 5, 6, 10, 11, 14, 15, 99] {
            assert_eq!(classify_memory_type(kind), RegionKind::Reserved);
        }
        assert_eq!(classify_memory_type(9), RegionKind::Reclaimable);
        assert_eq!(classify_memory_type(8), RegionKind::Unusable);
    }

    #[test]
    fn rejects_bad_descriptor_layouts() {
        let bytes = descriptor(7, 0x10_0000, 1);
        assert_eq!(
            MemoryMapView::from_bytes(&bytes, 32, 1).err(),
            Some(MemoryMapError::InvalidDescriptorSize)
        );
        assert_eq!(
            MemoryMapView::from_bytes(&bytes, 40, 2).err(),
            Some(MemoryMapError::InvalidDescriptorVersion)
        );
        assert_eq!(
            MemoryMapView::from_bytes(&bytes[..39], 40, 1).err(),
            Some(MemoryMapError::TruncatedDescriptor)
        );
        assert_eq!(
            MemoryMapView::from_bytes(&[], 40, 1).err(),
            Some(MemoryMapError::EmptyMemoryMap)
        );
    }

    #[test]
    fn rejects_unaligned_and_overflowing_regions() {
        let unaligned = descriptor(7, 0x10_0001, 1);
        assert_eq!(
            MemoryMapView::from_bytes(&unaligned, 40, 1).err(),
            Some(MemoryMapError::InvalidRegion)
        );

        let overflowing = descriptor(7, u64::MAX - 0xFFF, 2);
        assert_eq!(
            MemoryMapView::from_bytes(&overflowing, 40, 1).err(),
            Some(MemoryMapError::InvalidRegion)
        );
    }

    #[test]
    fn rejects_overlapping_descriptors() {
        let mut bytes = descriptor(7, 0x10_0000, 4);
        bytes.extend_from_slice(&descriptor(7, 0x10_2000, 4));
        assert_eq!(
            MemoryMapView::from_bytes(&bytes, 40, 1).err(),
            Some(MemoryMapError::OverlappingRegions)
        );
    }

    #[test]
    fn supports_firmware_descriptor_strides_larger_than_prefix() {
        let mut bytes = descriptor(7, 0x20_0000, 2);
        bytes.extend_from_slice(&[0u8; 8]);
        let map = MemoryMapView::from_bytes(&bytes, 48, 1).unwrap();
        assert_eq!(map.descriptor_count(), 1);
        assert_eq!(map.region(0).unwrap().start, PhysAddr(0x20_0000));
        assert!(map.descriptor(1).is_none());
    }
}
