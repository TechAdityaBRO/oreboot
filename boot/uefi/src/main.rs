#![no_std]
#![no_main]
#![deny(unsafe_op_in_unsafe_fn)]

//! Minimal x86_64 UEFI application entry point.
//!
//! This is a firmware-entry smoke test. It does not yet load or enter the
//! Oreboot kernel. Keep these ABI definitions local and deliberately small.

use core::panic::PanicInfo;
use core::ptr;

type EfiStatus = usize;
type EfiHandle = *mut core::ffi::c_void;

const EFI_SUCCESS: EfiStatus = 0;
const EFI_INVALID_PARAMETER: EfiStatus = 2;

#[repr(C)]
struct EfiTableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

#[repr(C)]
struct SimpleTextOutputProtocol {
    reset: Option<unsafe extern "efiapi" fn(*mut Self, bool) -> EfiStatus>,
    output_string:
        Option<unsafe extern "efiapi" fn(*mut Self, *const u16) -> EfiStatus>,
    test_string: Option<unsafe extern "efiapi" fn(*mut Self, *const u16) -> EfiStatus>,
    query_mode:
        Option<unsafe extern "efiapi" fn(*mut Self, usize, *mut usize, *mut usize) -> EfiStatus>,
    set_mode: Option<unsafe extern "efiapi" fn(*mut Self, usize) -> EfiStatus>,
    set_attribute: Option<unsafe extern "efiapi" fn(*mut Self, usize) -> EfiStatus>,
    clear_screen: Option<unsafe extern "efiapi" fn(*mut Self) -> EfiStatus>,
    set_cursor_position:
        Option<unsafe extern "efiapi" fn(*mut Self, usize, usize) -> EfiStatus>,
    enable_cursor: Option<unsafe extern "efiapi" fn(*mut Self, bool) -> EfiStatus>,
    mode: *mut core::ffi::c_void,
}

#[repr(C)]
struct EfiSystemTable {
    header: EfiTableHeader,
    firmware_vendor: *mut u16,
    firmware_revision: u32,
    console_in_handle: EfiHandle,
    console_in: *mut core::ffi::c_void,
    console_out_handle: EfiHandle,
    console_out: *mut SimpleTextOutputProtocol,
    standard_error_handle: EfiHandle,
    standard_error: *mut SimpleTextOutputProtocol,
    runtime_services: *mut core::ffi::c_void,
    boot_services: *mut core::ffi::c_void,
    number_of_table_entries: usize,
    configuration_table: *mut core::ffi::c_void,
}

#[no_mangle]
pub extern "efiapi" fn efi_main(
    _image_handle: EfiHandle,
    system_table: *mut EfiSystemTable,
) -> EfiStatus {
    if system_table.is_null() {
        return EFI_INVALID_PARAMETER;
    }

    // UEFI supplies a valid system table and console protocol to the entry point.
    let console = unsafe { (*system_table).console_out };
    if console.is_null() {
        return EFI_INVALID_PARAMETER;
    }

    let Some(output_string) = (unsafe { (*console).output_string }) else {
        return EFI_INVALID_PARAMETER;
    };

    const BANNER: [u16; 34] = [
        79, 114, 101, 98, 111, 111, 116, 32, 85, 69, 70, 73, 32, 101, 110, 116, 114, 121, 32,
        111, 107, 46, 32, 75, 101, 114, 110, 101, 108, 32, 110, 111, 116, 32, 0,
    ];

    unsafe { output_string(console, BANNER.as_ptr()) }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
