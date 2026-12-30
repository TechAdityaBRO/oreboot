# Storage, volumes and filesystem architecture

Oreboot uses an original storage stack inspired by the *separation of responsibilities* in Windows NT and ReactOS. The read-only primary GPT parser is implemented and host-tested; block-device discovery, backup-header recovery, volume management and filesystem mounting remain future work.

## User-visible goal

The desktop and command line should expose familiar volume paths:

- `C:\\` — system volume when one is assigned.
- `D:\\`, `E:\\`, and later letters — additional fixed or removable volumes.
- Explorer-style volume labels, capacity, free space, filesystem type and health state.

Drive letters are a userspace namespace convention. The kernel and filesystem drivers must not depend on drive letters as physical device identifiers. A stable volume ID is the internal identity; a mount manager maps that identity to a path such as `C:\\`.

## Layered design

```text
Explorer / command line / native applications
                  |
          File API + path resolver
                  |
        Mount manager / volume names
                  |
       VFS (common file and directory API)
             /           \
       FAT driver       NTFS driver
             \           /
          Volume manager
                  |
       Partition parser (GPT first)
                  |
         Block I/O interface
                  |
      Storage bus + device drivers
                  |
             NVMe / AHCI
```

### 1. Block I/O and device discovery

- Define bounded asynchronous block read/write requests with explicit device IDs, LBA, sector count, buffer ownership and completion status.
- Discover storage devices through a device/bus layer; do not put NVMe or AHCI details inside filesystem code.
- Validate sector sizes, capacity arithmetic, alignment and all device-provided ranges.
- Start with QEMU virtual block devices and add real hardware drivers only with dedicated tests.

### 2. Partition and volume management

- Parse GPT with header and entry-array CRC validation, bounds checks, overflow-safe LBA arithmetic and backup-header handling.
- Keep physical disks, partitions and mounted volumes as distinct objects.
- Assign deterministic internal volume IDs. Drive letters are configurable aliases, not disk identities.
- Reserve `C:\\` for the system volume only when an eligible volume is selected; never assume the first disk is always the system disk.
- Treat removable-media arrival/removal as a volume lifecycle event.

### 3. VFS and filesystem drivers

The VFS owns the common API: open, close, read, write, seek, enumerate, create, remove, rename, metadata and permissions. Filesystem drivers translate those operations to their on-disk formats.

Initial implementation order:

1. Read-only GPT and FAT32 mount path for safe boot-media inspection.
2. FAT32 read/write on disposable test images, with crash-consistency tests.
3. NTFS read-only support: validate boot sector geometry, locate and parse the Master File Table, decode resident/non-resident attributes, traverse directory indexes and reject unsupported features safely.
4. NTFS write support only after journaling/log-file semantics, metadata ordering, recovery, sparse/compressed/encrypted attribute behavior and power-loss tests are understood and implemented.
5. Add exFAT or other formats only when a concrete use case and test coverage justify them.

**Never mount an NTFS volume read-write merely because its boot sector identifies as NTFS.** If the volume is dirty, hibernated, unsupported, or has unknown features, mount read-only or refuse the mount with a clear diagnostic. Never modify a Windows system volume during early development.

### 4. NTFS scope and compatibility

NTFS is not just a boot-sector signature. A useful implementation must handle the MFT, attribute lists, runlists, directory indexes, Unicode names, timestamps, security descriptors, reparse points and recovery metadata. Advanced features such as encryption, compression, deduplication and transactional semantics must be detected and reported as unsupported until implemented.

The first NTFS milestone is a parser that can inspect a test image without modifying it. It must have fuzzable parser boundaries and malformed-image tests. The next milestone is mounting a clean test volume read-only and listing directories. No write support is implied by either milestone.

### 5. Security and reliability

- All disk metadata is untrusted input. Check every offset, length, multiplication and addition before reading.
- Keep filesystem parsing out of privileged code where practical; use a narrow block-device interface.
- Enforce per-process file handles and capability checks before adding user processes.
- Never follow reparse points or symbolic links without explicit loop and boundary checks.
- Use disposable virtual disks for tests. Add corruption, truncation, overlapping extents, invalid checksums and power-loss scenarios.
- A failed mount must not leave a partially published volume.

## ReactOS study notes

ReactOS is useful as an architectural reference for filesystem recognition, filesystem drivers, volume objects and the storage stack. Its filesystem recognizer and separate NTFS/FAT drivers illustrate why identification, mounting and file operations should be separate stages. Its NTFS development history also demonstrates that write support is a much higher-risk milestone than read-only parsing.

Oreboot must not copy ReactOS implementation code into this Apache-2.0 repository without an explicit licence review and project-level decision. Prefer independent implementations from public format specifications and tests.

References:
- [ReactOS filesystem driver overview](https://deepwiki.com/reactos/reactos/7.3-filesystem-drivers)
- [ReactOS NTFS recognizer source documentation](https://doxygen.reactos.org/d7/db4/drivers_2filesystems_2fs__rec_2ntfs_8c_source.html)
- [ReactOS NTFS development notes](https://reactos.org/blogs/gsoc-ntfs-2017-work-summary/)

## Acceptance gates

- GPT parser passes valid and malformed image tests.
- FAT32 read/write tests run only against disposable images and survive simulated interruption.
- NTFS parser passes fuzz and malformed-metadata tests without out-of-bounds access or panic.
- NTFS read-only mount correctly lists files from clean test images and refuses unsupported/dirty states.
- Drive-letter assignment is deterministic, configurable and independent of disk enumeration order.
- Explorer and CLI use the same VFS/path-resolution layer.
- No claim of Windows application compatibility follows from drive-letter or NTFS support alone.


## Implemented parser boundary

The kernel now exposes a read-only `BlockDevice` contract and a primary GPT parser. It validates the GPT signature/revision, header CRC32, entry-array CRC32, geometry, LBA arithmetic, usable ranges and each occupied partition entry. It uses caller-owned scratch buffers and performs no writes or allocation. Host tests cover a valid table, both checksum failures, an out-of-range entry array and a partition outside the usable LBA range.

This parser is not a storage driver: no NVMe/AHCI device is discovered or read by the running kernel yet. Backup-header recovery, GPT cross-checking, volume publication and FAT32 are not implemented.
