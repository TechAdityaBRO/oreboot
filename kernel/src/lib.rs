#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! Early x86_64 kernel foundation.

#[cfg(test)]
extern crate std;

pub mod arch;
pub mod boot;
pub mod driver;
pub mod fs;
pub mod graphics;
pub mod memory;
pub mod process;
pub mod service;
pub mod syscall;

/// Kernel version exposed to early diagnostics and boot code.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const fn version() -> &'static str {
    VERSION
}

const PMM_MAX_REGIONS: usize = 256;
const PMM_MAX_TRACKED_FRAMES: usize = 1024;

// The early kernel is single-core; SMP synchronization is a later milestone.
static mut FRAME_ALLOCATOR: memory::manager::EarlyMemoryManager<
    PMM_MAX_REGIONS,
    PMM_MAX_TRACKED_FRAMES,
> = memory::manager::EarlyMemoryManager::new();

/// Firmware-independent data passed at the UEFI handoff.
#[repr(C)]
pub struct BootInfo {
    pub magic: u64,
    pub version: u32,
    pub memory_map: *const u8,
    pub memory_map_size: usize,
    pub descriptor_size: usize,
    pub descriptor_version: u32,
    pub framebuffer_base: u64,
    pub framebuffer_size: usize,
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub pixels_per_scan_line: u32,
    /// UEFI GOP PixelFormat: RGB=0, BGR=1, bitmask=2, BLT-only=3.
    pub pixel_format: u32,
    pub pixel_information: [u32; 4],
}

impl BootInfo {
    pub const MAGIC: u64 = 0x4F52_4542_4F4F_5431; // "OREBOOT1"
    pub const VERSION: u32 = 2;
}

/// First kernel entry after UEFI boot services are gone.
pub fn kernel_entry(info: &BootInfo) -> ! {
    let serial = arch::x86_64::SerialPort::com1();
    let serial_ready = serial.initialize();
    diagnostic(&serial, serial_ready, "OREBOOT: kernel entry\n");
    let cpu = arch::x86_64::hal::CpuIdentity::discover();
    diagnostic(&serial, serial_ready, "OREBOOT: x86 HAL CPUID vendor=");
    diagnostic(&serial, serial_ready, cpu.vendor_str());
    diagnostic(&serial, serial_ready, "\n");
    diagnostic(&serial, serial_ready, if cpu.apic { "OREBOOT: local APIC capability detected\n" } else { "OREBOOT: local APIC capability unavailable\n" });
    // Exception entry and IDT loading use privileged instructions and are
    // available only in the bare-metal build, never in host-side unit tests.
    #[cfg(any(target_os = "none", target_os = "uefi"))]
    {
        // SAFETY: kernel_entry runs at CPL0, before any code enables interrupts.
        if unsafe { arch::x86_64::idt::install_exception_handlers() }.is_err() {
            diagnostic(&serial, serial_ready, "OREBOOT: exception IDT installation failed\n");
            halt_forever();
        }
        diagnostic(&serial, serial_ready, "OREBOOT: exception IDT installed\n");
    }
    let handoff = match boot::ValidatedBootHandoff::new(info) {
        Ok(handoff) => handoff,
        Err(_) => {
            diagnostic(&serial, serial_ready, "OREBOOT: invalid boot handoff\n");
            halt_forever();
        }
    };
    // SAFETY: UEFI keeps the map in static storage across ExitBootServices.
    let memory_map = unsafe { handoff.memory_map() };
    match memory_map {
        Ok(map) => {
            diagnostic(&serial, serial_ready, "OREBOOT: kernel handoff OK\n");
            diagnostic(&serial, serial_ready, "OREBOOT: memory map validated\n");
            diagnostic_number(&serial, serial_ready, "OREBOOT: memory-map descriptors=", map.descriptor_count());
            let mut conventional_regions = 0usize;
            for index in 0..map.descriptor_count() {
                if let Some(region) = map.region(index) {
                    if region.kind == memory::RegionKind::Usable {
                        conventional_regions += 1;
                    }
                }
            }
            diagnostic_number(&serial, serial_ready, "OREBOOT: conventional regions=", conventional_regions);

            diagnostic(&serial, serial_ready, "OREBOOT: GOP framebuffer metadata validated\n");
            diagnostic_number(&serial, serial_ready, "OREBOOT: framebuffer width=", info.horizontal_resolution as usize);
            diagnostic_number(&serial, serial_ready, "OREBOOT: framebuffer height=", info.vertical_resolution as usize);
            diagnostic_number(&serial, serial_ready, "OREBOOT: framebuffer stride=", info.pixels_per_scan_line as usize);

            match graphics::framebuffer::FramebufferInfo::new(
                info.framebuffer_base,
                info.framebuffer_size,
                info.horizontal_resolution,
                info.vertical_resolution,
                info.pixels_per_scan_line,
                info.pixel_format,
                info.pixel_information,
            ) {
                Ok(framebuffer) => {
                    diagnostic(&serial, serial_ready, "OREBOOT: framebuffer contract validated\\n");
                    diagnostic_number(&serial, serial_ready, "OREBOOT: framebuffer byte-length=", framebuffer.byte_len);
                }
                Err(_) => diagnostic(&serial, serial_ready, "OREBOOT: framebuffer contract unsupported; display disabled\\n"),
            }

            // SAFETY: the current kernel is single-core and this allocator is
            // touched only during one-time early initialization.
            let allocator = unsafe { &mut *core::ptr::addr_of_mut!(FRAME_ALLOCATOR) };
            if allocator.initialize(&map).is_err() {
                diagnostic(&serial, serial_ready, "OREBOOT: physical memory initialization failed\n");
                halt_forever();
            }
            diagnostic(&serial, serial_ready, "OREBOOT: physical memory initialized\n");

            let frame = match allocator.allocate_frame() {
                Ok(frame) => frame,
                Err(_) => {
                    diagnostic(&serial, serial_ready, "OREBOOT: physical frame allocation failed\n");
                    halt_forever();
                }
            };
            if allocator.release_frame(frame).is_err() {
                diagnostic(&serial, serial_ready, "OREBOOT: physical frame release failed\n");
                halt_forever();
            }
            diagnostic(&serial, serial_ready, "OREBOOT: frame allocation/release OK\n");

            // Feature discovery is read-only: no NX, CR4 or CR3 state is changed.
            match unsafe { arch::x86_64::detect_paging_features() } {
                Ok(features) => {
                    diagnostic(&serial, serial_ready, "OREBOOT: paging features validated\n");
                    if !features.nx_enabled {
                        diagnostic(&serial, serial_ready, "OREBOOT: NX unavailable or disabled\n");
                    }
                    // CR3 is inspected only after confirming four-level paging.
                    // This reports the firmware-provided root; it does not map,
                    // modify, or activate any page-table frames.
                    #[cfg(any(target_os = "none", target_os = "uefi"))]
                    {
                        // SAFETY: kernel_entry runs at CPL0 and features.validate()
                        // has rejected five-level paging before this read.
                        match unsafe {
                            arch::x86_64::read_active_page_table_root(
                                features.physical_address_bits,
                            )
                        } {
                            Ok(root) => diagnostic_hex(
                                &serial,
                                serial_ready,
                                "OREBOOT: active CR3 root=",
                                root.0,
                            ),
                            Err(_) => diagnostic(
                                &serial,
                                serial_ready,
                                "OREBOOT: active CR3 root unavailable\n",
                            ),
                        }
                    }
                }
                Err(_) => diagnostic(&serial, serial_ready, "OREBOOT: paging features unsupported\n"),
            }
        }
        Err(_) => {
            diagnostic(&serial, serial_ready, "OREBOOT: invalid memory map\n");
            halt_forever();
        }
    }

    // Framebuffer physical mapping and writes are deliberately not attempted
    // until Oreboot installs and validates its own page tables.
    halt_forever()
}

fn halt_forever() -> ! {
    loop {
        // SAFETY: terminal failure/idle path of the early x86_64 kernel.
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)); }
    }
}

fn diagnostic(serial: &arch::x86_64::SerialPort, serial_ready: bool, message: &str) {
    debugcon(message);
    if serial_ready {
        let _ = serial.write_str(message);
    }
}

fn diagnostic_number(
    serial: &arch::x86_64::SerialPort,
    serial_ready: bool,
    prefix: &str,
    value: usize,
) {
    diagnostic(serial, serial_ready, prefix);
    let mut buffer = [0u8; 20];
    let mut cursor = buffer.len();
    let mut remaining = value;
    loop {
        cursor -= 1;
        buffer[cursor] = b'0' + (remaining % 10) as u8;
        remaining /= 10;
        if remaining == 0 { break; }
    }
    if let Ok(number) = core::str::from_utf8(&buffer[cursor..]) {
        diagnostic(serial, serial_ready, number);
    }
    diagnostic(serial, serial_ready, "\n");
}

fn diagnostic_hex(
    serial: &arch::x86_64::SerialPort,
    serial_ready: bool,
    prefix: &str,
    value: u64,
) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut buffer = [b'0'; 18];
    buffer[1] = b'x';
    for index in 0..16 {
        buffer[2 + index] = HEX[((value >> ((15 - index) * 4)) & 0xf) as usize];
    }
    diagnostic(serial, serial_ready, prefix);
    if let Ok(number) = core::str::from_utf8(&buffer) {
        diagnostic(serial, serial_ready, number);
    }
    diagnostic(serial, serial_ready, "\n");
}

fn debugcon(message: &str) {
    for byte in message.bytes() {
        // SAFETY: QEMU debugcon uses I/O port 0xE9 when configured by the test runner.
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
