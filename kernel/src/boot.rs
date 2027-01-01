//! Oreboot-owned adapter for the versioned UEFI loader handoff.
//!
//! The firmware-facing loader remains the Rust UEFI application. This module
//! is the narrow boundary consumed by the kernel; it does not import or claim
//! to execute the separate LiberNT loader implementation.

use crate::{memory, BootInfo};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HandoffError {
    InvalidMetadata,
}

/// A boot handoff whose scalar metadata has passed kernel validation.
pub struct ValidatedBootHandoff<'a> {
    info: &'a BootInfo,
}

impl<'a> ValidatedBootHandoff<'a> {
    pub fn new(info: &'a BootInfo) -> Result<Self, HandoffError> {
        memory::validate_boot_info(info).map_err(|_| HandoffError::InvalidMetadata)?;
        Ok(Self { info })
    }

    pub const fn framebuffer(&self) -> (u64, usize, u32, u32, u32) {
        (
            self.info.framebuffer_base,
            self.info.framebuffer_size,
            self.info.horizontal_resolution,
            self.info.vertical_resolution,
            self.info.pixels_per_scan_line,
        )
    }

    /// Borrows the firmware memory map retained by the UEFI loader.
    ///
    /// # Safety
    /// The caller must ensure the loader-owned pointer remains readable for
    /// the returned view's lifetime. The current UEFI loader uses static storage.
    pub unsafe fn memory_map(&self) -> Result<memory::MemoryMapView<'a>, memory::MemoryMapError> {
        // SAFETY: forwarded from this method's documented caller contract.
        unsafe { memory::MemoryMapView::from_boot_info(self.info) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_wrong_magic_and_version_before_borrowing_firmware_memory() {
        let info = BootInfo {
            magic: 0,
            version: BootInfo::VERSION,
            memory_map: core::ptr::null(),
            memory_map_size: 0,
            descriptor_size: 0,
            descriptor_version: 0,
            framebuffer_base: 0,
            framebuffer_size: 0,
            horizontal_resolution: 0,
            vertical_resolution: 0,
            pixels_per_scan_line: 0,
            pixel_format: 0,
            pixel_information: [0; 4],
        };
        assert_eq!(ValidatedBootHandoff::new(&info).err(), Some(HandoffError::InvalidMetadata));
    }
}
