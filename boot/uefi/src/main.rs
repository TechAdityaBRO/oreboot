#![no_std]
#![no_main]
#![deny(unsafe_op_in_unsafe_fn)]

//! UEFI entry and first kernel handoff. The kernel is linked into this EFI
//! image for the first vertical slice; a separate kernel image loader follows.

use core::panic::PanicInfo;
use oreboot_kernel::{kernel_entry, BootInfo};

type EfiStatus = usize;
type EfiHandle = *mut core::ffi::c_void;

const EFI_SUCCESS: EfiStatus = 0;
const EFI_INVALID_PARAMETER: EfiStatus = 2;
const EFI_BUFFER_TOO_SMALL: EfiStatus = 5;
const MEMORY_MAP_BYTES: usize = 64 * 1024;

#[repr(C)]
struct EfiTableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

type GetMemoryMap = unsafe extern "efiapi" fn(
    *mut usize, *mut u8, *mut usize, *mut usize, *mut u32,
) -> EfiStatus;
type ExitBootServices = unsafe extern "efiapi" fn(EfiHandle, usize) -> EfiStatus;

#[repr(C)]
struct EfiBootServices {
    header: EfiTableHeader,
    before_memory_map: [usize; 4],
    get_memory_map: GetMemoryMap,
    before_exit: [usize; 21],
    exit_boot_services: ExitBootServices,
}

#[repr(C)]
struct EfiSystemTable {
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

// Static, 8-byte-aligned storage avoids allocation while obtaining the map.
static mut MEMORY_MAP: [u64; MEMORY_MAP_BYTES / 8] = [0; MEMORY_MAP_BYTES / 8];

#[no_mangle]
pub extern "efiapi" fn efi_main(image: EfiHandle, system_table: *mut EfiSystemTable) -> EfiStatus {
    if system_table.is_null() {
        return EFI_INVALID_PARAMETER;
    }

    // Firmware guarantees a valid system table at the UEFI entry point.
    let services = unsafe { (*system_table).boot_services };
    if services.is_null() {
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
            return if status == EFI_BUFFER_TOO_SMALL { status } else { status };
        }

        let boot_info = BootInfo {
            magic: BootInfo::MAGIC,
            version: BootInfo::VERSION,
            memory_map: map_ptr,
            memory_map_size: map_size,
            descriptor_size,
            descriptor_version,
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
