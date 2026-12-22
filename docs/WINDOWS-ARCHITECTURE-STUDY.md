# Windows NT architecture study

## Source assessment

The requested reference, [jkalter11/windows-7-sources](https://github.com/jkalter11/windows-7-sources), is a public repository that describes itself as "Windows 7 Ultimate Kernel Source". Its README contains only that claim and a message urging visitors to download it. The repository has no declared license, only two commits, and its top-level tree contains entries named `bootmgr`, `hiberfil.sys`, and `pagefile.sys` alongside `Windows` and `Boot` directories.

That is not enough provenance to establish that this is authentic Microsoft Windows 7 kernel source. Oreboot will not copy, execute, or depend on its contents. This document uses publicly documented Windows NT architecture concepts as a high-level study reference instead.

## Architectural ideas worth studying

Windows NT is useful as an example of a system with distinct kernel-mode responsibilities and formal interfaces between components. Microsoft documents managers for objects, memory, processes/threads, I/O, Plug and Play, power, configuration, and security. The low-level kernel handles scheduling and interrupt/exception work; the HAL isolates hardware-specific details; drivers implement device-facing functionality.

The design lesson is not to reproduce Windows internals. It is to give each subsystem a clear owner, narrow interfaces, and testable contracts.

## Oreboot mapping

| Windows NT concept | Oreboot direction |
| --- | --- |
| Kernel scheduler and interrupt core | Rust kernel core; minimal x86_64 assembly where required |
| Executive-style managers | Separate Rust kernel subsystems with explicit APIs |
| Object and handle model | Versioned kernel object/handle design, after process isolation exists |
| I/O manager and driver stacks | Device and I/O request interfaces; drivers isolated behind contracts |
| HAL | x86_64 platform abstraction, with firmware details kept out of generic kernel code |
| User/kernel boundary | Validated syscall ABI and process address-space isolation |
| Windowing/graphics subsystem | User-space compositor and UI services, not a dependency of the kernel core |

## Principles to adopt

1. **Subsystem ownership:** memory, process, object, I/O, security, and power responsibilities should not be tangled together.
2. **Stable interfaces:** callers use documented interfaces instead of reaching into another subsystem's private data structures.
3. **Hardware abstraction:** generic kernel code should not assume one motherboard, timer, interrupt controller, or firmware implementation.
4. **Driver boundaries:** drivers should register capabilities and communicate through defined I/O contracts.
5. **Privilege separation:** UI, terminal, and application code belong in user space. Kernel entry points validate all untrusted inputs.
6. **Incremental compatibility:** compatibility layers translate documented application-facing APIs to Oreboot services; they do not become the kernel itself.

## What this does not claim

This is an architecture study, not a source-code port. It does not claim that Oreboot implements Windows managers, Windows driver compatibility, NT object semantics, Win32, or Windows application execution. Those require independent designs, implementations, tests, and careful compatibility work.

## References

- [Microsoft: Kernel-mode driver architecture design guide](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/)
- [Microsoft: Windows kernel-mode executive support library](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/windows-kernel-mode-executive-support-library)
- [Requested repository](https://github.com/jkalter11/windows-7-sources)
