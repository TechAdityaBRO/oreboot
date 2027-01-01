# Six-component LiberNT integration matrix

## Scope

This matrix tracks the six source snapshots already merged into Oreboot. It is intentionally explicit about the difference between imported source and working OS functionality.

Upstream source is pinned to [LiberNT/LiberNT commit `42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66).

## Component matrix

| Component | Imported path | Oreboot interface required | Current state |
|---|---|---|---|
| UEFI bootloader | `upstream/libernt/bootloader/uefi/` | UEFI protocols, loader services, BootInfo/handoff adapter | Oreboot Rust handoff adapter active; upstream C snapshot remains unbuilt |
| x86 HAL | `upstream/libernt/hal/halx86/` | CPU/interrupt, APIC, ACPI, PCI, timer, DMA and kernel primitive contracts | Oreboot CPUID capability-discovery adapter active; upstream HAL remains unbuilt |
| Memory manager | `upstream/libernt/ntos/mm/` | Physical-frame ownership, virtual address-space and page-table APIs, synchronization | Oreboot early frame-manager adapter active; upstream NT manager remains unbuilt |
| Cache manager | `upstream/libernt/ntos/cc/` | Memory pages, filesystem/I/O requests, locks and cache object lifetime | Imported; not built or used |
| NTFS driver | `upstream/libernt/drivers/filesystems/ntfs/` | Block-device reads, VFS, I/O request model, memory and cache interfaces | Imported; not built or used |
| NTFS filesystem library | `upstream/libernt/sdk/lib/fslib/ntfslib_new/` plus related helper files | Bounded read-only block access, filesystem structures and error contract | Imported; not built or used |

## Oreboot-owned adapters added

The active Rust workspace now contains narrow adapters for the three requested boundaries:

- `kernel/src/boot.rs` validates the versioned `BootInfo` contract and exposes a checked handoff view over the firmware memory map. The UEFI application remains the active loader; the imported LiberNT loader is not substituted.
- `kernel/src/arch/x86_64/hal.rs` discovers the CPU vendor, APIC/NX capability bits, and physical-address width using CPUID. It does not configure APIC/interrupt routing or import the LiberNT HAL implementation.
- `kernel/src/memory/manager.rs` wraps Oreboot's bounded conventional-memory frame allocator behind a manager API. It does not implement NT virtual address spaces or take ownership of active page tables.

These are buildable Oreboot-native adapters, not integration of the upstream C snapshots. The upstream sources remain outside the Cargo workspace pending dependency closure and licence review.

## Existing Oreboot foundations

The current codebase already contains a few adjacent foundations, but they are not drop-in implementations of the LiberNT contracts:

- `kernel/src/memory.rs` validates UEFI memory-map metadata and exposes memory regions.
- `kernel/src/memory/pmm.rs` contains a bounded early physical-frame allocator.
- `kernel/src/memory/paging.rs` contains host-tested paging algorithms, not a production page-table activation path.
- `kernel/src/fs.rs` contains early drive-letter and volume primitives, not a VFS.
- The GPT parser provides read-only partition metadata parsing, not a physical block-device driver.
- `boot/uefi/src/main.rs` is the active Rust UEFI entry and passes `BootInfo` to the Rust kernel.

These existing pieces should remain authoritative until an adapter is implemented, reviewed, and tested. Do not allow an imported manager to take ownership of memory or page tables implicitly.

## Suggested dependency order

1. **Boot contract:** document the exact UEFI handoff and decide whether the LiberNT loader is a replacement, a separate experiment, or a source reference only.
2. **HAL contract:** define the minimum Oreboot architecture services needed before compiling any HAL subset.
3. **Memory contract:** specify frame allocation, page-table ownership, address-space lifetime, and synchronization before selecting memory-manager files.
4. **Storage contract:** define a read-only block interface and connect the existing GPT parser to testable block fixtures.
5. **NTFS library:** adapt a narrow read-only NTFS library path to the block interface and add malformed-image tests.
6. **NTFS driver and cache:** only after I/O, VFS, memory, and cache contracts exist; keep write support out of the first milestone.

The cache manager is listed after the filesystem library and driver because its usable integration depends on stable memory and I/O interfaces; the exact order must be revisited after dependency analysis.

## Required evidence per component

A component may be marked **buildable** only when a clean CI job compiles the selected upstream sources and Oreboot adapter with pinned tools. It may be marked **integrated** only when tests exercise the adapter through a real Oreboot subsystem path. It may be marked **boot-tested** only after a reproducible QEMU or hardware run exercises it.

Required evidence:

- Dependency inventory, including generated headers and build-time tools.
- File-level licence and provenance review.
- Explicit ABI and ownership contract.
- Build logs from a clean CI runner.
- Unit/host tests for parsing and error paths.
- QEMU logs and artifacts for runtime paths.
- No unsupported capability claims in README or release notes.

## Current limitation

This document and its links describe the integration work; they do not perform it. The six snapshots remain outside the active build. Oreboot's current early kernel still halts after initialization and does not provide a graphical desktop, full device stack, or mounted NTFS volume.
