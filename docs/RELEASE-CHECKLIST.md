# Oreboot release readiness

This checklist is the release gate for an **early x86_64 UEFI bring-up build**. It must not be used to imply that Oreboot is a complete desktop operating system.

## 1. Source and CI

- [ ] Confirm the release commit is the intended commit on `main`.
- [ ] Confirm the **Oreboot checks** workflow succeeds for that exact commit.
- [ ] Confirm **Build Oreboot boot media** succeeds for that exact commit.
- [ ] Review failed, skipped, or cancelled jobs; do not treat a partially green run as a pass.
- [ ] Record the source commit SHA in the release notes.

## 2. Boot validation

- [ ] Download the ISO from the candidate GitHub Release.
- [ ] Verify the ISO against the published `SHA256SUMS`.
- [ ] Boot the ISO in QEMU with OVMF/UEFI firmware.
- [ ] Confirm the expected UEFI-to-kernel handoff and early memory initialization diagnostics.
- [ ] Save the QEMU command, firmware version, and relevant serial/debug output with the release test record.
- [ ] Treat physical-machine testing as a separate compatibility result; QEMU success is not proof of support for every motherboard, CPU, or GPU.

## 3. Release assets

- [ ] Confirm the release contains the x86_64 UEFI `.iso` and GPT/FAT32 `.img`.
- [ ] Confirm `SHA256SUMS` and `BUILD-INFO.txt` are attached.
- [ ] Recompute checksums after download and compare them with the published file.
- [ ] Confirm the build information names the same source commit as the release tag.
- [ ] Confirm the version tag points to the intended commit and is not being reused for different content.

## 4. Documentation and announcement

- [ ] Link the boot instructions and known limitations from the release notes.
- [ ] State that this is an experimental bring-up image, not a general-purpose desktop OS.
- [ ] List the tested environment(s) and clearly separate tested hardware from untested hardware.
- [ ] Do not advertise a native desktop, scheduler, user mode, broad driver support, networking, storage, or third-party application support unless those features have been implemented and tested.
- [ ] Include a warning that writing the whole-disk `.img` overwrites the selected drive. Recommend VM testing first and backups before any physical-media experiment.

## 5. Post-publication smoke check

- [ ] Open the public release page in a signed-out/private browser session.
- [ ] Confirm all expected assets are downloadable.
- [ ] Download at least the ISO and verify its checksum.
- [ ] Record any known issue and publish a correction rather than silently replacing a published version.

## Release decision

A release is ready only when the applicable items above have evidence recorded. If a required CI job or boot test fails, hold the release and fix the underlying issue. Do not check items merely because a workflow exists.

## Current implementation boundary

The current image starts the UEFI application, exits boot services, and enters the kernel linked into the EFI executable. The kernel performs early boot and memory-management smoke tests, then halts. A separate kernel image loader, active production page tables, interrupt/timer path, scheduler, userspace, full driver stack, filesystem, networking stack, and native desktop session are not yet available. Consult [Kernel architecture](KERNEL-ARCHITECTURE.md), [Roadmap](ROADMAP.md), and [Boot media](BOOT-MEDIA.md) for the current status.
