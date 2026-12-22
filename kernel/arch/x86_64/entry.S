/* Minimal x86_64 assembly symbol prototype.
 * This is not yet wired into the UEFI loader or kernel link step.
 */
.section .text
.global oreboot_arch_halt
.type oreboot_arch_halt, @function
oreboot_arch_halt:
    cli
1:
    hlt
    jmp 1b
.size oreboot_arch_halt, .-oreboot_arch_halt
