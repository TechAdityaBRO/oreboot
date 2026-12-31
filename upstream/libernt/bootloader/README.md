# LiberNT UEFI bootloader source snapshot

This directory contains an unmodified source snapshot of the UEFI bootloader
implementation from LiberNT, imported as the first staged Oreboot migration.

- Upstream: https://github.com/LiberNT/LiberNT
- Upstream commit: 42273912fe3642dc5309525044b6fa7c55f23a66
- Source directory: bootloader/uefi/
- Imported files: bootlog.c, console.c, exit.c, fdtacpi.c, memory.c,
  platform.c, serial.c, uefi.c, uefiinput.c, uefireboot.c

## Licensing and attribution

Original file headers and copyright notices are preserved. The files declare
their own SPDX licence identifiers: most are GPL-3.0-or-later, while
uefiinput.c is GPL-2.0-or-later. The latter is compatible with GPL-3.0-or-later
when redistributed under the applicable terms. See COPYING for the GPL-3.0
licence text. Other upstream files may carry distinct licences; review each
file before importing it.

Do not remove or replace upstream copyright notices. Oreboot branding belongs
in original integration, boot configuration and UI assets, not by rewriting
upstream attribution.

## Integration status

This is a source-preserving import only. It is not yet wired into Oreboot's
build, and it does not claim to produce a bootable Oreboot image. The imported
code depends on LiberNT bootloader headers, libraries, generated definitions,
and build configuration that have not yet been migrated. Those dependencies
must be brought in and validated in subsequent stages before integration.
