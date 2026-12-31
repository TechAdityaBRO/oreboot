# LiberNT HAL snapshot

This directory contains a source-preserving import of the 75 files in LiberNT's `hal/halx86/` directory.

- Upstream: [LiberNT/LiberNT](https://github.com/LiberNT/LiberNT)
- Pinned commit: [42273912fe3642dc5309525044b6fa7c55f23a66](https://github.com/LiberNT/LiberNT/commit/42273912fe3642dc5309525044b6fa7c55f23a66)
- Upstream path: `hal/halx86/`
- Imported path: `upstream/libernt/hal/halx86/`
- File count: 75

The snapshot includes ACPI, APIC, generic x86, HAL headers, legacy bus support, mini-HAL, PIC, SMP and associated CMake fragments. File contents and original notices are retained.

This directory is not compiled by Oreboot and is not connected to its Rust UEFI/kernel path. Its build fragments and source files depend on the wider LiberNT/ReactOS build environment, kernel interfaces, headers, generated definitions and libraries. Presence of the sources does not imply hardware support or successful boot.

Review each file's original copyright, SPDX identifier and dependency/licence context before changing, linking or redistributing it. Do not replace upstream notices with Oreboot branding.
