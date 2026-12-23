# 🖥️ Oreboot desktop, Explorer and graphics architecture

> **Status:** design proposal. The components below are planned; this document does not claim they already exist.

## ✨ Product direction

Oreboot should feel familiar to users of modern Windows desktops while remaining an independent, compact operating system. Use an original Oreboot visual identity and original implementations.

Design references:
- Fluent-style hierarchy, clear surfaces, accessible controls and sensible spacing.
- Oreboot Dock: launcher on the left, app icons centered, system status/tray on the right.
- Subtle motion, with reduced-motion and low-power modes built in from the start.

## 🧭 System layout

```mermaid
flowchart TD
  K[Kernel: memory, processes, IPC, drivers] --> S[User-mode system services]
  S --> G[Graphics and window services]
  G --> C[Compositor and input routing]
  C --> E[Oreboot Explorer shell]
  E --> A[Files, Settings, Terminal, Task Manager]
  G --> W[Direct3D compatibility adapter - future]
  S --> N[Optional .NET runtime - future]
  N --> A
```

The kernel provides mechanisms. The compositor, Explorer, graphics translation and managed runtime are user-space components.

## 📁 Oreboot Explorer

Explorer is both a native file manager and the eventual shell process inspired by the responsibilities commonly associated with Windows `explorer.exe`. It is not a copy of Microsoft's executable or source.

### File manager scope
- Multi-tab file browsing, breadcrumb/address navigation and search.
- Sidebar for mounted volumes, home, recent locations and pinned folders.
- List/grid views, sorting, file properties and safe previews.
- Context menus, keyboard shortcuts, drag-and-drop and accessibility.
- Per-app file permissions and clear error reporting.

### Shell scope
- Desktop surface and icons.
- Dock/taskbar, app switching and window controls.
- Launcher/search, notification center and system tray.
- Session lifecycle and shell restart independent of the kernel.

Keep file browsing separable from shell/session management so either can be restarted without destabilizing the OS.

## 🎮 Graphics and DirectX

DirectX is not a single graphics driver. Direct3D is a Windows graphics API family; Oreboot needs its own graphics contracts first.

### Proposed stack

1. **Display/device boundary:** kernel driver interfaces and validated buffer handles.
2. **Compositor:** user-mode windows, surfaces, focus, input routing and presentation.
3. **Native rendering API:** small Oreboot 2D API with a software renderer as the baseline.
4. **GPU backend:** optional Vulkan backend where hardware and drivers support it.
5. **Compatibility adapter:** future Direct3D translation layer mapping selected D3D calls and shaders to Oreboot graphics services.

Direct3D 12 support is a long-term compatibility project. It requires substantially more than headers: command submission, resource management, descriptors, synchronization, shader compilation, DXGI-related behavior and a compatible GPU backend. Begin with a documented feature subset and tests, not a claim of full DX12 support.

Microsoft's DirectX-Headers repository is MIT-licensed. Headers are useful for interface definitions but do not supply a Direct3D runtime, driver or implementation. Any translation project must be assessed separately for licence, dependencies, security and maintenance.

## 🧰 .NET / C#

.NET is optional user-space application infrastructure, not the kernel or the base shell requirement.

Prerequisites include process isolation, virtual memory, threading, synchronization, files, timers, dynamic loading or NativeAOT deployment, networking and graphics/window APIs. Start with a host-side feasibility prototype and a minimal native Oreboot app before attempting a port.

Keep the runtime out of the default minimal installation. Measure cold start, resident memory, package size and idle CPU use. Prefer trimmed deployments and NativeAOT where the workload and platform support it; preserve native apps for constrained hardware.

## 🎞️ Motion and visual design

Motion should communicate state, not decorate every pixel.

| Interaction | Suggested behavior |
|---|---|
| Window open/close | Short scale/fade transition |
| Dock hover | Small icon lift or highlight |
| Menus | Brief opacity/position transition |
| Window snap | Preview outline, then immediate placement |
| File operations | Progress animation with clear cancellation |
| Notifications | Brief slide-in, pause, then dismiss |

### Performance and accessibility rules
- Never block input, scheduling or compositor presentation for animation.
- Use VSync/frame pacing and redraw only damaged regions.
- Avoid continuous animation when the desktop is idle.
- Use GPU acceleration when available; provide software and reduced-effects fallbacks.
- Respect reduced-motion preferences, high contrast, scaling and keyboard navigation.
- Avoid mandatory blur/transparency until alpha blending and compositor support are real.

## ⚡ Performance targets to measure

Do not invent minimum RAM or CPU requirements before a working system exists. Establish baselines on QEMU and physical hardware, then publish:
- idle RAM and CPU wakeups;
- boot-to-shell time;
- app cold/warm launch time;
- compositor frame pacing and dropped frames;
- Explorer memory use with small and large directories;
- GPU/CPU usage with effects on and off.

Keep services lazy-started, caches bounded, background indexing optional, and expensive previews on demand.

## 🔐 Security boundaries

Explorer and applications must use file-service handles, not raw device access. The compositor validates surface ownership and bounds. Graphics translation and managed runtimes are untrusted user-space components. Package signatures, process isolation, capability permissions and resource limits are prerequisites before third-party apps can run.

## 🧪 Delivery order

1. Finish boot, memory, process and syscall foundations.
2. Bring up display/input services and software compositor.
3. Implement native window protocol and basic 2D rendering.
4. Build Explorer file manager and shell as separate modules.
5. Add measured animation, accessibility and reduced-effects controls.
6. Add optional GPU backend and benchmark it.
7. Prototype Direct3D translation against a small, published feature subset.
8. Prototype optional .NET/NativeAOT application support.
9. Expand only when compatibility tests and security review pass.

## 📚 References

- [Microsoft DirectX-Headers](https://github.com/microsoft/DirectX-Headers) — MIT-licensed headers; not a runtime.
- [Microsoft DirectX 12 overview](https://www.nvidia.com/en-us/geforce/technologies/dx12/) — user-provided graphics reference.
- [ReactOS](https://github.com/reactos/reactos) — architecture reference; GPL-2.0 licensing must be respected.
- [Microsoft .NET Native AOT](https://learn.microsoft.com/dotnet/core/deploying/native-aot/) — deployment model to evaluate, not an OS porting shortcut.
