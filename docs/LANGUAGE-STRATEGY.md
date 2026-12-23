# 🧩 Oreboot language strategy

This document assigns clear responsibilities to languages. A language choice is not evidence that a subsystem is implemented or bootable.

## Language map

| Area | Language | Responsibility |
|---|---|---|
| Kernel | C, Zig, x86_64 Assembly | Low-level interfaces, selected subsystems and CPU entry/transition routines |
| Desktop shell | C3 | Main native shell and desktop state |
| UI/rendering infrastructure | C++ | Windowing, rendering integration and performance-sensitive components |
| Utilities | Zig | Small systems utilities where useful |
| Terminal | Rust | Native terminal and command environment |
| Managed applications | C#/.NET (optional) | Selected user applications and developer tooling after runtime support exists |

## 🧠 Kernel boundary

The repository retains an early Rust `no_std` kernel/UEFI foundation from initial bring-up. It is transitional code; do not claim that the C/Zig/Assembly migration is complete. The C ABI starter, Zig utility prototype and x86_64 assembly routine are not yet a complete linked kernel.

The kernel must not depend on .NET, C#, C3 UI code, C++ desktop widgets or browser components. Managed runtimes belong in user space.

## 🖥️ Desktop boundary

C3 owns the shell/session direction. C++ is reserved for rendering and UI infrastructure; Zig provides selected helpers. Components communicate through small, versioned C-compatible interfaces or documented user-space services. No desktop component may access kernel-private structures directly.

## .NET / C# policy

.NET is a useful application-runtime option, not a requirement for the boot path or the desktop's smallest core. Before enabling it, Oreboot needs:
- stable process, virtual-memory, threading and filesystem APIs;
- dynamic loading or a supported NativeAOT deployment model;
- timers, synchronization, networking and exception/runtime support;
- a documented graphics/windowing bridge;
- package signing, resource limits and runtime update policy.

Prefer trimmed deployments and measure NativeAOT versus framework-dependent deployment for each app. Do not bundle a full managed runtime into the base image by default. Keep native first-party utilities available on low-memory systems.

## ABI rules

- Use fixed-width integers, opaque handles and explicit buffer lengths.
- Document ownership, lifetime, alignment, version and error behavior.
- Never pass C++ exceptions/STL containers, Zig allocator-owned pointers or managed object references across a C ABI.
- Validate pointers, lengths and address arithmetic at trust boundaries.
- Keep Assembly small and architecture-specific.

## Validation and current limits

The Rust and C host-side prototypes can be checked with their toolchains. Zig/Assembly toolchain versions and flags must be pinned before mandatory CI is enabled. No claim is made that .NET, C#, the native desktop or the kernel language migration is currently integrated into a boot image.
