# Oreboot boot media

## Automated builds

The workflow at `.github/workflows/release-media.yml` builds x86_64 UEFI media when a
version tag matching `v*` is pushed. It can also be started manually from the Actions tab.

For a tagged release, GitHub Releases receives:

- `.iso`: UEFI El Torito bootable CD/DVD image.
- `.img`: GPT disk image with a FAT32 EFI System Partition.
- `SHA256SUMS`: checksums for the published media and build information.
- `BUILD-INFO.txt`: target, source commit, and scope.

Manual runs upload the same files as a workflow artifact but do not publish a release.

## Create a release

After the workflow is merged and its checks are green:

```sh
git tag -a v0.1.0 -m "Oreboot v0.1.0"
git push origin v0.1.0
```

The tag push triggers the build and release upload. Use a new version tag for each release.

## Important current limitation

These images contain the current UEFI application at `EFI/BOOT/BOOTX64.EFI`. That app
currently prints a firmware-entry banner and returns. It does **not** load the Oreboot
kernel, exit boot services, or transfer control to a kernel. Therefore, these are real
UEFI firmware-entry test images, not a complete bootable Oreboot operating system.

Test the ISO in a UEFI virtual machine first. The IMG is a whole-disk image; writing it
to a physical drive overwrites that drive. Keep important drives disconnected during
early experiments.
