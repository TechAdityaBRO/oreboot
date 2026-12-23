//! Early x86_64 UART diagnostics.
//!
//! COM1 is initialized for 38400 8N1. Writes use a bounded transmitter-ready
//! poll so missing or wedged UART hardware cannot hang kernel startup.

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
