//! Safe, allocation-free software drawing into caller-owned pixel memory.
//!
//! Pixels use opaque 0xAARRGGBB values. This surface is suitable for host tests
//! and future display-service buffers; it does not map or access physical memory.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurfaceError {
    InvalidDimensions,
    InvalidStride,
    BufferTooSmall,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub struct Surface<'a> {
    pixels: &'a mut [u32],
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> Surface<'a> {
    /// Creates a surface after validating geometry and the entire backing slice.
    pub fn new(
        pixels: &'a mut [u32],
        width: usize,
        height: usize,
        stride: usize,
    ) -> Result<Self, SurfaceError> {
        if width == 0 || height == 0 {
            return Err(SurfaceError::InvalidDimensions);
        }
        if stride < width {
            return Err(SurfaceError::InvalidStride);
        }
        let required = stride
            .checked_mul(height)
            .ok_or(SurfaceError::BufferTooSmall)?;
        if pixels.len() < required {
            return Err(SurfaceError::BufferTooSmall);
        }
        Ok(Self {
            pixels,
            width,
            height,
            stride,
        })
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }

    pub const fn stride(&self) -> usize {
        self.stride
    }

    /// Clears visible pixels while leaving row padding untouched.
    pub fn clear(&mut self, color: u32) {
        for y in 0..self.height {
            let start = y * self.stride;
            self.pixels[start..start + self.width].fill(color);
        }
    }

    /// Fills the visible intersection of a rectangle; out-of-bounds areas clip.
    pub fn fill_rect(&mut self, rect: Rect, color: u32) {
        if rect.width == 0 || rect.height == 0 {
            return;
        }

        // i64 arithmetic safely accommodates every i32 origin plus u32 extent.
        let left = (rect.x as i64).max(0).min(self.width as i64) as usize;
        let top = (rect.y as i64).max(0).min(self.height as i64) as usize;
        let right = ((rect.x as i64) + (rect.width as i64))
            .max(0)
            .min(self.width as i64) as usize;
        let bottom = ((rect.y as i64) + (rect.height as i64))
            .max(0)
            .min(self.height as i64) as usize;

        if left >= right || top >= bottom {
            return;
        }
        for y in top..bottom {
            let row = y * self.stride;
            self.pixels[row + left..row + right].fill(color);
        }
    }

    pub fn pixel(&self, x: usize, y: usize) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.pixels[y * self.stride + x])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clears_visible_pixels_without_touching_stride_padding() {
        let mut pixels = [0xDEAD_BEEFu32; 12];
        {
            let mut surface = Surface::new(&mut pixels, 3, 2, 4).unwrap();
            surface.clear(0xFF11_2233);
            assert_eq!(surface.pixel(0, 0), Some(0xFF11_2233));
            assert_eq!(surface.pixel(2, 1), Some(0xFF11_2233));
        }
        assert_eq!(pixels[3], 0xDEAD_BEEF);
        assert_eq!(pixels[7], 0xDEAD_BEEF);
    }

    #[test]
    fn clips_rectangles_at_all_edges() {
        let mut pixels = [0u32; 16];
        let mut surface = Surface::new(&mut pixels, 4, 4, 4).unwrap();
        surface.fill_rect(
            Rect {
                x: -2,
                y: -1,
                width: 4,
                height: 3,
            },
            7,
        );
        assert_eq!(surface.pixel(0, 0), Some(7));
        assert_eq!(surface.pixel(1, 1), Some(7));
        assert_eq!(surface.pixel(2, 1), Some(0));
        assert_eq!(surface.pixel(0, 2), Some(0));
    }

    #[test]
    fn extreme_coordinates_do_not_overflow() {
        let mut pixels = [0u32; 4];
        let mut surface = Surface::new(&mut pixels, 2, 2, 2).unwrap();
        surface.fill_rect(
            Rect {
                x: i32::MAX,
                y: i32::MIN,
                width: u32::MAX,
                height: u32::MAX,
            },
            9,
        );
        surface.fill_rect(
            Rect {
                x: i32::MIN,
                y: i32::MIN,
                width: 1,
                height: 1,
            },
            8,
        );
        assert_eq!(surface.pixel(0, 0), Some(0));
    }

    #[test]
    fn rejects_invalid_geometry_and_short_storage() {
        let mut pixels = [0u32; 3];
        assert_eq!(
            Surface::new(&mut pixels, 0, 1, 1).err(),
            Some(SurfaceError::InvalidDimensions)
        );
        assert_eq!(
            Surface::new(&mut pixels, 2, 1, 1).err(),
            Some(SurfaceError::InvalidStride)
        );
        assert_eq!(
            Surface::new(&mut pixels, 2, 2, 2).err(),
            Some(SurfaceError::BufferTooSmall)
        );
    }

    #[test]
    fn empty_rectangles_are_no_ops() {
        let mut pixels = [0u32; 4];
        let mut surface = Surface::new(&mut pixels, 2, 2, 2).unwrap();
        surface.fill_rect(
            Rect {
                x: 0,
                y: 0,
                width: 0,
                height: 2,
            },
            1,
        );
        assert_eq!(surface.pixel(0, 0), Some(0));
    }
}
