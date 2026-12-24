//! x86_64 Interrupt Descriptor Table (IDT) descriptor encoding.
//!
//! This module builds IDT data structures and installs fatal CPU-exception gates.
//! External IRQs remain disabled until an interrupt controller and IRQ handlers exist.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GateKind {
    Interrupt,
    Trap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdtError {
    NullHandler,
    NonCanonicalHandler,
    NullCodeSelector,
    InvalidIstIndex,
    InvalidPrivilegeLevel,
    InvalidVector,
}

/// The architectural 16-byte x86_64 IDT gate format.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct IdtGate {
    offset_low: u16,
    selector: u16,
    ist: u8,
    attributes: u8,
    offset_middle: u16,
    offset_high: u32,
    reserved: u32,
}

impl IdtGate {
    pub const MISSING: Self = Self {
        offset_low: 0,
        selector: 0,
        ist: 0,
        attributes: 0,
        offset_middle: 0,
        offset_high: 0,
        reserved: 0,
    };

    /// Creates a present interrupt or trap gate after validating its inputs.
    pub const fn new(
        handler: u64,
        selector: u16,
        ist: u8,
        privilege: u8,
        kind: GateKind,
    ) -> Result<Self, IdtError> {
        if handler == 0 {
            return Err(IdtError::NullHandler);
        }
        if !is_canonical_address(handler) {
            return Err(IdtError::NonCanonicalHandler);
        }
        if selector == 0 {
            return Err(IdtError::NullCodeSelector);
        }
        if ist > 7 {
            return Err(IdtError::InvalidIstIndex);
        }
        if privilege > 3 {
            return Err(IdtError::InvalidPrivilegeLevel);
        }

        let gate_type = match kind {
            GateKind::Interrupt => 0x0E,
            GateKind::Trap => 0x0F,
        };
        let attributes = 0x80 | (privilege << 5) | gate_type;

        Ok(Self {
            offset_low: handler as u16,
            selector,
            ist,
            attributes,
            offset_middle: (handler >> 16) as u16,
            offset_high: (handler >> 32) as u32,
            reserved: 0,
        })
    }

    pub const fn is_present(&self) -> bool {
        self.attributes & 0x80 != 0
    }
}

const fn is_canonical_address(address: u64) -> bool {
    let upper = address >> 48;
    let sign = (address >> 47) & 1;
    if sign == 0 {
        upper == 0
    } else {
        upper == 0xFFFF
    }
}

/// IDTR operand consumed by LIDT. Kept as data until entry stubs are ready.
#[derive(Clone, Copy)]
#[repr(C, packed)]
pub struct Idtr {
    limit: u16,
    base: u64,
}

impl Idtr {
    pub const fn new(base: u64, byte_len: usize) -> Result<Self, IdtError> {
        if byte_len == 0 || byte_len > (u16::MAX as usize) + 1 {
            return Err(IdtError::InvalidVector);
        }
        Ok(Self {
            limit: (byte_len - 1) as u16,
            base,
        })
    }
}

/// A fixed-size, 16-byte-aligned table with 256 architectural vectors.
#[repr(C, align(16))]
pub struct Idt {
    entries: [IdtGate; 256],
}

impl Idt {
    pub const fn new() -> Self {
        Self { entries: [IdtGate::MISSING; 256] }
    }

    pub fn set(&mut self, vector: u8, gate: IdtGate) {
        self.entries[vector as usize] = gate;
    }

    pub const fn byte_len() -> usize {
        core::mem::size_of::<Self>()
    }

    pub fn descriptor(&self) -> Result<Idtr, IdtError> {
        Idtr::new(self as *const Self as u64, Self::byte_len())
    }
}

impl Default for Idt {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{GateKind, Idt, IdtError, IdtGate, Idtr};

    #[test]
    fn gate_has_architectural_size() {
        assert_eq!(core::mem::size_of::<IdtGate>(), 16);
    }

    #[test]
    fn table_has_256_entries_and_alignment() {
        assert_eq!(Idt::byte_len(), 4096);
        assert_eq!(core::mem::align_of::<Idt>(), 16);
    }

    #[test]
    fn builds_present_interrupt_and_trap_gates() {
        let interrupt = IdtGate::new(
            0xFFFF_8000_1234_5678, 0x08, 0, 0, GateKind::Interrupt,
        ).unwrap();
        let trap = IdtGate::new(
            0xFFFF_8000_1234_5678, 0x08, 1, 3, GateKind::Trap,
        ).unwrap();
        assert!(interrupt.is_present());
        assert!(trap.is_present());
    }

    #[test]
    fn rejects_invalid_handler_and_selector() {
        assert_eq!(
            IdtGate::new(0, 0x08, 0, 0, GateKind::Interrupt).err(),
            Some(IdtError::NullHandler)
        );
        assert_eq!(
            IdtGate::new(0x0001_8000_0000_0000, 0x08, 0, 0, GateKind::Interrupt).err(),
            Some(IdtError::NonCanonicalHandler)
        );
        assert_eq!(
            IdtGate::new(0x1000, 0, 0, 0, GateKind::Interrupt).err(),
            Some(IdtError::NullCodeSelector)
        );
    }

    #[test]
    fn rejects_invalid_ist_and_privilege() {
        assert_eq!(
            IdtGate::new(0x1000, 0x08, 8, 0, GateKind::Interrupt).err(),
            Some(IdtError::InvalidIstIndex)
        );
        assert_eq!(
            IdtGate::new(0x1000, 0x08, 0, 4, GateKind::Interrupt).err(),
            Some(IdtError::InvalidPrivilegeLevel)
        );
    }

    #[test]
    fn idtr_limit_is_table_size_minus_one() {
        let descriptor = Idtr::new(0x1000, 4096).unwrap();
        let raw = unsafe {
            core::slice::from_raw_parts(
                &descriptor as *const Idtr as *const u8,
                core::mem::size_of::<Idtr>(),
            )
        };
        assert_eq!(u16::from_ne_bytes([raw[0], raw[1]]), 4095);
        assert_eq!(u64::from_ne_bytes(raw[2..10].try_into().unwrap()), 0x1000);
    }

    #[test]
    fn rejects_empty_or_oversized_idtr() {
        assert_eq!(Idtr::new(0x1000, 0).err(), Some(IdtError::InvalidVector));
        assert_eq!(Idtr::new(0x1000, 65537).err(), Some(IdtError::InvalidVector));
    }
}


// CPU exceptions use a normalized stack frame: every stub places a vector
// and an error-code slot before entering the common register-saving path.
#[cfg(any(target_os = "none", target_os = "uefi"))]
core::arch::global_asm!(r#"
.macro OREBOOT_ISR_NOERR n
.global oreboot_isr_\n
oreboot_isr_\n:
    push 0
    push \n
    jmp oreboot_isr_common
.endm

.macro OREBOOT_ISR_ERR n
.global oreboot_isr_\n
oreboot_isr_\n:
    push \n
    jmp oreboot_isr_common
.endm

OREBOOT_ISR_NOERR 0
OREBOOT_ISR_NOERR 1
OREBOOT_ISR_NOERR 2
OREBOOT_ISR_NOERR 3
OREBOOT_ISR_NOERR 4
OREBOOT_ISR_NOERR 5
OREBOOT_ISR_NOERR 6
OREBOOT_ISR_NOERR 7
OREBOOT_ISR_ERR   8
OREBOOT_ISR_NOERR 9
OREBOOT_ISR_ERR   10
OREBOOT_ISR_ERR   11
OREBOOT_ISR_ERR   12
OREBOOT_ISR_ERR   13
OREBOOT_ISR_ERR   14
OREBOOT_ISR_NOERR 15
OREBOOT_ISR_NOERR 16
OREBOOT_ISR_ERR   17
OREBOOT_ISR_NOERR 18
OREBOOT_ISR_NOERR 19
OREBOOT_ISR_NOERR 20
OREBOOT_ISR_ERR   21
OREBOOT_ISR_NOERR 22
OREBOOT_ISR_NOERR 23
OREBOOT_ISR_NOERR 24
OREBOOT_ISR_NOERR 25
OREBOOT_ISR_NOERR 26
OREBOOT_ISR_NOERR 27
OREBOOT_ISR_NOERR 28
OREBOOT_ISR_ERR   29
OREBOOT_ISR_ERR   30
OREBOOT_ISR_NOERR 31

.global oreboot_isr_common
oreboot_isr_common:
    cli
    cld
    push rax
    push rbx
    push rcx
    push rdx
    push rbp
    push rsi
    push rdi
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
    mov rdi, rsp
    lea rax, [rip + oreboot_exception_dispatch]
    and rsp, -16
    call rax
1:
    cli
    hlt
    jmp 1b
"#);

#[cfg(any(target_os = "none", target_os = "uefi"))]
#[repr(C)]
struct ExceptionFrame {
    r15: u64,
    r14: u64,
    r13: u64,
    r12: u64,
    r11: u64,
    r10: u64,
    r9: u64,
    r8: u64,
    rdi: u64,
    rsi: u64,
    rbp: u64,
    rdx: u64,
    rcx: u64,
    rbx: u64,
    rax: u64,
    vector: u64,
    error_code: u64,
    instruction_pointer: u64,
    code_segment: u64,
    flags: u64,
}

#[cfg(any(target_os = "none", target_os = "uefi"))]
extern "C" {
    fn oreboot_isr_0();
    fn oreboot_isr_1();
    fn oreboot_isr_2();
    fn oreboot_isr_3();
    fn oreboot_isr_4();
    fn oreboot_isr_5();
    fn oreboot_isr_6();
    fn oreboot_isr_7();
    fn oreboot_isr_8();
    fn oreboot_isr_9();
    fn oreboot_isr_10();
    fn oreboot_isr_11();
    fn oreboot_isr_12();
    fn oreboot_isr_13();
    fn oreboot_isr_14();
    fn oreboot_isr_15();
    fn oreboot_isr_16();
    fn oreboot_isr_17();
    fn oreboot_isr_18();
    fn oreboot_isr_19();
    fn oreboot_isr_20();
    fn oreboot_isr_21();
    fn oreboot_isr_22();
    fn oreboot_isr_23();
    fn oreboot_isr_24();
    fn oreboot_isr_25();
    fn oreboot_isr_26();
    fn oreboot_isr_27();
    fn oreboot_isr_28();
    fn oreboot_isr_29();
    fn oreboot_isr_30();
    fn oreboot_isr_31();
}

#[cfg(any(target_os = "none", target_os = "uefi"))]
static mut EXCEPTION_IDT: Idt = Idt::new();

/// Installs fatal CPU-exception gates and loads the IDTR.
///
/// External IRQs remain disabled; this is deliberately not a timer or
/// scheduler implementation. The current firmware code segment is reused.
#[cfg(any(target_os = "none", target_os = "uefi"))]
///
/// # Safety
/// Must run once at CPL0 before enabling interrupts. The current UEFI code
/// segment and kernel stack must remain valid for the lifetime of the IDT.
pub unsafe fn install_exception_handlers() -> Result<(), IdtError> {
    use core::arch::asm;

    // Keep maskable interrupts disabled until an IRQ controller and handlers exist.
    unsafe { asm!("cli", options(nomem, nostack, preserves_flags)); }

    let selector: u16;
    unsafe {
        asm!("mov {0:x}, cs", out(reg) selector, options(nomem, nostack, preserves_flags));
    }

    let handlers: [usize; 32] = [
        oreboot_isr_0 as *const () as usize, oreboot_isr_1 as *const () as usize,
        oreboot_isr_2 as *const () as usize, oreboot_isr_3 as *const () as usize,
        oreboot_isr_4 as *const () as usize, oreboot_isr_5 as *const () as usize,
        oreboot_isr_6 as *const () as usize, oreboot_isr_7 as *const () as usize,
        oreboot_isr_8 as *const () as usize, oreboot_isr_9 as *const () as usize,
        oreboot_isr_10 as *const () as usize, oreboot_isr_11 as *const () as usize,
        oreboot_isr_12 as *const () as usize, oreboot_isr_13 as *const () as usize,
        oreboot_isr_14 as *const () as usize, oreboot_isr_15 as *const () as usize,
        oreboot_isr_16 as *const () as usize, oreboot_isr_17 as *const () as usize,
        oreboot_isr_18 as *const () as usize, oreboot_isr_19 as *const () as usize,
        oreboot_isr_20 as *const () as usize, oreboot_isr_21 as *const () as usize,
        oreboot_isr_22 as *const () as usize, oreboot_isr_23 as *const () as usize,
        oreboot_isr_24 as *const () as usize, oreboot_isr_25 as *const () as usize,
        oreboot_isr_26 as *const () as usize, oreboot_isr_27 as *const () as usize,
        oreboot_isr_28 as *const () as usize, oreboot_isr_29 as *const () as usize,
        oreboot_isr_30 as *const () as usize, oreboot_isr_31 as *const () as usize,
    ];

    let table = unsafe { &mut *core::ptr::addr_of_mut!(EXCEPTION_IDT) };
    for (vector, handler) in handlers.iter().enumerate() {
        let gate = IdtGate::new(
            *handler as u64,
            selector,
            0,
            0,
            GateKind::Interrupt,
        )?;
        table.set(vector as u8, gate);
    }

    let descriptor = table.descriptor()?;
    unsafe {
        asm!(
            "lidt [{}]",
            in(reg) &descriptor,
            options(readonly, nostack, preserves_flags),
        );
    }
    Ok(())
}

#[cfg(any(target_os = "none", target_os = "uefi"))]
#[no_mangle]
extern "C" fn oreboot_exception_dispatch(frame: *const ExceptionFrame) -> ! {
    // The assembly entry owns this stack frame and never returns from it.
    let frame = unsafe { &*frame };
    let serial = crate::arch::x86_64::SerialPort::com1();
    let ready = serial.initialize();
    exception_write(&serial, ready, "OREBOOT: CPU exception vector=");
    exception_write_number(&serial, ready, frame.vector);
    exception_write(&serial, ready, " error=");
    exception_write_number(&serial, ready, frame.error_code);
    exception_write(&serial, ready, " rip=");
    exception_write_hex(&serial, ready, frame.instruction_pointer);
    exception_write(&serial, ready, "\n");
    loop {
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)); }
    }
}

#[cfg(any(target_os = "none", target_os = "uefi"))]
fn exception_write(
    serial: &crate::arch::x86_64::SerialPort,
    ready: bool,
    text: &str,
) {
    for byte in text.bytes() {
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") 0xE9u16,
                in("al") byte,
                options(nomem, nostack, preserves_flags),
            );
        }
    }
    if ready {
        let _ = serial.write_str(text);
    }
}

#[cfg(any(target_os = "none", target_os = "uefi"))]
fn exception_write_number(
    serial: &crate::arch::x86_64::SerialPort,
    ready: bool,
    mut value: u64,
) {
    let mut bytes = [0u8; 20];
    let mut cursor = bytes.len();
    loop {
        cursor -= 1;
        bytes[cursor] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 { break; }
    }
    if let Ok(text) = core::str::from_utf8(&bytes[cursor..]) {
        exception_write(serial, ready, text);
    }
}

#[cfg(any(target_os = "none", target_os = "uefi"))]
fn exception_write_hex(
    serial: &crate::arch::x86_64::SerialPort,
    ready: bool,
    value: u64,
) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut bytes = [b'0'; 18];
    bytes[0] = b'0';
    bytes[1] = b'x';
    for index in 0..16 {
        bytes[2 + index] = HEX[((value >> ((15 - index) * 4)) & 0xf) as usize];
    }
    if let Ok(text) = core::str::from_utf8(&bytes) {
        exception_write(serial, ready, text);
    }
}
