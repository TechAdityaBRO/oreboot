# UEFI boot design

## Implemented first handoff

Oreboot starts as an x86_64 UEFI PE/COFF application at
`EFI/BOOT/BOOTX64.EFI`. The application obtains the UEFI memory map into
statically allocated, aligned storage, builds a versioned `BootInfo`, calls
`ExitBootServices`, and transfers control to `oreboot_kernel::kernel_entry`.

For this first vertical slice, the kernel is linked into the EFI executable.
This keeps the handoff testable without pretending that a separate kernel
image loader or ELF relocation support already exists. The kernel currently
validates the memory-map and GOP metadata, writes diagnostics to QEMU
debugcon port `0xE9` and serial, and halts. It does not yet map or draw to
the framebuffer.

## Handoff contract

`BootInfo` is a C-layout structure containing:
- a fixed magic value and structure version;
- the memory-map address and byte length;
- the UEFI memory descriptor size and version;
- the GOP framebuffer physical base, byte size, resolution, pixel stride,
  pixel format, and channel masks.

The memory map is held in static bootloader storage and is not freed before
the handoff. The kernel must not invoke UEFI boot services after
`ExitBootServices`. If firmware rejects the memory-map key, the loader
refreshes the map and retries once.

## Remaining work in this milestone

- Establish and validate an explicit kernel mapping and cache policy for the GOP framebuffer before any direct pixel writes.
- Load and validate a separate kernel image from the EFI system partition.
- Allocate and copy kernel load segments, then enter its validated entry point.
- Define and test the final address-space and calling-convention requirements.

## Verification

CI builds the UEFI application and boots it under QEMU/OVMF. The handoff test
passes only when the kernel's handoff and GOP metadata markers appear and
framebuffer dimensions are reported. This proves firmware discovery and
metadata transfer under QEMU/OVMF, not direct framebuffer rendering, a
standalone kernel image loader, or a complete OS.


## Desktop boundary

The UEFI loader and kernel handoff do not initialize the desktop, .NET, Explorer or Direct3D. Those are later user-space milestones. See [Desktop and graphics architecture](DESKTOP-AND-GRAPHICS.md).
