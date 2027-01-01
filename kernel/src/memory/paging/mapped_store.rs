//! Page-table storage backed by an explicitly established physical-memory window.
//!
//! This backend does not create the window or change CR3. The unsafe constructor
//! makes the mapping precondition explicit: the caller must supply a stable,
//! writable, identity-independent virtual mapping covering the complete physical
//! interval, and must keep it valid for the store's lifetime.

use core::ptr::NonNull;

use super::{PageTableStore, PagingError};
use crate::memory::{pmm::FrameAllocator, PhysAddr, PAGE_SIZE};

const ENTRIES_PER_TABLE: usize = 512;

/// A physical interval exposed through an already-installed virtual mapping.
pub struct PhysicalMemoryWindow {
    physical_base: u64,
    length: u64,
    virtual_base: NonNull<u8>,
}

impl PhysicalMemoryWindow {
    /// Describes an existing mapping; it does not install page tables.
    ///
    /// # Safety
    /// The caller must guarantee that `virtual_base..virtual_base+length` is a
    /// stable, writable mapping of physical bytes
    /// `physical_base..physical_base+length` for the lifetime of this value.
    /// The mapping must be valid for volatile 64-bit accesses and must not be
    /// concurrently remapped or unmapped. The physical base and virtual base
    /// must both be page aligned.
    pub unsafe fn new(
        physical_base: u64,
        virtual_base: NonNull<u8>,
        length: u64,
    ) -> Result<Self, PagingError> {
        if physical_base % PAGE_SIZE != 0
            || (virtual_base.as_ptr() as usize as u64) % PAGE_SIZE != 0
            || length == 0
            || length % PAGE_SIZE != 0
            || physical_base.checked_add(length).is_none()
            || (virtual_base.as_ptr() as usize).checked_add(length as usize).is_none()
        {
            return Err(PagingError::InvalidPhysicalAddress);
        }
        Ok(Self { physical_base, length, virtual_base })
    }

    fn entry_pointer(&self, table: PhysAddr, index: usize) -> Option<*mut u64> {
        if index >= ENTRIES_PER_TABLE || table.0 % PAGE_SIZE != 0 {
            return None;
        }
        let offset = table.0.checked_sub(self.physical_base)?;
        let table_end = offset.checked_add(PAGE_SIZE)?;
        if table_end > self.length {
            return None;
        }
        let byte_offset = offset.checked_add((index * core::mem::size_of::<u64>()) as u64)?;
        // SAFETY: constructor contract guarantees the complete physical window
        // is mapped at virtual_base and remains valid for the store's lifetime.
        Some(unsafe { self.virtual_base.as_ptr().add(byte_offset as usize).cast::<u64>() })
    }
}

/// A real page-table store over a caller-established physical-memory mapping.
///
/// The allocator and window must cover the same usable physical frames. This
/// type deliberately does not assume that physical addresses are identity mapped.
pub struct MappedPageTableStore<'a, const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize> {
    allocator: &'a mut FrameAllocator<MAX_REGIONS, MAX_TRACKED_FRAMES>,
    window: PhysicalMemoryWindow,
}

impl<'a, const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize>
    MappedPageTableStore<'a, MAX_REGIONS, MAX_TRACKED_FRAMES>
{
    /// # Safety
    /// Every frame returned by allocator must lie within window, and the
    /// window's mapping contract must remain valid for this store's lifetime.
    pub unsafe fn new(
        allocator: &'a mut FrameAllocator<MAX_REGIONS, MAX_TRACKED_FRAMES>,
        window: PhysicalMemoryWindow,
    ) -> Self {
        Self { allocator, window }
    }
}

impl<const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize> PageTableStore
    for MappedPageTableStore<'_, MAX_REGIONS, MAX_TRACKED_FRAMES>
{
    fn allocate_zeroed_table(&mut self) -> Result<PhysAddr, PagingError> {
        let frame = self.allocator.allocate().map_err(|_| PagingError::OutOfTableMemory)?;
        if self.window.entry_pointer(frame, ENTRIES_PER_TABLE - 1).is_none() {
            let _ = self.allocator.release(frame);
            return Err(PagingError::InvalidPhysicalAddress);
        }
        for index in 0..ENTRIES_PER_TABLE {
            let pointer = self.window.entry_pointer(frame, index)
                .ok_or(PagingError::TableAccessFailed)?;
            // SAFETY: the window contract guarantees writable mapped table bytes.
            unsafe { core::ptr::write_volatile(pointer, 0) };
        }
        Ok(frame)
    }

    fn read_entry(&self, table: PhysAddr, index: usize) -> Option<u64> {
        let pointer = self.window.entry_pointer(table, index)?;
        // SAFETY: the window contract guarantees readable mapped table bytes.
        Some(unsafe { core::ptr::read_volatile(pointer) })
    }

    fn write_entry(
        &mut self,
        table: PhysAddr,
        index: usize,
        value: u64,
    ) -> Result<(), PagingError> {
        let pointer = self.window.entry_pointer(table, index)
            .ok_or(PagingError::TableAccessFailed)?;
        // SAFETY: the window contract guarantees writable mapped table bytes.
        unsafe { core::ptr::write_volatile(pointer, value) };
        Ok(())
    }
}
