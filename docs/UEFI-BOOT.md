# UEFI boot design

## Initial boot path

Oreboot targets x86_64 UEFI firmware. The first stage is a native UEFI
application, not a legacy BIOS boot sector. UEFI firmware loads a PE/COFF
image from the standard removable-media path `EFI/BOOT/BOOTX64.EFI` and
invokes its entry point using the UEFI x64 calling convention.

The current `boot/uefi` crate is a firmware-entry smoke test. It prints a
short banner through the firmware console. It is not yet a kernel loader.

## Planned handoff

1. Read the UEFI memory map and relevant configuration tables.
2. Prepare a versioned, firmware-independent Oreboot boot-information structure.
3. Load and validate the kernel image and its segments.
4. Allocate final kernel memory and prepare page tables as required.
5. Call `ExitBootServices` with a current memory-map key.
6. Transfer control to the kernel using a documented x86_64 ABI.

After `ExitBootServices`, the kernel must not call boot-services functions.
Any required firmware data must be copied or represented in the handoff block
before exiting boot services.

## Language boundaries

- Rust owns the initial UEFI entry point and boot-information model.
- Small x86_64 assembly routines may be introduced for carefully specified
  CPU transitions or low-level entry/exit code.
- C may be used for selected firmware-independent drivers or libraries once
  stable interfaces exist.
- C++ is reserved for selected userspace/system services; exceptions and
  static-runtime assumptions must not leak into early kernel code.
- Python is host-side tooling for image staging, validation and test automation.

## Verification

A successful target build proves only that the EFI application compiles.
A real milestone requires booting the EFI image in a UEFI virtual machine,
observing the banner, and recording a reproducible QEMU command and result.
