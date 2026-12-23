# 🔌 Application compatibility architecture

Compatibility is a userspace engineering effort. Recognizing an executable header is not equivalent to loading or running an application.

## Shared loader core

`compat/loader-core` recognizes limited little-endian ELF64, PE32+ and Mach-O headers and returns metadata only. It is not an executable loader and must never execute untrusted files.

## Windows compatibility track

A staged Windows path may eventually include:
1. PE32+ validation, section mapping and relocation support.
2. A carefully scoped Win32 API subset and DLL/import resolution.
3. Process/thread, virtual-memory, synchronization and handle semantics.
4. A user-mode graphics compatibility layer.
5. Selected Direct3D API compatibility and shader translation.

Each stage needs isolated tests and a published supported-API matrix. Do not claim broad Windows compatibility from PE parsing alone.

## 🎮 DirectX / Direct3D strategy

DirectX is a family of Windows multimedia APIs. For graphics compatibility, the relevant target is primarily Direct3D (D3D), not a kernel feature. Oreboot should define its own graphics device and compositor interfaces first.

- Start with a simple software renderer and a small native 2D API.
- Add a GPU backend through a documented cross-platform graphics interface, with Vulkan as a candidate where hardware/driver support is available.
- Investigate D3D9/10/11/12 translation projects independently; verify licence, supported features, shader model coverage and maintenance before adopting any code.
- Treat D3D12 as a later and substantial effort: command queues/lists, resource heaps, descriptors, synchronization, shader compilation and DXGI behavior all matter.
- Keep native Oreboot graphics APIs separate from the Windows compatibility adapter.

The Microsoft DirectX-Headers repository provides headers under an MIT licence, but headers alone do not implement Direct3D, its runtime, drivers or GPU support. No DirectX runtime is currently part of Oreboot.

## .NET applications

.NET/C# support is a separate user-mode runtime track. It depends on process/threading, memory, filesystem, timers, synchronization, dynamic loading or NativeAOT, networking and a graphics bridge. It must remain optional so a managed runtime does not inflate the base system image.

## Linux and macOS

Linux: x86_64 ELF and a versioned Linux syscall/library subset.

macOS: x86_64 Mach-O and selected Darwin interfaces as a feasibility study, subject to licensing and technical constraints.

## Execution and isolation policy

Never execute an application merely because its header parses. Process isolation, memory permissions, syscall validation, resource limits, package trust and a security review are prerequisites.

## Milestones

- [x] Shared executable metadata model and limited header recognition.
- [ ] Adversarial parser tests and fuzzing.
- [ ] ELF segment validation and mapping policy.
- [ ] PE sections, relocations, imports and a minimal console API subset.
- [ ] Win32 windowing and shell API subset.
- [ ] Oreboot graphics API and GPU backend.
- [ ] Direct3D translation feasibility prototype.
- [ ] .NET/NativeAOT feasibility prototype.
- [ ] Compatibility fixtures with verified provenance and licences.
