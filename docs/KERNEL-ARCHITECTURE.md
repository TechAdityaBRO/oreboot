# Kernel foundation and next milestones

## Current implemented pieces

- A Rust `no_std` kernel interface crate retained for early bring-up.
- A minimal UEFI application that prints a firmware-entry banner.
- C kernel ABI version and memory-region validation helpers, with host-side tests.
- Zig memory-region and desktop rectangle utility prototypes.
- A small x86_64 halt routine that is not linked into the boot path.

## Boot milestone still missing

Oreboot is **not yet a bootable OS**. The UEFI application currently does not obtain the firmware memory map, call `ExitBootServices`, load a kernel image, establish a kernel entry contract, or transfer control to a kernel.

The next boot milestone is a reproducible UEFI-to-kernel handoff with a versioned boot-information structure containing at least the memory map and framebuffer/console information. The kernel must validate all handoff data before using it.

## Development order

1. Keep CI green for host-side C, Rust, and Zig prototypes.
2. Define the UEFI loader/kernel handoff ABI and memory ownership rules.
3. Load a freestanding kernel image from the EFI System Partition.
4. Exit UEFI boot services safely and transfer control to the kernel.
5. Add serial diagnostics and a QEMU boot smoke test.
6. Add physical memory management, paging, interrupts, and a timer.
7. Add scheduler, user-mode transition, syscall boundary, and drivers.
8. Only then begin a native terminal and graphical desktop runtime.

No stage should be marked complete without automated tests or a reproducible manual verification procedure.
