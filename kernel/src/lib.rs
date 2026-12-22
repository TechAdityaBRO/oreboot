#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! Oreboot's early kernel foundation.
//!
//! This crate is intentionally a library at this stage. Boot entry, memory
//! initialization, interrupt handling and hardware drivers will be introduced
//! in separate, testable milestones.

/// Kernel version exposed to early diagnostics and boot code.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A small placeholder for the kernel's future initialization sequence.
pub fn version() -> &'static str {
    VERSION
}
