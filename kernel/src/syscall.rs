//! Reserved syscall ABI identifiers. No syscall dispatcher exists yet.

pub const ABI_VERSION: u32 = 1;

/// Published values must never be reused for a different operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u64)]
pub enum SyscallNumber {
    Exit = 0,
    Write = 1,
    Read = 2,
    Open = 3,
    Close = 4,
    Spawn = 5,
    Yield = 6,
}
