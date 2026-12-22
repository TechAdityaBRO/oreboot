//! Architecture-specific interfaces kept separate from portable kernel code.

pub mod x86_64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Architecture {
    X86_64,
}

/// CPU features reported by a future CPU initialization stage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CpuFeatures {
    pub long_mode: bool,
    pub nx: bool,
    pub apic: bool,
}

impl CpuFeatures {
    /// Unknown is deliberately not equivalent to supported.
    pub const fn unknown() -> Self {
        Self { long_mode: false, nx: false, apic: false }
    }
}
