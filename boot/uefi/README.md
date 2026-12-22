# Oreboot UEFI entry

This crate builds a minimal x86_64 UEFI application. Firmware loads it as a
PE/COFF EFI executable and calls `efi_main` using the UEFI calling convention.

## Build

Install the target and build:

```sh
rustup target add x86_64-unknown-uefi
cargo build -p oreboot-uefi --target x86_64-unknown-uefi
```

The initial artifact is:

```text
target/x86_64-unknown-uefi/debug/oreboot_uefi.efi
```

For removable-media boot, place a copy at:

```text
EFI/BOOT/BOOTX64.EFI
```

Then boot the FAT-formatted image or USB device in x86_64 UEFI mode.

## Scope

The current entry point validates that the firmware can launch Oreboot and
writes a short banner through the UEFI console protocol. It does not yet
retrieve the memory map, exit boot services, load a separate kernel image,
initialize hardware, or provide a bootable operating system. Those are later
milestones. The UEFI ABI structures here are intentionally minimal and should
be expanded only as required by the next boot-services milestone.
