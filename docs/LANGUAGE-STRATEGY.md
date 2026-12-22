# Oreboot language architecture

Oreboot assigns each language a defined subsystem role. This is the current project direction; prototypes are not proof that the corresponding subsystem is complete or bootable.

## Language map

| Area | Languages | Responsibility |
| --- | --- | --- |
| Desktop | C3, Zig, C++ | C3 owns the main shell; Zig supplies selected utilities; C++ supplies rendering and UI infrastructure. |
| Kernel | C, Zig, x86_64 Assembly | C defines low-level interfaces and selected hardware-facing code; Zig implements selected kernel subsystems; Assembly is limited to CPU-specific entry and transition routines. |
| Terminal | Rust | Native terminal application and command environment, initially host-side. |

## Kernel migration

The repository still contains an early Rust `no_std` kernel and Rust UEFI entry point from the initial bring-up. They are retained as a transitional boot foundation while the C/Zig/Assembly kernel boundary is established. This PR does not silently remove that code or claim that a full migration has occurred.

The new C ABI starter is in `kernel/c/include/oreboot_kernel.h` and `kernel/c/abi.c`. The Zig kernel utility prototype is in `kernel/zig/abi.zig`. The x86_64 assembly halt symbol is in `kernel/arch/x86_64/entry.S`; it is not yet linked into the boot path.

## Desktop

C3 remains the main desktop shell language. Zig is used for selected helpers and systems utilities, while C++ is reserved for UI/rendering infrastructure. Components should communicate through small versioned C-compatible interfaces or a future documented user-space service API. UI modules must not access kernel-private structures directly.

## Terminal

Rust is the selected terminal language. The current host-side prototype is in `terminal/src/main.rs`. It supports a small built-in command set and does not execute arbitrary host processes. It is not yet connected to an Oreboot process manager, filesystem, terminal device, or syscall implementation.

## ABI rules

- Use fixed-width integer types, opaque handles, explicit buffer lengths, and documented ownership/lifetime rules at language boundaries.
- Keep kernel interfaces versioned and independent of language-runtime object layouts.
- Do not pass C++ exceptions, STL containers, Zig allocator-owned pointers, or Rust references across the C ABI.
- Validate all pointers, lengths, and address arithmetic at trust boundaries.
- Keep CPU-specific Assembly small and covered by architecture-specific tests where possible.

## Validation and current limits

The C and Rust host-side prototypes can be checked with their respective toolchains. Zig and Assembly toolchain versions and target flags must be pinned before they are added to mandatory CI. No claim is made that the new components have been compiled, linked, or run in an Oreboot boot image.

The OS is still experimental. These files do not provide a complete kernel, scheduler, memory manager, drivers, compositor, application runtime, or compatibility with Linux, Windows, or macOS applications.
