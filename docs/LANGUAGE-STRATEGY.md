# Oreboot language and desktop architecture

## Goal

Oreboot will use several languages where each has a clear responsibility. Multiple languages must not mean multiple competing implementations of the same subsystem. The kernel remains independent from desktop language runtimes.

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

## Desktop composition

The desktop is a user-space application stack:

- **C3 shell:** owns the main desktop experience, shell navigation, taskbar, launcher, and system-level desktop interactions.
- **C++ UI services:** may provide reusable rendering primitives, layout engines, text shaping adapters, or performance-sensitive widgets. These components expose a small stable C ABI where practical.
- **Swift UI modules:** may implement selected higher-level widgets or optional applications. They use Oreboot's own UI service API; they must not assume Apple's AppKit, UIKit, or SwiftUI frameworks exist on Oreboot.
- **Shared UI contract:** all UI modules talk to a documented window/compositor/event API. They do not call kernel internals directly.

Swift and C++ interoperability is available in Swift 5.9 and newer, but its supported feature set and platform toolchain constraints must be checked for the chosen target. Oreboot should initially prefer a small C-compatible boundary between independently built components rather than making the whole desktop depend on Swift/C++ ABI interoperability.

## Python-powered terminal

The planned terminal has two layers:

1. A native terminal application owns the terminal window, keyboard input, text display, scrollback, and terminal protocol.
2. A Python user-space interpreter provides an interactive prompt and scripting environment.

Python is not part of the bare-metal kernel. The first milestone is a host-side prototype of the command environment. A later on-device milestone requires a Python runtime port, memory and filesystem interfaces, process isolation, and a restricted syscall surface. The terminal must not run with kernel privileges.

The Python environment should expose explicit OS commands and APIs rather than silently granting unrestricted access to system internals. Command execution, filesystem access, and process creation must be mediated by user-space permissions and kernel checks.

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

1. Define the compositor/window/event service contract in a language-neutral document.
2. Keep the C3 shell as the first desktop client.
3. Prototype C++ UI primitives behind a C ABI and add tests.
4. Prototype one Swift UI component against the same service contract; verify compiler/runtime support on the target before adding it to default builds.
5. Build a host-side Python terminal/REPL prototype.
6. Port or package a Python runtime only after user-space process, filesystem, and permission services exist.
7. Add cross-language integration tests and document exact toolchain versions.

## Swift platform note

Swift is a general-purpose language with official Linux and Windows toolchains, and Swift supports C++ interoperability. That does not automatically provide SwiftUI on a custom operating system. SwiftUI is an Apple framework; Oreboot would need its own UI APIs and a compatible Swift runtime/toolchain before Swift UI components can run on it.

References:
- [Swift.org](https://www.swift.org/)
- [Swift and C++ interoperability](https://www.swift.org/documentation/cxx-interop/)
- [Swift interoperability support status](https://www.swift.org/documentation/cxx-interop/status/)
- [SwiftUI framework documentation](https://developer.apple.com/documentation/swiftui/)
