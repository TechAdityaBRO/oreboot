//! Early x86_64 architecture support and UART diagnostics.
//!
//! COM1 is initialized for 38400 8N1. Writes use a bounded transmitter-ready
//! poll so missing or wedged UART hardware cannot hang kernel startup.

pub mod hal;
pub mod idt;

const COM1_BASE: u16 = 0x3F8;
const TX_READY: u8 = 1 << 5;
const POLL_LIMIT: usize = 1_000_000;

#[derive(Clone, Copy)]
pub struct SerialPort {
    base: u16,
}

impl SerialPort {
    pub const fn com1() -> Self {
        Self { base: COM1_BASE }
    }

    pub const fn new(base: u16) -> Self {
        Self { base }
    }

    pub fn initialize(&self) -> bool {
        // Probe the 16550 scratch register before enabling serial output.
        // SAFETY: the scratch register is at offset 7 on a 16550-compatible UART.
        unsafe {
            outb(self.base + 7, 0xA5);
            if inb(self.base + 7) != 0xA5 {
                return false;
            }
            outb(self.base + 7, 0x5A);
            if inb(self.base + 7) != 0x5A {
                return false;
            }
        }

        // SAFETY: standard 16550 UART register programming on the selected I/O port.
        unsafe {
            outb(self.base + 1, 0x00); // Disable UART interrupts.
            outb(self.base + 3, 0x80); // Enable divisor latch.
            outb(self.base, 0x03); // Divisor low: 38400 baud.
            outb(self.base + 1, 0x00); // Divisor high.
            outb(self.base + 3, 0x03); // 8 data bits, no parity, one stop bit.
            outb(self.base + 2, 0xC7); // Enable and clear FIFO.
            outb(self.base + 4, 0x0B); // DTR, RTS and OUT2.
        }
        true
    }

    /// Returns false if the transmitter does not become ready within the bound.
    pub fn write_byte(&self, byte: u8) -> bool {
        for _ in 0..POLL_LIMIT {
            // SAFETY: reading the UART line-status register.
            if unsafe { inb(self.base + 5) } & TX_READY != 0 {
                // SAFETY: transmitter-ready was observed immediately above.
                unsafe { outb(self.base, byte) };
                return true;
            }
            core::hint::spin_loop();
        }
        false
    }

    /// Writes UTF-8 bytes, translating LF to CRLF for serial terminals.
    pub fn write_str(&self, message: &str) -> bool {
        for byte in message.bytes() {
            if byte == b'\n' && !self.write_byte(b'\r') {
                return false;
            }
            if !self.write_byte(byte) {
                return false;
            }
        }
        true
    }
}

unsafe fn outb(port: u16, value: u8) {
    // SAFETY: caller owns the selected UART port and register operation.
    unsafe {
        core::arch::asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags),
        );
    }
}

unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: caller owns the selected UART port and register operation.
    unsafe {
        core::arch::asm!(
            "in al, dx",
            in("dx") port,
            out("al") value,
            options(nomem, nostack, preserves_flags),
        );
    }
    value
}

/// Detects paging capabilities without enabling any feature.
///
/// # Safety
/// Must execute at CPL0 because the routine reads CR4 and the EFER MSR.
pub unsafe fn detect_paging_features(
) -> Result<crate::memory::paging::PagingFeatures, crate::memory::paging::PagingError> {
    use crate::memory::paging::{PagingError, PagingFeatures};

    // SAFETY: CPUID is available in x86_64 long mode.
    let max_extended = unsafe { core::arch::x86_64::__cpuid(0x8000_0000) }.eax;
    if max_extended < 0x8000_0008 {
        return Err(PagingError::UnsupportedPhysicalAddressWidth);
    }

    // SAFETY: the extended CPUID leaves are guarded by the maximum-leaf check.
    let extended_features = unsafe { core::arch::x86_64::__cpuid(0x8000_0001) };
    let address_width = unsafe { core::arch::x86_64::__cpuid(0x8000_0008) }.eax as u8;
    let nx_supported = extended_features.edx & (1 << 20) != 0;

    let efer: u64;
    let cr4: u64;
    // SAFETY: CPL0 is required to read EFER and CR4 on x86_64.
    unsafe {
        let low: u32;
        let high: u32;
        core::arch::asm!(
            "rdmsr",
            in("ecx") 0xC000_0080u32,
            out("eax") low,
            out("edx") high,
            options(nomem, nostack),
        );
        efer = ((high as u64) << 32) | low as u64;
        core::arch::asm!(
            "mov {}, cr4",
            out(reg) cr4,
            options(nomem, nostack, preserves_flags),
        );
    }

    let features = PagingFeatures {
        nx_enabled: nx_supported && (efer & (1 << 11) != 0),
        five_level_active: cr4 & (1 << 12) != 0,
        physical_address_bits: address_width,
    };
    features.validate()?;
    Ok(features)
}

/// Extracts the physical root-table address from a CR3 value.
///
/// The low 12 bits are deliberately ignored because they contain PCID or
/// cache-control metadata, depending on the active CR4 configuration. Reserved
/// address bits are rejected instead of silently truncated.
pub fn decode_cr3_root(
    cr3: u64,
    physical_address_bits: u8,
) -> Result<crate::memory::PhysAddr, crate::memory::paging::PagingError> {
    use crate::memory::{paging::PagingError, PhysAddr};

    if !(32..=52).contains(&physical_address_bits) {
        return Err(PagingError::UnsupportedPhysicalAddressWidth);
    }

    let address_mask =
        ((1u64 << physical_address_bits) - 1) & !0xfff;
    if cr3 & !(address_mask | 0xfff) != 0 {
        return Err(PagingError::InvalidRoot);
    }

    let root = cr3 & address_mask;
    if root == 0 {
        return Err(PagingError::InvalidRoot);
    }
    Ok(PhysAddr(root))
}

/// Reads the currently active four-level paging root without changing CR3.
///
/// # Safety
/// Must execute at CPL0. The caller must have already established that
/// four-level paging is active and provide the CPU's physical-address width.
pub unsafe fn read_active_page_table_root(
    physical_address_bits: u8,
) -> Result<crate::memory::PhysAddr, crate::memory::paging::PagingError> {
    let cr3: u64;
    // SAFETY: the function contract requires CPL0.
    unsafe {
        core::arch::asm!(
            "mov {}, cr3",
            out(reg) cr3,
            options(nomem, nostack, preserves_flags),
        );
    }
    decode_cr3_root(cr3, physical_address_bits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{paging::PagingError, PhysAddr};

    #[test]
    fn decodes_cr3_root_while_ignoring_low_control_bits() {
        assert_eq!(
            decode_cr3_root(0x1234_5000 | 0xabc, 36),
            Ok(PhysAddr(0x1234_5000))
        );
    }

    #[test]
    fn rejects_zero_root_and_reserved_address_bits() {
        assert_eq!(decode_cr3_root(0xabc, 36), Err(PagingError::InvalidRoot));
        assert_eq!(
            decode_cr3_root(1u64 << 40, 36),
            Err(PagingError::InvalidRoot)
        );
    }

    #[test]
    fn rejects_unsupported_physical_address_width() {
        assert_eq!(
            decode_cr3_root(0x1000, 53),
            Err(PagingError::UnsupportedPhysicalAddressWidth)
        );
    }
}
