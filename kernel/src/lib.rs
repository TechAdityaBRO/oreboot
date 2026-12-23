#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! Early x86_64 kernel foundation.

#[cfg(test)]
extern crate std;

pub mod arch;
pub mod driver;
pub mod fs;
pub mod memory;
pub mod process;
pub mod syscall;

/// Kernel version exposed to early diagnostics and boot code.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const fn version() -> &'static str {
    VERSION
}

/// Stable firmware-independent data passed at the UEFI handoff.
#[repr(C)]
pub struct BootInfo {
    pub magic: u64,
    pub version: u32,
    pub memory_map: *const u8,
    pub memory_map_size: usize,
    pub descriptor_size: usize,
    pub descriptor_version: u32,
}

impl BootInfo {
    pub const MAGIC: u64 = 0x4F52_4542_4F4F_5431; // "OREBOOT1"
    pub const VERSION: u32 = 1;
}

/// First instruction-level kernel entry after UEFI boot services are gone.
pub fn kernel_entry(info: &BootInfo) -> ! {
    if memory::validate_boot_info(info).is_err() {
        debugcon("OREBOOT: invalid boot information\n");
        halt_forever();
    }

    // SAFETY: the UEFI entry keeps the memory map in static storage across
    // ExitBootServices and passes its exact size and descriptor metadata.
    let memory_map = unsafe { memory::MemoryMapView::from_boot_info(info) };
    match memory_map {
        Ok(map) => {
            debugcon("OREBOOT: kernel handoff OK\n");
            debugcon("OREBOOT: memory map validated\n");
            let _descriptor_count = map.descriptor_count();
        }
        Err(_) => {
            debugcon("OREBOOT: invalid memory map\n");
            halt_forever();
        }
    }

    // This milestone validates and classifies firmware memory only. Physical
    // allocation and page-table activation are introduced in later stages.
    halt_forever()
}

fn halt_forever() -> ! {
    loop {
        // SAFETY: terminal failure/idle path of the early x86_64 kernel.
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)); }
    }
}

fn debugcon(message: &str) {
    for byte in message.bytes() {
        // QEMU debugcon uses I/O port 0xE9 when configured by the test runner.
        // SAFETY: writing a byte to the conventional debug console port.
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") 0xE9u16,
                in("al") byte,
                options(nomem, nostack, preserves_flags),
            );
        }
    }
}
