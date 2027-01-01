//! Oreboot adapter boundary for early physical-memory management.
//!
//! This deliberately wraps Oreboot's bounded Rust frame allocator. It is not
//! the imported LiberNT NT memory manager and does not own page tables or
//! virtual address spaces.

use super::{pmm::{AllocError, FrameAllocator}, MemoryMapView, PhysAddr};

pub struct EarlyMemoryManager<const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize> {
    frames: FrameAllocator<MAX_REGIONS, MAX_TRACKED_FRAMES>,
    initialized: bool,
}

impl<const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize>
    EarlyMemoryManager<MAX_REGIONS, MAX_TRACKED_FRAMES>
{
    pub const fn new() -> Self {
        Self { frames: FrameAllocator::new(), initialized: false }
    }

    pub fn initialize(&mut self, map: &MemoryMapView<'_>) -> Result<(), AllocError> {
        self.initialized = false;
        self.frames.initialize(map)?;
        self.initialized = true;
        Ok(())
    }

    pub fn allocate_frame(&mut self) -> Result<PhysAddr, AllocError> {
        if !self.initialized { return Err(AllocError::OutOfMemory); }
        self.frames.allocate()
    }

    pub fn release_frame(&mut self, frame: PhysAddr) -> Result<(), AllocError> {
        if !self.initialized { return Err(AllocError::FrameNotAllocated); }
        self.frames.release(frame)
    }

    pub const fn is_initialized(&self) -> bool { self.initialized }
    pub const fn region_count(&self) -> usize { self.frames.region_count() }
    pub const fn allocated_count(&self) -> usize { self.frames.allocated_count() }
}

impl<const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize> Default
    for EarlyMemoryManager<MAX_REGIONS, MAX_TRACKED_FRAMES>
{
    fn default() -> Self { Self::new() }
}
