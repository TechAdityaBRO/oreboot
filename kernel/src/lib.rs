#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! Early x86_64 kernel foundation. Interfaces are not yet wired to hardware.

pub mod arch;
pub mod driver;
pub mod fs;
pub mod memory;
pub mod process;
pub mod syscall;

/// Kernel version exposed to early diagnostics and boot code.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const fn version() -> &'static str {
    VERSION
}
