# Architecture lessons and reference study

This document records design lessons from public operating-system repositories. They are references for architecture and engineering practice, not code to copy.

## Reference projects

### GreyXor/Windows-11

Despite its name and README wording, this repository is a fork of Microsoft's historical MS-DOS source repository. Its README identifies the contents as MS-DOS 1.25 and 2.0 historical source, intended for reference and experimentation; it is not the Windows 11 source code or a modern Windows desktop implementation.

Useful lesson: verify repository provenance, actual source contents, and license before treating a project as an implementation reference. For Oreboot's desktop, use familiar desktop interaction patterns as inspiration, but build original UI components, assets, and code.

### apple-open-source/macos and XNU

The macOS source collection includes many distinct system projects. Its XNU README describes a hybrid kernel combining Mach-based subsystems, BSD components, and IOKit driver interfaces. It also separates areas such as bootstrap, syscall libraries, platform-specific code, security, and developer tools.

Lessons for Oreboot:
- Keep kernel subsystems behind explicit interfaces.
- Separate architecture/platform code from portable kernel code.
- Treat drivers, syscalls, security policy, and debugging tools as first-class subsystems.
- Track external dependencies and their versions.
- Do not assume that the open-source portions constitute all of macOS or provide a drop-in macOS compatibility layer.

### torvalds/linux

The Linux repository emphasizes a large, documented subsystem tree, a defined build/configuration process, coding conventions, and a contributor workflow involving review and maintainership. Its README points developers to build requirements, development process, coding style, and subsystem documentation.

Lessons for Oreboot:
- Document subsystem ownership and public interfaces.
- Make changes small enough to review and test.
- Add automated checks and reproducible build instructions.
- Keep configuration separate from build outputs.
- Write tests for interfaces and failure paths, not only happy paths.
- Maintain clear contribution, issue-reporting, and security-reporting guidance.

## Oreboot architecture decisions

Oreboot remains an independent x86_64 operating-system project.

### Kernel (Rust, no_std)

Keep the kernel small and layered:
- boot handoff and architecture initialization
- memory management
- interrupts and timers
- scheduler and process/address-space management
- device and driver interfaces
- filesystem and storage interfaces
- syscall boundary and IPC
- security primitives and audit/debug facilities

Architecture-specific code should live behind narrow interfaces so future platforms do not leak assumptions into generic kernel code.

### Userspace and desktop (C3)

The C3 desktop is userspace software, not part of the kernel:
- desktop/shell: desktop session, launcher, taskbar and system tray state
- desktop/window: window lifecycle, focus, stacking, geometry and decorations
- desktop/input: keyboard and pointer event handling
- desktop/render: compositor and drawing backend
- desktop/widgets: reusable controls and layout primitives
- desktop/apps: first-party utilities such as Files and Settings

These modules must use documented Oreboot userspace APIs for graphics, input, process control, files and IPC. Avoid direct hardware access from the desktop.

### Compatibility strategy

Compatibility belongs in separately scoped userspace layers:
- Linux: ELF loading, Linux syscall ABI, libraries and service expectations.
- Windows: PE loading and selected Win32 APIs.
- macOS: Mach-O and selected Darwin APIs, subject to significant technical and licensing constraints.

Do not promise full compatibility. Define narrow, testable API targets and build compatibility test suites. Virtualization can be a separate later capability; it is not a substitute for a native compatibility ABI.

## Licensing and provenance

Oreboot's existing project license is Apache-2.0. Do not copy source files from the referenced projects into Oreboot without a deliberate license review and attribution plan. Linux is GPL-2.0-only; Apple source components have their own license terms; the GreyXor repository describes its historical MS-DOS contents as MIT-licensed. A repository's overall license does not automatically relicense third-party code it contains.

Prefer original implementations and interface-level learning. Record the provenance and license of every external dependency before adding it.

## Engineering rules adopted

1. No feature is marked complete until its implementation and test evidence exist.
2. Every subsystem gets a short design note and documented public interface.
3. Kernel and userspace boundaries are explicit and versioned.
4. CI should run formatting, static checks, builds, and available tests.
5. Changes should be small, reviewable, and accompanied by test instructions.
6. Keep experimental compatibility work isolated from the core kernel.
