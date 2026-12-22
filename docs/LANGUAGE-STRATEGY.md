# Oreboot language and desktop architecture

## Goal

Oreboot uses several languages where each has a clear responsibility. Multiple languages must not mean multiple competing implementations of the same subsystem. The kernel remains independent from desktop language runtimes.

## Language ownership

| Language | Primary responsibility | Runs where |
| --- | --- | --- |
| Rust | Kernel core, memory/process foundations, safe system services, boot code | Kernel and selected user-space services |
| x86_64 assembly | Small CPU-specific entry, interrupt, and context-transition routines | Kernel/boot boundary |
| C | Hardware-facing interfaces and selected low-level libraries/drivers where needed | Kernel or user space, by explicit contract |
| C++ | Selected UI infrastructure, rendering helpers, and performance-sensitive desktop components | User space |
| C3 | Main Oreboot desktop shell, window/taskbar/launcher experience, first-party UI | User space |
| Swift | Selected optional UI components and app-facing interface modules | User space, once runtime/toolchain support is ready |
| Python | Interactive terminal environment, scripting, automation, and developer tools | User space / host-side tools initially |

## Implemented source prototypes

The repository now contains real starter implementations in these languages:

- Rust: existing `kernel/` and `boot/uefi/` foundations.
- C3: existing shell and theme state in `desktop/src/`.
- C: `desktop/c/ui_abi.c` implements ABI version and rectangle validation helpers.
- C++: `desktop/cpp/window_manager.cpp` implements a small host-side window-state manager.
- Swift: `desktop/swift/AccentComponent.swift` exports a tiny C-callable accent-color component.
- Python: `terminal/src/main.py` implements a restricted host-side command loop with unit tests.

These prototypes are not yet linked into a bootable desktop. In particular, there is no compositor, graphics driver, input stack, window IPC service, Swift runtime port, or on-device Python runtime.

## Desktop composition

The desktop is a user-space application stack:

- **C3 shell:** owns the main desktop experience, shell navigation, taskbar, launcher, and system-level desktop interactions.
- **C ABI:** provides small stable data types and helper functions between independently built modules.
- **C++ UI services:** may provide reusable rendering primitives, layout engines, text shaping adapters, or performance-sensitive widgets.
- **Swift UI modules:** may implement selected higher-level widgets or optional applications. They use Oreboot's own UI service API; they must not assume Apple's AppKit, UIKit, or SwiftUI frameworks exist on Oreboot.
- **Shared UI contract:** all UI modules talk to a documented window/compositor/event API. They do not call kernel internals directly.

Swift and C++ interoperability is available in Swift 5.9 and newer, but its supported feature set and platform toolchain constraints must be checked for the chosen target. Oreboot initially prefers a small C-compatible boundary between independently built components.

## Python-powered terminal

The terminal has two planned layers:

1. A native terminal application owns the terminal window, keyboard input, text display, scrollback, and terminal protocol.
2. A Python user-space interpreter provides an interactive prompt and scripting environment.

The current Python command loop is a host-side prototype. It exposes only a small set of built-in commands and does not launch arbitrary host processes. A later on-device milestone requires a Python runtime port, memory and filesystem interfaces, process isolation, and a restricted syscall surface. The terminal must not run with kernel privileges.

## ABI and safety rules

- Kernel ABI is versioned and language-neutral.
- User-space modules communicate through documented syscalls or stable service IPC.
- Cross-language plugin boundaries use opaque handles, fixed-width integers, explicit buffer lengths, and documented ownership/lifetime rules.
- Do not pass language-runtime objects, exceptions, C++ STL containers, or Swift-specific types across the kernel ABI.
- C++ exceptions must not cross a C ABI boundary.
- Swift reference counting and runtime requirements must be handled entirely in user space.
- Python object references never cross into the kernel; data is copied or described through validated buffers.
- UI crashes must not crash the kernel.

## Staged implementation

1. Define and version the compositor/window/event service contract.
2. Keep the C3 shell as the first desktop client.
3. Add tests and CI for C and C++ UI primitives.
4. Prototype Swift UI components against the same service contract; verify compiler/runtime support on the target before adding them to default builds.
5. Expand the host-side Python terminal/REPL prototype.
6. Port or package a Python runtime only after user-space process, filesystem, and permission services exist.
7. Add cross-language integration tests and document exact toolchain versions.

## Swift platform note

Swift is a general-purpose language with official Linux and Windows toolchains, and Swift supports C++ interoperability. That does not automatically provide SwiftUI on a custom operating system. SwiftUI is an Apple framework; Oreboot would need its own UI APIs and a compatible Swift runtime/toolchain before Swift UI components can run on it.

References:
- [Swift.org](https://www.swift.org/)
- [Swift and C++ interoperability](https://www.swift.org/documentation/cxx-interop/)
- [Swift interoperability support status](https://www.swift.org/documentation/cxx-interop/status/)
- [SwiftUI framework documentation](https://developer.apple.com/documentation/swiftui/)
