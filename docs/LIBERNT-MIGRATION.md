# LiberNT migration record

## Purpose and decision

Oreboot is evaluating [LiberNT](https://github.com/LiberNT/LiberNT), a ReactOS-derived NT architecture project, as a possible long-term technical foundation. This is not a claim that Oreboot is currently NT-compatible, ReactOS-compatible, or based on an integrated LiberNT kernel.

The migration is intentionally staged. Each component must have a pinned upstream revision, retained file-level notices, an explicit dependency boundary, and a build/test plan before it can be described as integrated.

## Pinned source revision

- Repository: [LiberNT/LiberNT](https://github.com/LiberNT/LiberNT)
- Commit: [`42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66)
- Oreboot storage root: `upstream/libernt/`

## Stage 01 — UEFI bootloader source snapshot

Ten source files are stored under `upstream/libernt/bootloader/uefi/`:

- `bootlog.c`
- `console.c`
- `exit.c`
- `fdtacpi.c`
- `memory.c`
- `platform.c`
- `serial.c`
- `uefi.c`
- `uefiinput.c`
- `uefireboot.c`

**Status:** source snapshot only. The files are not wired into Oreboot's build. Their dependency closure includes bootloader headers, architecture entry code, shared bootloader libraries, generated definitions and upstream build configuration. Oreboot's existing Rust UEFI bring-up path remains the active path.

## Stage 02 — x86/x86_64 HAL source snapshot

Seventy-five files from LiberNT's `hal/halx86/` directory are stored under `upstream/libernt/hal/halx86/`.

Included areas:

| Area | Contents |
|---|---|
| Build fragments | HAL, ACPI, APIC, generic and SMP CMake fragments |
| ACPI | ACPI HAL glue, MADT parsing, PCI discovery and sleep support |
| APIC | Local APIC, interrupt routing, timer and processor support |
| Generic x86 | BIOS, DMA, clocks, CMOS, port I/O, memory and system information |
| Interfaces | HAL, bus, DMA, hardware, IRQ, private HAL and SMP headers |
| Legacy bus | ISA, CMOS and PCI bus support |
| Mini-HAL/PIC | Minimal HAL initialization and PIC support |
| SMP | AMD64 and i386 startup/trampoline sources and shared SMP support |

**Status:** source snapshot only. It is not part of Oreboot's Cargo workspace, is not built by Oreboot CI, and is not connected to the current boot path. The imported CMake fragments expect the wider LiberNT/ReactOS build environment, kernel contracts, headers and generated files. Importing these files does not provide working APIC, PCI, ACPI, DMA, SMP or other hardware support in Oreboot.

## What has not been migrated

- The LiberNT kernel and its system-call/ABI contracts.
- The memory manager and cache manager.
- The full bootloader dependency closure or an Oreboot-specific bootloader adapter.
- Device drivers, filesystems, graphics, compositor, desktop and userspace.
- A unified build system capable of compiling and linking the imported sources.

## Integration gates

A source snapshot may be promoted to an integrated component only after all of these checks are satisfied:

1. **Dependency closure:** enumerate every required header, generated file, library, linker input and build-time tool.
2. **Licence review:** inspect every copied file and dependency; preserve all notices and comply with the applicable licence. Do not assume a single licence covers the entire upstream tree.
3. **Architecture review:** document calling conventions, memory ownership, boot information, interrupt contracts and kernel interfaces.
4. **Build:** compile the exact target from a clean environment and record toolchain versions and commands.
5. **Tests:** add host tests where possible and boot tests in a reproducible VM.
6. **Evidence:** publish logs and screenshots only from actual successful runs. Do not label a source import as a bootable release.

## Licence and provenance

The original Oreboot code remains under Apache-2.0. Imported upstream files retain their original copyright and SPDX notices. LiberNT is derived from ReactOS and includes material with different file-level licence terms and third-party notices. The exact licence must be checked per file and across its dependency/linking context before modification or redistribution.

Do not remove or replace upstream copyright notices with Oreboot branding. Branding belongs in original Oreboot-written integration code, user-facing identity and original documentation—not in a way that obscures authorship or changes the provenance of imported code.

## Next engineering work

1. Build a dependency map for the UEFI sources and x86 HAL.
2. Compare the current Oreboot Rust UEFI handoff and BootInfo contract with LiberNT's UEFI/loader interfaces.
3. Design an explicit adapter boundary before introducing either source tree into a build.
4. Decide whether the x86 HAL can be integrated incrementally without importing unrelated NT kernel assumptions.
5. Add build and VM checks before describing either component as integrated.

Until those gates pass, the current Rust UEFI and kernel bring-up remain the only active Oreboot path.
