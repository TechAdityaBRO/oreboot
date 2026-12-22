# Application compatibility architecture

Compatibility is three separate userspace engineering tracks. A file-format
parser is only a first step: applications also depend on syscalls, libraries,
process semantics, filesystems, graphics, networking, services and security
behavior.

## Shared loader core

`compat/loader-core` recognizes a limited subset of little-endian 64-bit ELF,
PE32+ and Mach-O headers. It returns metadata only. It is not an executable
loader and does not execute untrusted files.

Future loader work must validate all tables and segments, check arithmetic,
enforce architecture and ABI policy, create isolated address spaces, and
reject unsupported relocations or imports. Parsing must remain separate from
mapping and process creation.

## Linux

Initial target: x86_64 ELF64 and a deliberately versioned subset of the Linux
syscall ABI. Real compatibility also requires process and thread behavior,
signals, futexes, virtual memory, file descriptors, sockets, clocks, polling,
and compatible userspace libraries.

## Windows

Initial target: x86_64 PE32+ and selected Win32 APIs. Real compatibility
requires sections, relocations, imports, DLL loading, process and thread
behavior, virtual memory, synchronization, handles, and a growing Win32 API
surface. Start with small console applications before GUI APIs.

## macOS

Research target: x86_64 Mach-O and selected Darwin interfaces. Mach-O loading
is only one part; Darwin syscalls, libraries, frameworks, code-signing
expectations and service behavior are substantial additional work. Review
Apple licensing and redistribution constraints. This is a feasibility track,
not a compatibility promise.

## Execution and isolation policy

Never execute an application merely because its header parses. Before launch,
Oreboot needs process isolation, memory permissions, a syscall boundary,
resource limits and a security review. Until then, the parser is for bounded
metadata inspection and tests only.

## Milestones

- [x] Shared executable metadata model.
- [x] Limited ELF64, PE32+ and Mach-O64 header recognition.
- [ ] Adversarial parser tests and fuzzing.
- [ ] ELF segment validation and mapping policy.
- [ ] Oreboot syscall ABI and Linux compatibility table.
- [ ] PE imports/relocations and a minimal Win32 console subset.
- [ ] Mach-O load commands and Darwin feasibility study.
- [ ] Compatibility fixtures with documented provenance and licenses.


## Hardware platform: x86-64 and AMD AM5

The kernel architecture baseline is x86-64. AMD AM5 is a first-class hardware
validation target, including Ryzen 7000, 8000G and 9000 desktop families.
The long-term goal is broad AM5 compatibility, not a claim that every board,
firmware revision or integrated device already works.

The early x86-64 CPU discovery module reads CPUID vendor, family, model,
stepping, long-mode, NX and local-APIC capability bits. It does not yet
initialize the APIC, enable NX, tune performance features or identify every
AMD-specific extension. Feature use must be gated by detected capabilities.

AM5 support depends on firmware and board implementation as well as the CPU.
Required platform work includes ACPI table discovery, MADT/APIC setup,
PCI/PCIe enumeration, IOMMU awareness, timer calibration, NVMe, USB, audio,
network and graphics drivers, and testing across real boards.

QEMU x86-64 remains the repeatable development baseline. Hardware support
must be reported by tested motherboard/firmware/device combinations; CPUID
recognition alone is not hardware compatibility.
