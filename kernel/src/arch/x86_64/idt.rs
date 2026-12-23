//! x86_64 Interrupt Descriptor Table (IDT) descriptor encoding.
//!
//! This module builds and validates IDT data structures. It deliberately does
//! not execute LIDT or install interrupt stubs; those require a complete,
//! audited exception/interrupt entry and stack contract first.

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
