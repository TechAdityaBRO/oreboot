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

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
