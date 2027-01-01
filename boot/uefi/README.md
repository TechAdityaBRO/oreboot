# Oreboot UEFI boot stage

The x86_64 UEFI application now obtains the firmware memory map, exits UEFI
boot services, and transfers control to the linked Oreboot kernel entry point.
For this first vertical slice, the kernel is linked into the EFI executable;
loading a separate kernel image is deliberately not claimed yet.

## Build

```sh
rustup target add x86_64-unknown-uefi
cargo build -p oreboot-uefi --target x86_64-unknown-uefi
```

The EFI application is written to
`target/x86_64-unknown-uefi/debug/oreboot_uefi.efi`. Place it at
`EFI/BOOT/BOOTX64.EFI` on a FAT EFI System Partition.

## Handoff contract

The kernel receives a versioned `BootInfo` containing the UEFI memory-map
pointer, byte length, descriptor size, and descriptor version, plus GOP
framebuffer base/size, resolution, pixel stride, pixel format, and bitmasks. The map is
owned by the bootloader's static storage and remains available after
`ExitBootServices`. The kernel must not call UEFI boot services after entry.

The current kernel validates the memory map and GOP metadata, reports the
framebuffer dimensions over serial/debugcon, and halts. It does not yet map or
write to the framebuffer. This is not yet a separate ELF loader, page-table
setup, or a complete operating system.


## Automated visual boot verification

The release-media workflow boots the packaged EFI tree with QEMU/OVMF, checks
serial and debug-port markers for the kernel handoff and early memory/graphics
contracts, captures the emulator display as `oreboot-boot.png`, and verifies
that the PNG is non-empty, sufficiently large, and contains multiple colors.
The screenshot is a UEFI-rendered boot splash captured during a successful
kernel-handoff run. It is not a post-handoff kernel desktop screenshot: the
kernel currently validates GOP metadata but does not yet map and render to the
physical framebuffer after `ExitBootServices`. The workflow also retains
`BOOT-LOG.txt` with serial and debug-port output.
