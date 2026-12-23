# Oreboot boot media

## Automated builds

The workflow at `.github/workflows/release-media.yml` builds x86_64 UEFI media on:

- Pull requests, to verify that the media can be packaged.
- Pushes to `main`, producing downloadable development artifacts.
- Version tags matching `v*`, producing a GitHub Release.
- Manual workflow dispatch, which builds a selected version and publishes it.

Every successful build uploads an ISO, a GPT/FAT32 disk image, checksums, and build
information as a GitHub Actions artifact. Main-branch and pull-request artifacts are
temporary workflow artifacts (30-day retention), not public releases.

## Publish a GitHub Release

There are two supported paths:

1. Open Actions → **Build Oreboot boot media** → **Run workflow**, select the branch,
   and enter a new version such as `0.1.0` (without the `v` prefix). The workflow
   builds the media, creates the `v0.1.0` tag at the selected commit, and publishes
   the GitHub Release with the ISO and disk image attached.
2. Push a version tag manually:

   ```sh
   git tag -a v0.1.0 -m "Oreboot v0.1.0"
   git push origin v0.1.0
   ```

   The tag push triggers the same build and release upload.

The workflow refuses to overwrite a manual-dispatch tag that already points to a
different commit.

## Published files

- `.iso`: UEFI El Torito bootable optical-disc image.
- `.img`: GPT disk image with a FAT32 EFI System Partition.
- `SHA256SUMS`: checksums for the published media and build information.
- `BUILD-INFO.txt`: target, source commit, and implementation scope.

## Current limitations

These images contain the current UEFI application at `EFI/BOOT/BOOTX64.EFI`.
The application obtains the UEFI memory map, exits boot services, and enters the
kernel linked into the EFI executable. It is an early bring-up path, not a complete
operating system: there is no separate kernel image loader, general-purpose memory
manager, scheduler, driver stack, or full desktop session yet.

Test the ISO in a UEFI virtual machine first. The IMG is a whole-disk image; writing
it to a physical drive overwrites that drive. Keep important drives disconnected
during early experiments.


## Desktop scope

Boot-media packaging does not imply that the native desktop, Explorer, GPU acceleration, Direct3D compatibility or .NET runtime are present. Their staged design is documented in [Desktop and graphics architecture](DESKTOP-AND-GRAPHICS.md).
