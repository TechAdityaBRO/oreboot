# NTFS read-only foundation

## What this adds

The workspace now contains the Oreboot-owned crate storage/ntfs-ro. It validates the NTFS volume boot record (VBR) before any future code attempts to interpret volume metadata.

The parser checks:

- Boot-sector buffer length and the NTFS OEM identifier.
- The boot signature and supported logical sector sizes.
- Sectors-per-cluster geometry and bounded cluster size.
- Declared volume length against the containing partition length.
- MFT and MFT mirror logical cluster numbers against the volume.
- File-record and index-buffer sizes, including the NTFS negative-exponent encoding.
- Checked arithmetic and fixed-size, allocation-free parsing.

Host tests cover valid 512-byte and 4096-byte sectors, partition overrun, invalid geometry, invalid MFT location, signature/OEM failures, and invalid record-size metadata. CI also checks the crate for the bare-metal x86_64 target and runs Clippy with warnings denied.

## Deliberate boundary

This is an Oreboot-native parser, not a port or build of the imported LiberNT NTFS filesystem library or NTFS driver. It does not:

- Read or write disk sectors itself.
- Parse the MFT or directory indexes.
- Mount a volume or expose files.
- Implement the VFS, cache manager, block-device driver, or write support.
- Replace or link any of the six imported LiberNT source snapshots.

The next storage milestone is a bounded read-only block-device adapter and host fixtures that can feed a complete VBR and metadata reads into an NTFS reader. That work must define partition-relative bounds, I/O errors, buffer ownership, and malformed-metadata behavior before MFT parsing begins.

## Validation terminology

The crate is **buildable and host-tested** when its CI jobs pass. The NTFS filesystem is not yet **integrated** or **boot-tested** because there is no mounted volume or active disk I/O path.
