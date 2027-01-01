# LiberNT migration record

## Purpose and decision

Oreboot is evaluating [LiberNT](https://github.com/LiberNT/LiberNT), a ReactOS-derived NT architecture project, as a possible long-term technical foundation. This is not a claim that Oreboot is currently NT-compatible, ReactOS-compatible, or running an integrated LiberNT kernel.

The migration is staged. A source import records upstream code and provenance; it does not establish that the component compiles, links, boots, or provides an operational feature in Oreboot.

## Pinned source revision

- Repository: [LiberNT/LiberNT](https://github.com/LiberNT/LiberNT)
- Commit: [`42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66)
- Oreboot storage root: `upstream/libernt/`

## Imported component snapshots

| Component | Oreboot path | Snapshot status |
|---|---|---|
| UEFI bootloader | `upstream/libernt/bootloader/uefi/` | 10 files imported |
| x86/x86_64 HAL | `upstream/libernt/hal/halx86/` | 75 files imported |
| Cache manager | `upstream/libernt/ntos/cc/` | 22 files imported |
| Memory manager | `upstream/libernt/ntos/mm/` | 85 files imported |
| NTFS filesystem driver | `upstream/libernt/drivers/filesystems/ntfs/` | 36 files imported |
| NTFS filesystem library | `upstream/libernt/sdk/lib/fslib/ntfslib_new/` and related helper files | 156 files imported |

All six snapshots are present on `main`. The file counts describe imported snapshots, not buildable Oreboot targets or completed features.

## Current active Oreboot path

The active boot path remains:

1. Rust UEFI application in `boot/uefi/`.
2. UEFI ExitBootServices and validated `BootInfo` handoff.
3. Rust x86_64 kernel in `kernel/`.
4. Early memory-map validation and bounded physical-frame allocation.
5. Diagnostic halt after early initialization.

The imported LiberNT bootloader, HAL, memory manager, cache manager, NTFS driver, and NTFS library are not part of the Cargo workspace or the active boot path. The existing Rust allocator and memory-map implementation remain authoritative. No LiberNT code currently owns Oreboot page tables, physical memory, interrupts, I/O, or filesystem operations.

## Integration gates

Each component must pass the following gates independently before it can be called integrated:

1. **Dependency closure:** enumerate required headers, generated files, libraries, linker inputs, tools, and upstream build configuration.
2. **Licence review:** inspect every source file and dependency; preserve notices and comply with applicable licence and linking obligations.
3. **Interface contract:** document calling conventions, data layouts, ownership, error handling, synchronization, interrupt context, and lifetime rules.
4. **Adapter implementation:** add Oreboot-owned adapters rather than silently importing assumptions about NT kernel internals.
5. **Build:** compile the selected component from a clean environment with pinned toolchain versions.
6. **Tests:** add deterministic host tests and target-level tests for the adapter.
7. **VM evidence:** exercise the path in a reproducible QEMU configuration and retain logs/artifacts from the actual run.

## Component-specific blockers

- **UEFI bootloader:** its upstream entry, protocol, allocator, and loader contracts differ from Oreboot's current Rust UEFI application and BootInfo handoff. Replacing the active path requires an explicit handoff adapter and boot test.
- **x86 HAL:** the imported CMake fragments and sources expect wider NT/ReactOS headers, kernel primitives, generated definitions, and architecture build configuration. No APIC, ACPI, PCI, DMA, timer, or SMP capability is provided by the snapshot itself.
- **Memory manager:** the upstream manager assumes NT address-space, page-table, synchronization, and kernel interfaces. It must not be layered over the Oreboot frame allocator until physical-frame and page-table ownership are designed.
- **Cache manager:** it depends on filesystem, I/O, memory, locking, and kernel contracts that Oreboot does not yet implement. It cannot be meaningfully activated before those interfaces exist.
- **NTFS driver:** it requires block-device, IRP/I/O, cache, memory, and kernel services. A source snapshot does not make NTFS mountable or readable in Oreboot.
- **NTFS filesystem library:** its helper and filesystem interfaces must be audited against the selected NTFS driver and an Oreboot-owned read-only block/VFS boundary before linking.

## Licence and provenance

Oreboot's original code remains under Apache-2.0. Imported upstream files retain their original copyright and SPDX notices. LiberNT is derived from ReactOS and includes material with differing file-level licence terms and third-party notices. Check the exact licence for every file and dependency before modification, linking, or redistribution.

Do not remove or replace upstream copyright notices with Oreboot branding. Branding belongs in original Oreboot-written integration code and user-facing identity, without obscuring authorship or changing provenance.

## Validation statement

The existing CI workflows validate the active Oreboot Rust/C/Zig/native demo paths and the existing UEFI-to-kernel QEMU handoff. Those workflows do not compile or exercise the six imported LiberNT snapshots. A successful boot-media packaging job is not proof of a graphical desktop boot.

See [the six-component integration matrix](LIBERNT-INTEGRATION.md) for the proposed order and acceptance criteria.
