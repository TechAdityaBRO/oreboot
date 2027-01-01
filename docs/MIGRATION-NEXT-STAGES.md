# Next migration stages — six-component integration plan

This document replaces the earlier source-inventory-only plan. All six LiberNT source snapshots have since been imported into Oreboot. The work remaining is dependency closure, adapters, compilation, and runtime validation—not another bulk source copy.

Pinned upstream: [LiberNT/LiberNT](https://github.com/LiberNT/LiberNT), commit [`42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66).

## Current baseline

Oreboot's active path is the Rust UEFI application and Rust kernel. The kernel validates the UEFI memory map, initializes its bounded physical-frame allocator, reports framebuffer metadata, checks paging features, and then halts. The imported LiberNT snapshots are not built by the current Cargo workspace or used by the active boot path.

## Integration order

| Order | Component | Required Oreboot boundary | Acceptance evidence |
|---:|---|---|---|
| 1 | UEFI bootloader | Boot protocol and BootInfo adapter; decide whether to retain Rust UEFI or replace it | Clean UEFI build and QEMU handoff test |
| 2 | x86 HAL | Architecture/interrupt, timer, APIC, ACPI, PCI and kernel primitive contracts | Narrow target build plus QEMU device/interrupt tests |
| 3 | Memory manager | Explicit physical-frame and page-table ownership; allocator transition plan | Host invariants, target page-table tests, QEMU memory tests |
| 4 | NTFS filesystem library | Read-only block and filesystem API with bounded buffers | Host fixtures, malformed-image tests, no out-of-range reads |
| 5 | NTFS driver | Block-device, VFS, I/O request, cache and memory interfaces | Read-only mount/list/read tests in host harness and QEMU |
| 6 | Cache manager | Cache object, page, I/O, locking and eviction contracts | Deterministic cache tests and filesystem integration tests |

The order is a dependency-oriented proposal, not a statement that the components are independent. The NTFS library and driver must be reviewed together; the cache manager depends on memory and I/O foundations and may need to move later if its dependency graph requires it.

## Non-negotiable constraints

- Do not run two physical allocators or two page-table owners without a documented ownership and transition protocol.
- Do not call imported HAL code until the required kernel primitives, interrupt state, and architecture initialization are in place.
- Do not expose NTFS write operations before read-only paths, bounds checks, and corruption handling are tested.
- Keep imported code outside the active build until dependency and licence reviews are complete.
- Preserve all original copyright, SPDX, and third-party notices.
- Do not claim a subsystem is integrated based only on source presence or successful compilation of unrelated Oreboot targets.

## First implementation milestone

Start with a small, dependency-complete boundary rather than enabling all six source trees at once:

1. Produce a per-component dependency inventory and file-level licence report.
2. Define Oreboot-owned interfaces for physical memory, block reads, filesystem reads, and diagnostics.
3. Select one minimal upstream component whose dependency closure can be satisfied without importing the whole NT kernel.
4. Add a clean CI target for that component and adapter.
5. Run the corresponding QEMU test and retain logs and artifacts.

## Validation language

Use these terms consistently:

- **Imported:** source files are present with provenance.
- **Buildable:** the selected component compiles in the documented clean environment.
- **Integrated:** Oreboot-owned adapters link it into a real subsystem path and tests exercise that path.
- **Boot-tested:** a reproducible VM or hardware test exercises the component during boot or runtime.
- **Graphical boot-tested:** a VM reaches a functioning graphical desktop and evidence is retained.

A passing Rust workspace check or boot-media packaging job does not establish the later states.
