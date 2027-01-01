#![no_std]
#![no_main]
#![deny(unsafe_op_in_unsafe_fn)]

//! UEFI entry: discover GOP, preserve framebuffer metadata, then hand off.

use core::panic::PanicInfo;
use oreboot_kernel::{kernel_entry, BootInfo};

type EfiStatus = usize;
type EfiHandle = *mut core::ffi::c_void;

const EFI_SUCCESS: EfiStatus = 0;
const EFI_INVALID_PARAMETER: EfiStatus = 2;
const MEMORY_MAP_BYTES: usize = 64 * 1024;

#[repr(C)]
struct EfiTableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct EfiGuid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const GOP_GUID: EfiGuid = EfiGuid {
    data1: 0x9042_a9de,
    data2: 0x23dc,
    data3: 0x4a38,
    data4: [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],
};

type GetMemoryMap = unsafe extern "efiapi" fn(
    *mut usize, *mut u8, *mut usize, *mut usize, *mut u32,
) -> EfiStatus;
type ExitBootServices = unsafe extern "efiapi" fn(EfiHandle, usize) -> EfiStatus;
type LocateProtocol = unsafe extern "efiapi" fn(
    *const EfiGuid,
    *mut core::ffi::c_void,
    *mut *mut core::ffi::c_void,
) -> EfiStatus;

#[repr(C)]
struct EfiBootServices {
    header: EfiTableHeader,
    before_memory_map: [usize; 4],
    get_memory_map: GetMemoryMap,
    before_exit: [usize; 21],
    exit_boot_services: ExitBootServices,
    before_locate_protocol: [usize; 10],
    locate_protocol: LocateProtocol,
}

#[repr(C)]
struct EfiGraphicsOutputProtocol {
    query_mode: usize,
    set_mode: usize,
    blt: usize,
    mode: *mut EfiGraphicsOutputProtocolMode,
}

#[repr(C)]
struct EfiGraphicsOutputProtocolMode {
    max_mode: u32,
    mode: u32,
    info: *mut EfiGraphicsOutputModeInformation,
    size_of_info: usize,
    framebuffer_base: u64,
    framebuffer_size: usize,
}

#[repr(C)]
struct EfiGraphicsOutputModeInformation {
    version: u32,
    horizontal_resolution: u32,
    vertical_resolution: u32,
    pixel_format: u32,
    pixel_information: [u32; 4],
    pixels_per_scan_line: u32,
}

#[repr(C)]
pub struct EfiSystemTable {
    header: EfiTableHeader,
    firmware_vendor: *mut u16,
    firmware_revision: u32,
    console_in_handle: EfiHandle,
    console_in: *mut core::ffi::c_void,
    console_out_handle: EfiHandle,
    console_out: *mut core::ffi::c_void,
    standard_error_handle: EfiHandle,
    standard_error: *mut core::ffi::c_void,
    runtime_services: *mut core::ffi::c_void,
    boot_services: *mut EfiBootServices,
    number_of_table_entries: usize,
    configuration_table: *mut core::ffi::c_void,
}

// Static, aligned storage avoids allocation while obtaining the memory map.
static mut MEMORY_MAP: [u64; MEMORY_MAP_BYTES / 8] = [0; MEMORY_MAP_BYTES / 8];

#[no_mangle]
pub extern "efiapi" fn efi_main(image: EfiHandle, system_table: *mut EfiSystemTable) -> EfiStatus {
    if system_table.is_null() {
        return EFI_INVALID_PARAMETER;
    }

    // SAFETY: firmware supplies a valid system table at the UEFI entry point.
    let services = unsafe { (*system_table).boot_services };
    if services.is_null() {
        return EFI_INVALID_PARAMETER;
    }

    let mut gop_raw: *mut core::ffi::c_void = core::ptr::null_mut();
    let locate_status = unsafe {
        ((*services).locate_protocol)(&GOP_GUID, core::ptr::null_mut(), &mut gop_raw)
    };
    if locate_status != EFI_SUCCESS || gop_raw.is_null() {
        return if locate_status == EFI_SUCCESS {
            EFI_INVALID_PARAMETER
        } else {
            locate_status
        };
    }

    // SAFETY: LocateProtocol returned an interface for the GOP GUID.
    let gop = unsafe { &*(gop_raw.cast::<EfiGraphicsOutputProtocol>()) };
    if gop.mode.is_null() {
        return EFI_INVALID_PARAMETER;
    }
    // SAFETY: GOP's current mode pointer is valid while boot services remain active.
    let mode = unsafe { &*gop.mode };
    if mode.info.is_null()
        || mode.size_of_info < core::mem::size_of::<EfiGraphicsOutputModeInformation>()
        || mode.framebuffer_base == 0
        || mode.framebuffer_size == 0
    {
        return EFI_INVALID_PARAMETER;
    }
    // SAFETY: GOP's mode information pointer is valid while boot services remain active.
    let graphics = unsafe { &*mode.info };
    if graphics.horizontal_resolution == 0
        || graphics.vertical_resolution == 0
        || graphics.pixels_per_scan_line < graphics.horizontal_resolution
    {
        return EFI_INVALID_PARAMETER;
    }

    // Render a bounded graphical splash while UEFI still owns the GOP buffer.
    // The splash is best-effort: unsupported GOP formats (for example
    // PixelBltOnly) must never prevent an otherwise valid kernel boot.
    let _ = unsafe { render_boot_splash(mode.framebuffer_base, mode.framebuffer_size,
        graphics.horizontal_resolution, graphics.vertical_resolution,
        graphics.pixels_per_scan_line, graphics.pixel_format, graphics.pixel_information) };

    let mut map_size = MEMORY_MAP_BYTES;
    let mut map_key = 0usize;
    let mut descriptor_size = 0usize;
    let mut descriptor_version = 0u32;

    // ExitBootServices can invalidate the map key. Refresh and retry once.
    for _ in 0..2 {
        let map_ptr = core::ptr::addr_of_mut!(MEMORY_MAP).cast::<u8>();
        let status = unsafe {
            ((*services).get_memory_map)(
                &mut map_size,
                map_ptr,
                &mut map_key,
                &mut descriptor_size,
                &mut descriptor_version,
            )
        };
        if status != EFI_SUCCESS {
            return status;
        }

        let boot_info = BootInfo {
            magic: BootInfo::MAGIC,
            version: BootInfo::VERSION,
            memory_map: map_ptr,
            memory_map_size: map_size,
            descriptor_size,
            descriptor_version,
            framebuffer_base: mode.framebuffer_base,
            framebuffer_size: mode.framebuffer_size,
            horizontal_resolution: graphics.horizontal_resolution,
            vertical_resolution: graphics.vertical_resolution,
            pixels_per_scan_line: graphics.pixels_per_scan_line,
            pixel_format: graphics.pixel_format,
            pixel_information: graphics.pixel_information,
        };

        let exit = unsafe { ((*services).exit_boot_services)(image, map_key) };
        if exit == EFI_SUCCESS {
            // No UEFI boot-service calls are permitted beyond this point.
            kernel_entry(&boot_info);
        }
        if exit != EFI_INVALID_PARAMETER {
            return exit;
        }
        map_size = MEMORY_MAP_BYTES;
    }

    EFI_INVALID_PARAMETER
}


/// Draws a simple boot screen through UEFI GOP before ExitBootServices.
/// This never hands the physical framebuffer to the kernel as a mapped pointer.
unsafe fn render_boot_splash(
    base: u64, size: usize, width: u32, height: u32, stride: u32,
    pixel_format: u32, masks: [u32; 4],
) -> bool {
    if base == 0 || width == 0 || height == 0 || stride < width || pixel_format > 2 {
        return false;
    }
    let Some(required) = (stride as usize).checked_mul(height as usize).and_then(|p| p.checked_mul(4)) else {
        return false;
    };
    if required > size || base.checked_add(required as u64).is_none() {
        return false;
    }
    if pixel_format == 2 {
        let rgb = masks[0] | masks[1] | masks[2];
        if rgb == 0 || (masks[0] & masks[1]) != 0
            || (masks[0] & masks[2]) != 0 || (masks[1] & masks[2]) != 0 {
            return false;
        }
    }
    let framebuffer = base as *mut u32;
    let w = width as usize;
    let h = height as usize;
    let s = stride as usize;
    let pack = |r: u8, g: u8, b: u8| -> u32 {
        match pixel_format {
            0 => (r as u32) | ((g as u32) << 8) | ((b as u32) << 16),
            1 => (b as u32) | ((g as u32) << 8) | ((r as u32) << 16),
            2 => {
                fn component(v: u8, mask: u32) -> u32 {
                    if mask == 0 { return 0; }
                    let shift = mask.trailing_zeros();
                    let max = mask >> shift;
                    ((((v as u64 * max as u64 + 127) / 255) as u32) << shift) & mask
                }
                component(r, masks[0]) | component(g, masks[1]) | component(b, masks[2])
            }
            _ => return 0,
        }
    };
    let background = pack(10, 18, 32);
    let panel = pack(24, 39, 61);
    let accent = pack(78, 145, 255);
    let light = pack(235, 242, 252);
    let panel_w = w.min(640);
    let panel_h = h.min(360);
    let left = (w - panel_w) / 2;
    let top = (h - panel_h) / 2;
    for y in 0..h {
        for x in 0..w {
            let mut color = background;
            if x >= left && x < left + panel_w && y >= top && y < top + panel_h {
                color = if y < top + 5 { accent } else { panel };
                let dx = x.abs_diff(left + panel_w / 2);
                let dy = y.abs_diff(top + panel_h / 2);
                if dx < 34 && dy < 34 && (dx < 9 || dy < 9 || dx.abs_diff(dy) < 5) {
                    color = light;
                }
                if y >= top + panel_h.saturating_sub(38)
                    && y < top + panel_h.saturating_sub(30)
                    && x > left + 42 && x < left + panel_w.saturating_sub(42) {
                    color = accent;
                }
            }
            // SAFETY: dimensions and byte extent were checked; UEFI GOP owns
            // this writable framebuffer until ExitBootServices completes.
            unsafe { core::ptr::write_volatile(framebuffer.add(y * s + x), color); }
        }
    }
    true
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
