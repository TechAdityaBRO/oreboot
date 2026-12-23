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
pointer, byte length, descriptor size, and descriptor version. The map is
owned by the bootloader's static storage and remains available after
`ExitBootServices`. The kernel must not call UEFI boot services after entry.

The current kernel entry reports success to QEMU's debug console (I/O port
`0xE9`) and halts. This proves control transfer only; it is not yet a
separate ELF loader, page-table setup, or a complete operating system.
