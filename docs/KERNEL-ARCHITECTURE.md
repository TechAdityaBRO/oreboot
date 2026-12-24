# Kernel architecture and Milestone 2 status

## Implemented foundations

- Rust `no_std` x86_64 kernel entry linked into the current UEFI application.
- Versioned BootInfo contract and UEFI memory-map handoff after ExitBootServices.
- Allocation-free validation of memory-map metadata and EFI descriptor prefixes, respecting the firmware descriptor stride.
- Strict region checks for alignment, page-count multiplication, address overflow and overlapping descriptors.
- Memory classification that admits only ConventionalMemory to the physical allocator. Loader, boot-services, runtime, ACPI reclaimable, MMIO and unknown types remain unavailable.
- Fixed-capacity 4 KiB physical frame allocator with allocation tracking, release/reuse and double-release rejection.
- Kernel startup initializes the allocator and performs an allocate/release smoke test without dereferencing the returned physical address.
- Bounded COM1 serial output with a UART-presence probe, alongside QEMU debugcon diagnostics.
- Four-level x86_64 page-table algorithms for 4 KiB map, unmap and translation, with effective permission checks and host-side tests.
- Read-only CPU paging-feature discovery for NX support, EFER.NXE state, physical-address width and CR4.LA57 state.
- A loaded x86_64 IDT for CPU exception vectors 0–31, with assembly entry stubs that normalize error-code frames, save general-purpose registers, and report the vector, error code and instruction pointer over debugcon/COM1 before halting. The current firmware code selector is reused; maskable interrupts remain disabled.

## Explicit limitations

The current UEFI application still links the kernel into the EFI executable; there is no separate kernel image loader.

The physical allocator is fixed-capacity and single-core. It does not provide locking, SMP safety, a kernel heap or a production physical-memory direct map. Kernel code, static allocator storage, the BootInfo object and the memory-map buffer remain reserved because they are held in UEFI loader-code/data allocations; this policy is conservative and intentionally does not reclaim those descriptors.

The page-table algorithms use a `PageTableStore` contract. A production store that safely maps physical page-table frames into writable kernel virtual memory has not yet been implemented. Oreboot does not load CR3, enable NX, create user address spaces or enforce page permissions at runtime. No claim of active virtual-memory protection should be made yet.

The early kernel still halts after initialization. Fatal CPU exceptions now have an installed IDT and diagnostic entry path, but this is not a general interrupt subsystem: external IRQs, an APIC/PIC driver, timer delivery, interrupt-safe scheduling and recovery are not implemented. Scheduling, user mode, syscalls, process isolation, storage/network drivers and the native desktop are not integrated into the running kernel.

## Boot and diagnostics

The QEMU/OVMF workflow verifies the linked UEFI handoff, BootInfo and memory-map validation, physical allocator initialization, a frame allocation/release cycle, and serial/debugcon diagnostics. Host-side Rust tests exercise malformed maps, frame allocator behavior and four-level page-table algorithms.

A successful QEMU smoke test does not establish compatibility with all UEFI firmware or physical AM5 motherboards.

## Kernel responsibilities

1. Architecture entry, CPU feature policy and platform abstraction.
2. Physical/virtual memory management and page permissions.
3. Interrupts, exceptions and timers.
4. Scheduler, threads and isolated process address spaces.
5. Syscall ABI, handles and IPC.
6. Driver/device interfaces and storage/network foundations.
7. Security primitives, auditing and resource accounting.

## Desktop and graphics are user space

The kernel should provide mechanisms: memory, scheduling, handles, IPC and device access. The compositor, Explorer shell, graphics API translation, .NET runtime and applications belong in user space. GPU drivers may require privileged components, but desktop policy and UI must not run in the kernel.

## Development order

1. Keep host-side C/Rust/Zig prototypes checked by CI.
2. Preserve and validate the BootInfo ABI and memory ownership contract.
3. Finish a production page-table store and safely establish required kernel mappings.
4. Activate four-level paging only after validating CPU state and preserving the executing kernel, stack and boot structures.
5. Extend the fatal CPU-exception path with dedicated fault stacks and robust double-fault handling; add an interrupt controller and timer only after IRQ routing and acknowledgement are implemented.
6. Add scheduler, user-mode transition, syscalls and process isolation.
7. Add filesystem, IPC and driver services.
8. Only then build the native compositor, shell and applications.

No milestone is complete without implementation evidence and reproducible tests.
