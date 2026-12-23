//! Fixed-capacity physical frame allocator.
//!
//! This allocator manages 4 KiB frames from validated conventional-memory
//! descriptors. It never dereferences returned physical addresses. The caller
//! must ensure an appropriate physical mapping exists before using a frame.
//! It is single-core and requires external synchronization before SMP use.

use super::{MemoryMapView, PhysAddr, RegionKind, PAGE_SIZE};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocError {
    RegionCapacityExceeded,
    AllocationTrackingFull,
    FreeListFull,
    OutOfMemory,
    InvalidFrame,
    FrameNotAllocated,
}

#[derive(Clone, Copy)]
struct FreeRange {
    start: u64,
    end: u64,
    next: u64,
}

impl FreeRange {
    const EMPTY: Self = Self {
        start: 0,
        end: 0,
        next: 0,
    };
}

/// A bounded allocator with a bump cursor per usable region and a LIFO
/// free-frame cache. Capacity limits are explicit and fail closed.
pub struct FrameAllocator<const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize> {
    ranges: [FreeRange; MAX_REGIONS],
    range_count: usize,
    allocated: [u64; MAX_TRACKED_FRAMES],
    allocated_count: usize,
    released: [u64; MAX_TRACKED_FRAMES],
    released_count: usize,
}

impl<const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize>
    FrameAllocator<MAX_REGIONS, MAX_TRACKED_FRAMES>
{
    pub const fn new() -> Self {
        Self {
            ranges: [FreeRange::EMPTY; MAX_REGIONS],
            range_count: 0,
            allocated: [0; MAX_TRACKED_FRAMES],
            allocated_count: 0,
            released: [0; MAX_TRACKED_FRAMES],
            released_count: 0,
        }
    }

    /// Initializes from a previously validated map. Only conventional
    /// memory enters the allocator; reclaimable and all reserved types stay out.
    pub fn initialize(&mut self, map: &MemoryMapView<'_>) -> Result<(), AllocError> {
        self.ranges = [FreeRange::EMPTY; MAX_REGIONS];
        self.range_count = 0;
        self.allocated_count = 0;
        self.released_count = 0;
        self.allocated = [0; MAX_TRACKED_FRAMES];
        self.released = [0; MAX_TRACKED_FRAMES];

        for index in 0..map.descriptor_count() {
            let region = map.region(index).ok_or(AllocError::InvalidFrame)?;
            if region.kind != RegionKind::Usable {
                continue;
            }
            if self.range_count == MAX_REGIONS {
                self.ranges = [FreeRange::EMPTY; MAX_REGIONS];
                self.range_count = 0;
                return Err(AllocError::RegionCapacityExceeded);
            }
            let end = region.end_exclusive().ok_or(AllocError::InvalidFrame)?;
            self.ranges[self.range_count] = FreeRange {
                start: region.start.0,
                end,
                next: region.start.0,
            };
            self.range_count += 1;
        }
        Ok(())
    }

    pub fn allocate(&mut self) -> Result<PhysAddr, AllocError> {
        if self.allocated_count == MAX_TRACKED_FRAMES {
            return Err(AllocError::AllocationTrackingFull);
        }

        if self.released_count != 0 {
            self.released_count -= 1;
            let frame = self.released[self.released_count];
            self.released[self.released_count] = 0;
            self.track(frame);
            return Ok(PhysAddr(frame));
        }

        for index in 0..self.range_count {
            let range = self.ranges[index];
            if range.next < range.end {
                let frame = range.next;
                let next = frame.checked_add(PAGE_SIZE).ok_or(AllocError::OutOfMemory)?;
                if next > range.end {
                    return Err(AllocError::InvalidFrame);
                }
                self.track(frame);
                self.ranges[index].next = next;
                return Ok(PhysAddr(frame));
            }
        }
        Err(AllocError::OutOfMemory)
    }

    pub fn release(&mut self, frame: PhysAddr) -> Result<(), AllocError> {
        if frame.0 % PAGE_SIZE != 0 {
            return Err(AllocError::InvalidFrame);
        }
        let belongs_to_usable_region = self.ranges[..self.range_count]
            .iter()
            .any(|range| frame.0 >= range.start && frame.0 < range.end);
        if !belongs_to_usable_region {
            return Err(AllocError::InvalidFrame);
        }
        let index = self.allocated[..self.allocated_count]
            .iter()
            .position(|&allocated| allocated == frame.0)
            .ok_or(AllocError::FrameNotAllocated)?;
        if self.released_count == MAX_TRACKED_FRAMES {
            return Err(AllocError::FreeListFull);
        }

        self.allocated_count -= 1;
        self.allocated[index] = self.allocated[self.allocated_count];
        self.allocated[self.allocated_count] = 0;

        self.released[self.released_count] = frame.0;
        self.released_count += 1;
        Ok(())
    }

    pub const fn region_count(&self) -> usize {
        self.range_count
    }

    pub const fn allocated_count(&self) -> usize {
        self.allocated_count
    }

    pub const fn released_count(&self) -> usize {
        self.released_count
    }

    fn track(&mut self, frame: u64) {
        self.allocated[self.allocated_count] = frame;
        self.allocated_count += 1;
    }
}

impl<const MAX_REGIONS: usize, const MAX_TRACKED_FRAMES: usize> Default
    for FrameAllocator<MAX_REGIONS, MAX_TRACKED_FRAMES>
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;
    use std::vec::Vec;

    fn descriptor(memory_type: u32, base: u64, pages: u64) -> Vec<u8> {
        let mut bytes = vec![0u8; 40];
        bytes[0..4].copy_from_slice(&memory_type.to_le_bytes());
        bytes[8..16].copy_from_slice(&base.to_le_bytes());
        bytes[24..32].copy_from_slice(&pages.to_le_bytes());
        bytes
    }

    fn test_map() -> Vec<u8> {
        let mut bytes = descriptor(7, 0x10_0000, 3);
        bytes.extend_from_slice(&descriptor(0, 0x20_0000, 3));
        bytes.extend_from_slice(&descriptor(9, 0x30_0000, 3));
        bytes
    }

    #[test]
    fn allocates_only_conventional_frames_and_reuses_released_frames() {
        let bytes = test_map();
        let map = MemoryMapView::from_bytes(&bytes, 40, 1).unwrap();
        let mut allocator = FrameAllocator::<4, 8>::new();
        allocator.initialize(&map).unwrap();

        assert_eq!(allocator.region_count(), 1);
        let a = allocator.allocate().unwrap();
        let b = allocator.allocate().unwrap();
        let c = allocator.allocate().unwrap();
        assert_eq!(a, PhysAddr(0x10_0000));
        assert_eq!(b, PhysAddr(0x10_1000));
        assert_eq!(c, PhysAddr(0x10_2000));
        assert_eq!(allocator.allocate(), Err(AllocError::OutOfMemory));

        allocator.release(b).unwrap();
        assert_eq!(allocator.allocate().unwrap(), b);
        assert_eq!(allocator.allocated_count(), 3);
        assert_eq!(allocator.released_count(), 0);
    }

    #[test]
    fn rejects_reserved_frames_unaligned_frames_and_double_release() {
        let bytes = test_map();
        let map = MemoryMapView::from_bytes(&bytes, 40, 1).unwrap();
        let mut allocator = FrameAllocator::<4, 8>::new();
        allocator.initialize(&map).unwrap();

        assert_eq!(
            allocator.release(PhysAddr(0x20_0000)),
            Err(AllocError::InvalidFrame)
        );
        assert_eq!(
            allocator.release(PhysAddr(0x10_0001)),
            Err(AllocError::InvalidFrame)
        );

        let frame = allocator.allocate().unwrap();
        allocator.release(frame).unwrap();
        assert_eq!(
            allocator.release(frame),
            Err(AllocError::FrameNotAllocated)
        );
    }

    #[test]
    fn allocation_tracking_exhaustion_does_not_consume_a_frame() {
        let bytes = descriptor(7, 0x40_0000, 2);
        let map = MemoryMapView::from_bytes(&bytes, 40, 1).unwrap();
        let mut allocator = FrameAllocator::<1, 1>::new();
        allocator.initialize(&map).unwrap();

        let first = allocator.allocate().unwrap();
        assert_eq!(
            allocator.allocate(),
            Err(AllocError::AllocationTrackingFull)
        );
        allocator.release(first).unwrap();
        assert_eq!(allocator.allocate().unwrap(), first);
    }

    #[test]
    fn rejects_insufficient_region_metadata_capacity() {
        let mut bytes = descriptor(7, 0x50_0000, 1);
        bytes.extend_from_slice(&descriptor(7, 0x60_0000, 1));
        let map = MemoryMapView::from_bytes(&bytes, 40, 1).unwrap();
        let mut allocator = FrameAllocator::<1, 4>::new();
        assert_eq!(
            allocator.initialize(&map),
            Err(AllocError::RegionCapacityExceeded)
        );
    }
}
