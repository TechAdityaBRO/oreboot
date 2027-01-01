//! Validated, firmware-independent framebuffer contract.
//!
//! This describes a linear GOP framebuffer and converts opaque ARGB colors to
//! the firmware's native pixel layout. It deliberately does not dereference
//! the physical address: page-table ownership and cache attributes must be
//! established by the kernel before a display driver can map or write it.

use super::{validate, FramebufferError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PixelLayout {
    RedGreenBlue,
    BlueGreenRed,
    BitMask { red: u32, green: u32, blue: u32 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FramebufferInfo {
    pub physical_base: u64,
    pub byte_len: usize,
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub layout: PixelLayout,
}

impl FramebufferInfo {
    pub fn new(
        physical_base: u64,
        byte_len: usize,
        width: u32,
        height: u32,
        stride: u32,
        pixel_format: u32,
        masks: [u32; 4],
    ) -> Result<Self, FramebufferError> {
        validate(physical_base, byte_len, width, height, stride, pixel_format, masks)?;
        let layout = match pixel_format {
            0 => PixelLayout::RedGreenBlue,
            1 => PixelLayout::BlueGreenRed,
            2 => {
                for mask in [masks[0], masks[1], masks[2]] {
                    if mask == 0 {
                        return Err(FramebufferError::UnsupportedPixelFormat);
                    }
                    let shifted = mask >> mask.trailing_zeros();
                    let contiguous = match shifted.checked_add(1) {
                        Some(next) => next & shifted == 0,
                        None => false,
                    };
                    if !contiguous {
                        return Err(FramebufferError::UnsupportedPixelFormat);
                    }
                }
                PixelLayout::BitMask { red: masks[0], green: masks[1], blue: masks[2] }
            }
            _ => return Err(FramebufferError::UnsupportedPixelFormat),
        };
        Ok(Self {
            physical_base,
            byte_len,
            width: width as usize,
            height: height as usize,
            stride: stride as usize,
            layout,
        })
    }

    /// Converts 0xAARRGGBB into the native 32-bit GOP pixel representation.
    /// The reserved/alpha byte is kept zero, as required by GOP pixel formats.
    pub fn encode_argb(self, argb: u32) -> u32 {
        let red = ((argb >> 16) & 0xff) as u8;
        let green = ((argb >> 8) & 0xff) as u8;
        let blue = (argb & 0xff) as u8;
        match self.layout {
            PixelLayout::RedGreenBlue => {
                red as u32 | ((green as u32) << 8) | ((blue as u32) << 16)
            }
            PixelLayout::BlueGreenRed => {
                blue as u32 | ((green as u32) << 8) | ((red as u32) << 16)
            }
            PixelLayout::BitMask { red: r, green: g, blue: b } => {
                scale_channel(red, r) | scale_channel(green, g) | scale_channel(blue, b)
            }
        }
    }

    /// Returns the byte offset for a visible pixel, excluding row padding.
    pub fn byte_offset(self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        y.checked_mul(self.stride)?
            .checked_add(x)?
            .checked_mul(4)
    }
}

/// A bounded writer over a framebuffer region that has already been mapped
/// into the caller's virtual address space.
///
/// Constructing this value does not create a page-table mapping. The caller
/// must first establish the mapping with the correct device-memory cache
/// attributes, then create a mutable slice covering at least
/// `stride * height` pixels. This type only performs checked pixel writes
/// through that already-valid slice.
pub struct FramebufferWriter<'a> {
    info: FramebufferInfo,
    pixels: &'a mut [u32],
}

impl<'a> FramebufferWriter<'a> {
    pub fn new(
        info: FramebufferInfo,
        pixels: &'a mut [u32],
    ) -> Result<Self, FramebufferError> {
        let required = info
            .stride
            .checked_mul(info.height)
            .ok_or(FramebufferError::SizeOverflow)?;
        if pixels.len() < required {
            return Err(FramebufferError::FramebufferTooSmall);
        }
        Ok(Self { info, pixels })
    }

    pub const fn info(&self) -> FramebufferInfo {
        self.info
    }

    /// Writes one visible pixel in the framebuffer's native GOP format.
    /// Returns false when the coordinates are outside the visible area.
    pub fn write_pixel(&mut self, x: usize, y: usize, argb: u32) -> bool {
        let Some(offset) = self.info.byte_offset(x, y) else {
            return false;
        };
        let Some(index) = offset.checked_div(4) else {
            return false;
        };
        let Some(pixel) = self.pixels.get_mut(index) else {
            return false;
        };
        // SAFETY: `pixel` is a valid, uniquely borrowed element of the
        // caller-provided mapped slice. The constructor checks the slice
        // length, and byte_offset rejects coordinates outside the visible area.
        // The caller is responsible for supplying a valid mapping and cache
        // attributes before constructing this writer.
        unsafe { core::ptr::write_volatile(pixel, self.info.encode_argb(argb)) };
        true
    }

    /// Clears visible pixels without modifying scan-line padding.
    pub fn clear(&mut self, argb: u32) {
        let encoded = self.info.encode_argb(argb);
        for y in 0..self.info.height {
            let start = y * self.info.stride;
            for pixel in &mut self.pixels[start..start + self.info.width] {
                // SAFETY: each element is within the validated mutable slice;
                // the caller guarantees that the slice refers to a valid mapping.
                unsafe { core::ptr::write_volatile(pixel, encoded) };
            }
        }
    }
}

fn scale_channel(value: u8, mask: u32) -> u32 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let maximum = mask >> shift;
    ((((value as u64 * maximum as u64 + 127) / 255) as u32) << shift) & mask
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(format: u32, masks: [u32; 4]) -> FramebufferInfo {
        FramebufferInfo::new(0x8000_0000, 8 * 1024 * 1024, 1280, 720, 1280, format, masks).unwrap()
    }

    #[test]
    fn encodes_rgb_and_bgr_layouts() {
        assert_eq!(info(0, [0; 4]).encode_argb(0xff12_3456), 0x0056_3412);
        assert_eq!(info(1, [0; 4]).encode_argb(0xff12_3456), 0x0012_3456);
    }

    #[test]
    fn encodes_bitmask_layout() {
        let fb = info(2, [0x0000_00ff, 0x0000_ff00, 0x00ff_0000, 0]);
        assert_eq!(fb.encode_argb(0xff12_3456), 0x0056_3412);
    }

    #[test]
    fn rejects_non_contiguous_bitmasks() {
        assert_eq!(
            FramebufferInfo::new(
                0x1000, 4096, 8, 8, 8, 2, [0b101, 0b11000, 0b1110_0000, 0]
            ),
            Err(FramebufferError::UnsupportedPixelFormat)
        );
    }

    #[test]
    fn computes_checked_visible_pixel_offsets() {
        let fb = info(0, [0; 4]);
        assert_eq!(fb.byte_offset(3, 2), Some((2 * 1280 + 3) * 4));
        assert_eq!(fb.byte_offset(1280, 0), None);
        assert_eq!(fb.byte_offset(0, 720), None);
    }
    #[test]
    fn writer_encodes_pixels_and_rejects_out_of_bounds_coordinates() {
        let info = FramebufferInfo::new(0x1000, 32, 3, 2, 4, 1, [0; 4]).unwrap();
        let mut pixels = [0xdead_beefu32; 8];
        let mut writer = FramebufferWriter::new(info, &mut pixels).unwrap();

        assert!(writer.write_pixel(2, 1, 0xff12_3456));
        assert!(!writer.write_pixel(3, 1, 0xffff_ffff));
        assert!(!writer.write_pixel(0, 2, 0xffff_ffff));
        assert_eq!(writer.pixels[6], 0x0012_3456);
        assert_eq!(writer.pixels[7], 0xdead_beef);
    }

    #[test]
    fn writer_clear_preserves_scanline_padding() {
        let info = FramebufferInfo::new(0x1000, 32, 3, 2, 4, 0, [0; 4]).unwrap();
        let mut pixels = [0xdead_beefu32; 8];
        let mut writer = FramebufferWriter::new(info, &mut pixels).unwrap();

        writer.clear(0xff11_2233);
        assert_eq!(&writer.pixels[0..3], &[0x0033_2211; 3]);
        assert_eq!(writer.pixels[3], 0xdead_beef);
        assert_eq!(&writer.pixels[4..7], &[0x0033_2211; 3]);
        assert_eq!(writer.pixels[7], 0xdead_beef);
    }

    #[test]
    fn writer_rejects_a_short_mapped_slice() {
        let info = FramebufferInfo::new(0x1000, 32, 3, 2, 4, 0, [0; 4]).unwrap();
        let mut pixels = [0u32; 7];
        assert!(matches!(
            FramebufferWriter::new(info, &mut pixels),
            Err(FramebufferError::FramebufferTooSmall)
        ));
    }

}
