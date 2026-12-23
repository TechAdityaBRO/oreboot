# PGlove compatibility architecture

## Purpose and non-goals

This document defines a staged path for PGlove to become a native Oreboot desktop
application. It is an architecture contract and planning document, not a claim that
Oreboot currently runs applications.

The target is a native Oreboot process using documented Oreboot services. It is not
a Windows compatibility trick, a browser-in-a-browser mock, or a bundled remote
desktop session. The design must remain reusable by other third-party applications.

## Repository reality (inspected 2026-12-22)

### Oreboot

**Implemented, but limited**
- The Rust workspace contains oreboot-kernel, oreboot-loader-core, and oreboot-uefi.
- The loader core recognizes limited ELF64, PE32+ and Mach-O64 headers and returns
  metadata only. It does not map or execute programs.
- Kernel modules define descriptive address, process, file, device and syscall types.
  The syscall module reserves identifiers, but no dispatcher is present.
- C kernel ABI code exposes an ABI version and validates memory-region descriptors.
- The UEFI application is a minimal firmware entry point that prints a banner.

**Prototypes**
- The desktop demo is browser-hosted UI, not a native compositor or window server.
- C, Zig and Rust host-side components are early foundations, not a complete driver,
  process, memory or service implementation.

**Not implemented**
- UEFI memory-map capture, ExitBootServices, kernel loading and kernel handoff.
- Physical/virtual memory management, page-table isolation, scheduler and user mode.
- A syscall dispatcher, process loader, VFS, sockets, graphics server or input service.
- A native third-party application runtime or package manager.

### PGlove

**Existing implementations**
- PGlove 1.x uses Tauri 2, Rust and the platform WebView; v1.0.3 is documented as
  the last stable release.
- PGlove 2.x desktop work uses a native C++ CEF host with browser/renderer/GPU
  process architecture and platform-specific Windows, Linux and macOS entry points.
- Android is a Kotlin application using the device-provided Android System WebView.

**Prototypes / incomplete integration**
- The PGlove browser UI is HTML/CSS/JavaScript and is not yet connected to the CEF host.
- The CEF host builds are not proof that tabs, navigation, downloads, bookmarks,
  history, permissions and other browser workflows are complete.
- The Android app is an early single-tab shell and does not have desktop feature parity.

**Not implemented**
- An Oreboot-specific backend, Oreboot app package, or Oreboot-native browser engine.
- A supported CEF target for Oreboot.

## Design principles

1. PGlove is an ordinary user process. It must not link against kernel internals.
2. Kernel mechanisms and userspace policy are separate. Windowing, file pickers and
   network policy are system services exposed through versioned interfaces.
3. All cross-boundary data uses fixed-width types, explicit sizes, version fields and
   documented ownership/lifetime rules.
4. Capability checks are enforced by Oreboot, not trusted solely to app metadata.
5. Unsupported interfaces return explicit errors; no silent host-OS fallback.
6. The ABI is additive within a major version. Breaking changes require a new major.
7. Browser engine code and the PGlove product UI remain separate components.

## 1. Application lifecycle and launch contract

An installed application has a package manifest, executable entry, ABI version
requirement, requested capabilities and resource limits. The system launcher asks
the process service to create an isolated process. The process service validates the
manifest, executable format, architecture, ABI range and policy before execution.

Proposed lifecycle:
- DISCOVERED: package metadata was indexed.
- VALIDATED: signature/trust policy, ABI and executable metadata passed checks.
- CREATED: process object and address space were created.
- STARTING: executable segments and initial stack are being prepared.
- RUNNING: user entry point has been entered.
- EXITED: process terminated and resources are being reclaimed.

These are design states, not current Oreboot process states. The launcher must receive
a structured failure reason when validation or startup fails. No application is
launched merely because the loader recognizes its file header.

## 2. Process creation and termination

Required process-service operations:
- create from an installed package or authorized executable handle;
- assign a unique process identifier and security identity;
- create a private address space and initial thread;
- provide argument and environment blocks with bounded sizes;
- wait for exit and retrieve an exit status;
- request cooperative termination, then enforce policy-controlled termination;
- reclaim handles, mappings and service registrations after exit.

The kernel's current ProcessId and ProcessState are descriptive types only.
A scheduler, thread model, context switching, user-mode transition and process
isolation are prerequisites. A process must not inherit arbitrary parent handles.

## 3. Virtual memory and address spaces

The memory manager must provide:
- isolated per-process virtual address spaces;
- page mapping with read/write/execute permissions and W^X policy;
- guarded user stack and bounded heap mappings;
- demand or eager mapping policy for executable segments;
- shared read-only mappings for approved runtime libraries;
- safe copy-in/copy-out validation for syscall buffers;
- address-space teardown and accounting.

The existing PhysAddr, VirtAddr and PageRegion types do not allocate or map
memory. The boot handoff must first define usable physical memory ranges and ownership.
The executable loader must validate all arithmetic and segment bounds before mapping.

## 4. Filesystem and file-access APIs

The VFS should expose opaque per-process file descriptors, not raw kernel pointers.
The initial API should support open, close, read, write, seek, stat, directory
enumeration and path normalization. Define:
- UTF-8 path encoding and maximum path/component lengths;
- current-directory rules and mount namespace behavior;
- descriptor inheritance and close-on-exec behavior;
- access modes, errors and atomicity guarantees;
- asynchronous I/O only after a stable synchronous contract exists.

PGlove needs profile storage, cache, downloads, import/export and file-picker access.
Browser storage should be sandboxed by application identity and origin/profile policy.
No host filesystem path should be exposed directly to an untrusted page.

## 5. Networking and sockets

A network service must own device access and expose process-scoped socket handles.
The first user API can provide TCP and UDP, DNS resolution, nonblocking mode,
timeouts, polling and explicit error codes. TLS should be provided by a maintained
userspace TLS implementation after entropy, certificate storage and clock services
exist.

PGlove will need DNS, TCP, TLS, HTTP(S), proxy configuration, certificate validation,
WebSocket and download streaming. The OS socket ABI should not bake browser-specific
policy into the kernel. Per-app network permissions and per-origin browser controls
are separate layers.

## 6. Graphics, windows and rendering

The graphics stack should be layered:
1. kernel display driver and framebuffer/GPU device interfaces;
2. compositor/window service in userspace;
3. window protocol for create/destroy, configure, focus and present;
4. shared-memory or buffer-handle transport with explicit synchronization;
5. input event delivery to focused windows.

PGlove needs multiple windows, surfaces, high-DPI scaling, clipboard integration,
cursor shapes, drag/drop and GPU acceleration eventually. Start with a software
renderer and a small window protocol. Do not make the kernel understand browser
widgets or CEF objects.

## 7. Keyboard, mouse and input events

The input service should normalize keyboard, pointer, touch and text-input events.
Events need timestamps, device identity, key/modifier state, pointer coordinates,
focus routing and a defined queue overflow policy. Applications must not read raw
hardware devices directly. PGlove's browser layer maps normalized events into the
engine's platform event model and preserves browser shortcut and accessibility rules.

## 8. Application packaging and installation

Proposed package format (not yet selected): a versioned archive containing:
- manifest with package ID, app version, ABI range and architecture;
- executable and resource files;
- requested capabilities and resource limits;
- publisher identity and signature metadata;
- file hashes and license notices.

Install into a system-managed, read-only package store. Keep mutable profile/cache
data in a per-user application data directory. Updates should be atomic and support
rollback. The package manager must reject path traversal, duplicate/conflicting
entries and invalid signatures according to the configured trust policy.

## 9. Permissions and application security

Capabilities are granted by the system, not by self-declaration. Initial capability
names are identifiers only; no enforcement exists today:
- file read/write scoped to approved directories;
- network client;
- window creation and input events;
- clipboard read/write;
- download destination access;
- audio output.

Use least privilege, deny by default, per-app identity, bounded IPC messages,
validated handles, process isolation, memory protection and explicit user consent
for sensitive operations. The browser additionally needs per-origin permission
prompts, site isolation strategy, download protections and a secure update channel.
Do not claim a Chromium sandbox until the underlying process and security primitives
are implemented and audited.

## 10. Browser-engine integration strategy

### Why the existing CEF host is not a direct Oreboot port

PGlove's current CEF build uses official CEF distributions and platform-specific
native entry points. The current Linux host links X11 and CEF libraries; Windows
uses CEF bootstrap and Windows runtime files; macOS uses Cocoa and helper app bundles.
CEF embeds Chromium's multi-process browser architecture.

Oreboot does not currently provide the operating-system surface Chromium expects:
threads and synchronization, virtual memory, dynamic loading, process creation,
file and socket APIs, clocks, entropy, TLS/certificates, graphics/GPU, input,
font/text facilities, sandbox primitives and a supported CEF toolchain target.
Recompiling CEF for Oreboot is therefore not a realistic short-term task.

### Recommended staged strategy

1. **Separate PGlove product logic from the host.** Define a narrow PGlove platform
   interface for windows, input, files, permissions, clipboard and lifecycle. Keep
   browser policy and UI independent from Win32/X11/Cocoa details.
2. **Build a native Oreboot application shell first.** Use the platform interface
   with a simple test surface and no browser engine. This validates app launch,
   windows, input, storage and IPC independently.
3. **Run an engine feasibility study.** Compare:
   - porting the pinned Chromium/CEF stack (largest OS and maintenance burden);
   - an engine with a more portable Rust-oriented architecture such as Servo
     (different embedding APIs and incomplete web-platform parity must be measured);
   - a WebKit-based port (still requires a substantial platform and graphics port).
4. **Prototype one engine behind an Oreboot engine adapter.** Measure buildability,
   dependency closure, sandbox model, rendering, web-platform coverage, memory use
   and security update cadence before selecting it.
5. **Only after the OS APIs are stable**, consider a CEF-compatible platform layer
   or a native engine backend. Do not bundle desktop CEF binaries or claim CEF
   compatibility before a real target build and runtime tests exist.

A remote browser or host-side browser window can be a development aid, but it is
not the requested native Oreboot application and must not be presented as one.

## 11. Versioning and backwards compatibility

The first app descriptor contract is deliberately experimental (ABI major 0).
It is metadata only; it is not a syscall ABI and cannot launch an application.
Within a major version, new optional fields/capabilities may be added without
changing existing field meanings. Unknown required capabilities must be rejected.
A major-version mismatch must fail closed. Every syscall/service protocol must
later have its own documented version, error namespace, ownership rules and
compatibility tests.

## Integration roadmap and acceptance criteria

### Milestone 1 — stable boot handoff and kernel entry contract
**Prerequisites:** existing UEFI entry proof and freestanding kernel target.

**Deliverables:** versioned boot-info structure, validated memory map, framebuffer/
serial description, explicit ownership and CPU-state contract, kernel image loader,
UEFI ExitBootServices and kernel entry.

**Acceptance:** QEMU UEFI boots the image, validates handoff data, reaches the kernel
entry and prints a deterministic banner; malformed handoff fixtures are rejected.

### Milestone 2 — versioned userspace ABI and syscall foundation
**Prerequisites:** stable kernel entry, exception handling and syscall-capable CPU setup.

**Deliverables:** syscall calling convention, ABI version query, stable number registry,
error model, user-pointer validation rules and host-side ABI layout tests.

**Acceptance:** user-mode test stubs can query ABI version and receive defined errors
for invalid numbers and invalid buffers; ABI layout tests pass on x86_64.

### Milestone 3 — process management, virtual memory and executable loading
**Prerequisites:** physical/virtual memory, page tables, user-mode entry and syscall
foundation.

**Deliverables:** isolated address spaces, threads, scheduler, ELF64 loader, process
lifecycle, handle table and resource limits.

**Acceptance:** two isolated test processes run, communicate only through an explicit
mechanism, and one cannot read or write the other's protected mappings; malformed ELF
fixtures are rejected without entering user code.

### Milestone 4 — filesystem, file descriptors and networking
**Prerequisites:** process isolation, handle table, VFS and device/interrupt foundations.

**Deliverables:** read-only init filesystem first, file descriptors, path policy,
storage driver, socket service, DNS and TCP/UDP interfaces.

**Acceptance:** a user process reads a fixture file, handles permission errors, resolves
a test hostname and completes a loopback socket test.

### Milestone 5 — graphics, window management and input APIs
**Prerequisites:** framebuffer driver, memory sharing, IPC and input drivers.

**Deliverables:** compositor, window protocol, buffer lifecycle, keyboard/pointer
events, clipboard and focus management.

**Acceptance:** a native test app opens a window, draws, receives input and closes
without corrupting another app's surface.

### Milestone 6 — Oreboot application packaging and launcher
**Prerequisites:** executable loader, services, permissions and stable app ABI.

**Deliverables:** signed/verified package manifest, installer, per-app data directories,
launcher integration, update/rollback and uninstall.

**Acceptance:** install, launch, update, roll back and uninstall a test application;
invalid package paths and unauthorized capabilities are rejected.

### Milestone 7 — PGlove platform abstraction and Oreboot backend prototype
**Prerequisites:** milestones 1–6 and PGlove UI/host separation.

**Deliverables:** platform-neutral PGlove interfaces, Oreboot backend for lifecycle,
windows, input, files and permissions, plus a minimal non-browser PGlove shell.

**Acceptance:** PGlove shell installs and launches natively, creates a window, handles
input and stores app data using Oreboot services. No CEF requirement at this milestone.

### Milestone 8 — browser-engine feasibility and native integration
**Prerequisites:** stable graphics, process, filesystem, network, TLS, font, sandbox
and GPU interfaces.

**Deliverables:** engine comparison report, dependency/build prototype, security model,
and one engine adapter prototype selected from evidence.

**Acceptance:** a native Oreboot PGlove build renders a real HTTPS page, passes a
documented browser smoke suite, isolates renderer content, validates certificates,
and has a repeatable engine security-update process. Until then, browser support
remains experimental.

## Current compatibility foundation in this repository

The companion oreboot-pglove-abi crate and C header define a small, versioned
application descriptor and capability identifiers for host-side validation and
cross-language layout checks. They do not implement syscalls, process creation,
capability enforcement, windows, files, sockets or browser execution. The descriptor
is intended to be reviewed before it is frozen as a public ABI.

## Graphics roadmap alignment

PGlove's native graphics/window requirements should follow Oreboot's user-mode compositor and rendering contracts. The long-term Direct3D compatibility adapter is a separate Windows-application compatibility feature, not a prerequisite for PGlove's native backend. See [Desktop and graphics architecture](DESKTOP-AND-GRAPHICS.md) for the proposed compositor, GPU backend, motion and performance boundaries.
