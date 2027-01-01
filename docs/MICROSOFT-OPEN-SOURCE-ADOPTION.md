# Microsoft open-source projects: Oreboot adoption plan

This document identifies upstream projects to study for Oreboot's native desktop
and application ecosystem. It does not claim Windows binaries or Windows APIs
already run on Oreboot.

## Selected references

| Project | Useful ideas | Reuse boundary |
|---|---|---|
| [Windows Calculator](https://github.com/microsoft/calculator) | Standard, scientific and programmer modes; history, memory, unit conversion and keyboard-first interaction | MIT-licensed upstream, but the app targets Windows 11/UWP and uses Windows SDK and XAML tooling. Do not import Windows-only dependencies. Build a native Oreboot calculator after the app and UI APIs stabilize. |
| [Windows Terminal](https://github.com/microsoft/terminal) | Tabs, profiles, split panes, scrollback, keyboard navigation, accessibility and terminal rendering | MIT-licensed upstream, but the app depends on Windows console APIs, Windows packaging and platform components. Build an Oreboot-native terminal over Oreboot process and PTY APIs. |
| [Fluent UI](https://developer.microsoft.com/en-us/fluentui) | Visual hierarchy, spacing, accessible controls, keyboard focus and restrained motion | Use as a design reference first. Review exact package and dependency licences before source reuse. |

## Oreboot implementation order

1. Keep the kernel graphics boundary limited to validated buffers and memory
   ownership. The safe software surface added here is host-testable and does
   not map physical framebuffer memory.
2. Build the compositor, window protocol, input routing and font/text support
   in user space before attempting a full shell.
3. Keep OAR as a bounded, allocation-free bytecode core. New edge tests cover
   malformed streams, code-size limits, stack limits and wrapping arithmetic.
4. Add an OAR process host and package loader only after address spaces,
   process lifecycle, syscalls, IPC and capability checks exist.
5. Build native Oreboot versions of Calculator and Terminal after the app ABI
   and windowing APIs stabilize. Consider .NET/NativeAOT later as an optional
   user-space runtime, never as a kernel dependency.

## Explicit non-goals

- No Windows executable or MSIX compatibility claim.
- No UWP, WinUI, Win32, Direct3D or .NET runtime port.
- No physical framebuffer writes before page-table mapping and cache policy
  are implemented.
- No user-mode app launch before process isolation and syscalls are real.

## Licensing

The Windows Calculator and Windows Terminal repositories identify their
licences as MIT. Preserve upstream copyright and licence notices if code is
ever reused. Fluent UI is listed as a design reference; review the specific
package and dependency licences before copying source.
