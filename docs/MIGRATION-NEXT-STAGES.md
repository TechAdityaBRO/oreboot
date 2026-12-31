# Next two migration stages — audit plan

This document records the next two engineering stages after the UEFI and x86 HAL source snapshots. It is deliberately an audit and integration plan, not a claim that these upstream components have already been copied or made operational.

Pinned upstream: [LiberNT/LiberNT](https://github.com/LiberNT/LiberNT), commit [`42273912fe3642dc5309525044b6fa7c55f23a66`](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66).

## Stage 03 — Kernel, memory manager and cache manager

### Candidate inventory

At the pinned tree revision, the top-level candidate areas contain:

- `ntos/mm/`: 141 tracked files, including AMD64 architecture code, generic memory-manager code, headers and CMake fragments.
- `ntos/cc/`: 22 tracked files, covering cache-manager APIs, backing, engine code and environment headers.

These counts are an inventory of paths in the upstream tree, not a list of files approved for import.

### Required review

1. Read the applicable subtree guidance and inspect the full dependency closure.
2. Map the memory manager's assumptions about address-space layout, page tables, physical memory, IRQL/interrupt context, locking and kernel primitives.
3. Compare those assumptions with Oreboot's current BootInfo, bounded frame allocator and host-tested paging algorithms.
4. Identify the cache manager's dependencies on filesystem, I/O and memory-manager contracts.
5. Review every candidate file's copyright, SPDX identifier and linked-library obligations before selecting a source subset.

### Integration boundary

Do not replace the current Rust kernel path with NT memory-manager code until a written adapter contract exists and a clean build plus reproducible VM test validates it. In particular, do not mix two allocators or two page-table owners without an explicit ownership and transition design.

**Status:** inventory only. No kernel, memory-manager or cache-manager source files are imported by this change.

## Stage 04 — Drivers and filesystems

### Candidate inventory

At the pinned tree revision:

- `drivers/filesystems/`: 268 tracked files.
- `drivers/storage/`: 261 tracked files.
- `drivers/bus/`: 348 tracked files.

These directories contain many independent drivers and third-party components. Their file counts do not imply that every component is suitable for Oreboot.

### Selection order

1. Start with a narrow, read-only storage path and identify the minimum block-device, partition and filesystem contracts.
2. Compare candidate filesystem code against Oreboot's GPT parser and planned VFS interface.
3. Evaluate one filesystem at a time; record source provenance, licence, required kernel APIs, build files and test fixtures.
4. Keep bus enumeration, storage class drivers and filesystem drivers as separate dependency groups.
5. Defer write support until read paths, bounds checks, corruption handling and tests are established.

### Integration boundary

No driver should be described as supported merely because its source is present. A candidate must compile against Oreboot-owned interfaces, pass host tests where possible, and be exercised in a reproducible VM before it is called integrated. Hardware claims require separate evidence.

**Status:** inventory only. No driver or filesystem source files are imported by this change.

## Shared acceptance gates

- Preserve original notices and file-level SPDX identifiers.
- Record the exact upstream commit and source path.
- Document dependencies and any required compatibility layer.
- Keep imported code outside the active build until the boundary is explicit.
- Add deterministic tests and record exact commands/results.
- Never claim a boot, filesystem, device or performance capability without evidence.

## Why this PR does not bulk-copy the directories

The candidate trees contain hundreds of files with cross-subsystem dependencies. Copying them wholesale would create a large, unbuildable source dump and obscure licensing and interface problems. The next code-import PR should select a small dependency-complete component, preserve provenance, and include a build/test path.
