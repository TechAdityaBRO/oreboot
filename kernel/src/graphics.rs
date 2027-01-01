//! Validated metadata for the UEFI Graphics Output Protocol framebuffer.
//!
//! This stage records the firmware framebuffer but does not write to it. The
//! kernel must establish an explicit mapping and cache policy before rendering.
//! Host-side software rendering uses the safe caller-owned surface below.

pub mod framebuffer;
pub mod surface;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FramebufferError {
    MissingFramebuffer,
    InvalidDimensions,
    InvalidStride,
    UnsupportedPixelFormat,
    SizeOverflow,
    FramebufferTooSmall,
}

pub fn validate(
    base: u64,
    size: usize,
    width: u32,
    height: u32,
    stride: u32,
    pixel_format: u32,
    pixel_information: [u32; 4],
) -> Result<(), FramebufferError> {
    if base == 0 || size == 0 {
        return Err(FramebufferError::MissingFramebuffer);
    }
    if width == 0 || height == 0 {
        return Err(FramebufferError::InvalidDimensions);
    }
    if stride < width {
        return Err(FramebufferError::InvalidStride);
    }
    // RGB, BGR and bitmask formats expose a linear framebuffer. BLT-only does not.
    if pixel_format > 2 {
        return Err(FramebufferError::UnsupportedPixelFormat);
    }
    if pixel_format == 2 {
        let rgb = pixel_information[0] | pixel_information[1] | pixel_information[2];
        if rgb == 0
            || (pixel_information[0] & pixel_information[1]) != 0
            || (pixel_information[0] & pixel_information[2]) != 0
            || (pixel_information[1] & pixel_information[2]) != 0
        {
            return Err(FramebufferError::UnsupportedPixelFormat);
        }
    }
    let required = (stride as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(FramebufferError::SizeOverflow)?;
    if size < required {
        return Err(FramebufferError::FramebufferTooSmall);
    }
    base.checked_add(size as u64)
        .ok_or(FramebufferError::SizeOverflow)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_bgr_framebuffer() {
        assert_eq!(
            validate(0x8000_0000, 8 * 1024 * 1024, 1280, 720, 1280, 1, [0; 4]),
            Ok(())
        );
    }

    #[test]
    fn rejects_missing_or_invalid_geometry() {
        assert_eq!(
            validate(0, 4096, 1, 1, 1, 0, [0; 4]),
            Err(FramebufferError::MissingFramebuffer)
        );
        assert_eq!(
            validate(0x1000, 4096, 0, 1, 1, 0, [0; 4]),
            Err(FramebufferError::InvalidDimensions)
        );
        assert_eq!(
            validate(0x1000, 4096, 10, 10, 9, 0, [0; 4]),
            Err(FramebufferError::InvalidStride)
        );
    }

    #[test]
    fn rejects_blt_only_and_short_buffers() {
        assert_eq!(
            validate(0x1000, 4096, 10, 10, 10, 3, [0; 4]),
            Err(FramebufferError::UnsupportedPixelFormat)
        );
        assert_eq!(
            validate(0x1000, 100, 10, 10, 10, 0, [0; 4]),
            Err(FramebufferError::FramebufferTooSmall)
        );
    }

    #[test]
    fn accepts_non_overlapping_bitmasks() {
        assert_eq!(
            validate(0x1000, 4096, 8, 8, 8, 2, [0x000f, 0x00f0, 0x0f00, 0]),
            Ok(())
        );
    }

    #[test]
    fn rejects_overlapping_bitmasks() {
        assert_eq!(
            validate(0x1000, 4096, 8, 8, 8, 2, [0x00ff, 0x0ff0, 0xff00, 0]),
            Err(FramebufferError::UnsupportedPixelFormat)
        );
    }

    #[test]
    fn rejects_address_overflow() {
        assert_eq!(
            validate(u64::MAX - 8, 4096, 4, 4, 4, 0, [0; 4]),
            Err(FramebufferError::SizeOverflow)
        );
    }
}
