# Native desktop and kernel security boundary

## Current implementation boundary

Oreboot's C3 desktop is a host-tested native renderer prototype. It is not yet a running shell, compositor process, or kernel-integrated desktop. The kernel currently halts after early memory initialization. Keep this distinction visible in release notes.

## Renderer input validation

The renderer accepts caller-owned framebuffer storage and desktop state. Before traversing the fixed window array, it must reject a null state, non-positive screen geometry, negative window counts, and counts above `MAX_WINDOWS`. Rectangle clipping must avoid signed overflow before calculating pixel offsets. The framebuffer owner remains responsible for providing at least `stride_pixels * height` writable pixels.

The renderer must never assume that a non-null pointer is mapped, writable, or large enough. Those are responsibilities of the future display service and memory manager.

## Security architecture gates

1. **Boot contract:** version and validate every BootInfo field; keep firmware-owned and reserved memory out of allocators.
2. **Memory:** build page tables in reserved frames, map kernel text read-only/executable, data read/write/NX, and framebuffer pages with an appropriate device-memory cache policy. Do not enable CR3/NX until all active code, stack, boot data and exception paths are mapped.
3. **Privilege:** install GDT/IDT and exception handlers before enabling interrupts; add timer support before scheduling.
4. **Isolation:** give each process a separate address space, kernel/user privilege separation, guarded user copies, and capability-checked handles.
5. **Syscalls:** validate syscall numbers, pointers, lengths and handles; never trust user-provided structure sizes or offsets.
6. **Drivers:** keep device access behind narrow kernel interfaces; validate all DMA buffers and device-reported lengths.
7. **Updates and packages:** require signed metadata, hash verification, rollback protection and explicit trust roots before installing executable content.

## Native desktop bring-up sequence

1. UEFI loader discovers GOP and records framebuffer base, byte size, resolution, pixels-per-scan-line and pixel format in a versioned BootInfo extension.
2. Kernel validates descriptor arithmetic and confirms the framebuffer range is represented safely in the boot memory map.
3. Memory manager maps the framebuffer with correct cache attributes; no direct dereference of a physical address before mapping.
4. A kernel display service exposes a bounded framebuffer surface to the compositor.
5. C3 renderer gains text/font drawing and a cursor, then runs from a timer-driven compositor loop.
6. Input drivers publish normalized keyboard and pointer events; the shell consumes events through a bounded queue.
7. Explorer and other desktop applications run as isolated user processes, not inside the kernel.

UEFI GOP's `PixelsPerScanLine` may exceed visible horizontal resolution; row addressing must use the stride, not screen width. Pixel formats must be explicitly identified. PixelBltOnly does not provide a linear framebuffer. See the UEFI specification's [Graphics Output Protocol](https://uefi.org/specs/UEFI/2.10/12_Protocols_Console_Support.html#graphics-output-protocol).

## Acceptance criteria

- Invalid state and off-screen geometry cannot cause out-of-bounds array traversal or signed-overflow pixel indexing.
- Host tests cover clipping, stride padding, malformed window counts and tiny framebuffers.
- QEMU/OVMF displays a real framebuffer test pattern after the kernel validates and maps GOP memory.
- A later milestone shows the native shell and compositor on that framebuffer.
- User processes cannot write kernel memory or other processes' surfaces.
- Security claims describe only protections that are active and tested.
