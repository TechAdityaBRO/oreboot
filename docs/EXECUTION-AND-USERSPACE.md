# Oreboot execution stack

## Purpose

This document defines the boundaries between x86-64 CPU entry, the kernel, kernel drivers, system services and desktop applications. It is an architecture contract and implementation plan, not a claim that these components already exist.

## Boot and execution path

UEFI firmware -> Oreboot EFI loader -> x86-64 assembly entry -> Oreboot kernel -> memory/interrupt/scheduler/syscall/driver subsystems -> user-mode service manager -> interactive session.

The processor is physical hardware. Oreboot does not implement a CPU in assembly or bytecode. Assembly is used for architecture-specific entry, interrupt stubs and context switching. The compiler emits native machine code for the kernel and native programs. Bytecode is an optional application-runtime format, not a CPU implementation.

## Component ownership

| Component | Mode | Responsibility | Initial implementation |
|---|---|---|---|
| EFI loader | UEFI application | Load kernel, collect firmware data, exit boot services | Existing Rust UEFI foundation |
| x86-64 entry | Kernel mode | Entry ABI, CPU setup, exception and context-switch stubs | Assembly + small Rust wrappers |
| Oreboot kernel | Kernel mode | Memory, scheduling, syscalls, IPC and security primitives | Continue current Rust no_std kernel; keep ABI language-neutral |
| Oreboot.sys | Kernel mode | Signed, versioned driver module loaded by kernel | Future driver package; not a user process |
| services.exe | User mode | Start, supervise and restart services | Native user-mode service manager |
| explorer.exe | User mode | Desktop shell, taskbar, file manager and session UI | Native C++ desktop process |
| oar.exe | User mode | Oreboot Application Runtime: launch apps, manage packages, expose app APIs | Native executable support first; bytecode VM later |
| oreboot.net.exe | User mode | Network configuration and user-facing network service | Service process using kernel network interfaces |
| desktopc++runtime.exe | User mode / library host | Optional desktop C++ runtime services | Only create a separate process if a real ABI need exists |
| .NET runtime | User mode | Run supported C# applications | Later, after process, memory, filesystem and syscall ABIs stabilize |

A .sys suffix is only a naming convention, not a privilege mechanism. The kernel must validate a driver's format, signature, ABI version, capabilities and requested device access before loading it. Drivers must not be loaded merely because of their filename.

## Kernel/user boundary

The kernel owns privileged mechanisms: physical and virtual memory, address-space isolation, page permissions, interrupts, timers, scheduling, syscall dispatch, process/thread lifecycle, kernel handles and controlled device access.

User-mode services own policy: service startup and health monitoring, networking configuration, desktop session behavior, application launching, package management and runtime hosting.

Services communicate through versioned IPC messages and handles. They do not call kernel internals directly. Every syscall and IPC request must validate lengths, pointers, object rights and caller permissions.

## Native executable and bytecode strategy

1. Native x86-64 executable: choose one format and document relocations, imports, ABI, signing and loader rules before implementing the loader. Do not silently claim Windows PE compatibility.
2. Bytecode: define a separate, versioned OAR bytecode format only when its VM is being built. Validate instruction boundaries, module sizes, imports and resource limits. The VM runs in user mode and receives capabilities through the OAR host.
3. C# support: host a compatible .NET runtime in user space. Do not claim arbitrary .NET assembly support until the runtime and deployment/licensing requirements are selected.
4. C++ desktop programs: compile to native Oreboot executables and link against a stable user-space SDK. A separate desktop C++ runtime process is not required if shared libraries provide the needed runtime.

## Implementation gates

### Gate A — architecture and ABI
- Freeze BootInfo and kernel entry contracts.
- Define process, thread, handle, syscall and IPC structures with explicit versions and fixed-width fields.
- Specify the native executable format and loader validation rules.

### Gate B — safe kernel execution
- Finish production page-table backing and activate paging only with validated mappings.
- Add dedicated exception/fault stacks, double-fault handling, interrupt controller and timer.
- Implement scheduler and context switching with assembly routines covered by QEMU tests.

### Gate C — isolated user mode
- Create per-process address spaces and enter ring 3.
- Implement syscall dispatch, handles, IPC and capability enforcement.
- Launch a minimal statically linked test process and verify that a user fault cannot corrupt the kernel.

### Gate D — system services
- Implement service manager lifecycle and dependency graph.
- Start a small first service set before introducing the desktop shell.
- Keep services restartable and least-privileged.

### Gate E — desktop and runtimes
- Start explorer.exe as an ordinary user process.
- Integrate the OAR v1 bytecode core into a user-mode process host after process loading, syscalls and capability-mediated IPC exist.
- Add network services, C++ SDK/runtime support and .NET hosting as separate, testable projects.

## Security and reliability requirements

- Kernel drivers are privileged code: require signature verification, ABI compatibility checks and least-privilege device capabilities.
- User services run without kernel privileges and receive only the handles/capabilities they need.
- No service is trusted solely by filename or installation path.
- Runtime and package formats must be versioned and reject malformed or oversized inputs.
- QEMU tests must cover boot, user entry, syscall validation, process isolation and fault containment before a gate is marked complete.

## Current status

The repository currently has a Rust no_std x86-64 kernel foundation linked into the UEFI application, validated BootInfo/memory-map handling, a bounded physical frame allocator, page-table algorithms, CPU paging-feature discovery and installed fatal exception handlers. It does not yet have a production page-table store, active CR3 switch, scheduler, user mode, syscall execution path, kernel driver loader, service manager, executable loader, OAR VM, .NET runtime or native Explorer shell. These gates are future work and must not be represented as implemented until code and tests prove them.
