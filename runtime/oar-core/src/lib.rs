#![no_std]
//! Bounded, allocation-free OAR bytecode validation and execution core.
//!
//! This is a user-space runtime core prototype. It does not enter ring 3,
//! load executable files, perform syscalls, or grant host capabilities.

#[cfg(test)]
extern crate std;

pub const MAGIC: &[u8; 4] = b"OAR\0";
pub const FORMAT_VERSION: u16 = 1;
pub const HEADER_LEN: usize = 12;
pub const MAX_CODE_BYTES: usize = 4096;
pub const STACK_CAPACITY: usize = 64;

const OP_HALT: u8 = 0x00;
const OP_PUSH_I64: u8 = 0x01;
const OP_ADD: u8 = 0x02;
const OP_SUB: u8 = 0x03;
const OP_MUL: u8 = 0x04;
const OP_DUP: u8 = 0x05;
const OP_DROP: u8 = 0x06;
const OP_EQ: u8 = 0x07;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trap {
    BadMagic,
    UnsupportedVersion,
    UnsupportedFlags,
    CodeTooLarge,
    TruncatedHeader,
    InvalidInstructionCount,
    UnknownOpcode,
    TruncatedOperand,
    TrailingBytes,
    MissingHalt,
    HaltNotLast,
    StackOverflow,
    StackUnderflow,
    FuelExhausted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Execution {
    pub result: Option<i64>,
    pub instructions_executed: u32,
    pub final_stack_depth: usize,
}

/// Validate and execute one complete OAR v1 module.
///
/// Header layout: magic[4], version:u16 LE, flags:u16 LE,
/// instruction_count:u32 LE, followed by bytecode.
/// All modules are bounded and the interpreter performs no allocation,
/// filesystem access, host calls, or implicit I/O.
pub fn execute(module: &[u8], fuel: u32) -> Result<Execution, Trap> {
    let (code, instruction_count) = validate(module)?;
    let mut stack = [0i64; STACK_CAPACITY];
    let mut depth = 0usize;
    let mut pc = 0usize;
    let mut executed = 0u32;

    while executed < instruction_count {
        if executed >= fuel {
            return Err(Trap::FuelExhausted);
        }
        let opcode = code[pc];
        pc += 1;
        executed += 1;

        match opcode {
            OP_HALT => {
                return Ok(Execution {
                    result: if depth == 0 { None } else { Some(stack[depth - 1]) },
                    instructions_executed: executed,
                    final_stack_depth: depth,
                });
            }
            OP_PUSH_I64 => {
                let value = i64::from_le_bytes([
                    code[pc], code[pc + 1], code[pc + 2], code[pc + 3],
                    code[pc + 4], code[pc + 5], code[pc + 6], code[pc + 7],
                ]);
                pc += 8;
                push(&mut stack, &mut depth, value)?;
            }
            OP_ADD | OP_SUB | OP_MUL | OP_EQ => {
                if depth < 2 {
                    return Err(Trap::StackUnderflow);
                }
                let right = stack[depth - 1];
                let left = stack[depth - 2];
                depth -= 1;
                stack[depth - 1] = match opcode {
                    OP_ADD => left.wrapping_add(right),
                    OP_SUB => left.wrapping_sub(right),
                    OP_MUL => left.wrapping_mul(right),
                    OP_EQ => if left == right { 1 } else { 0 },
                    _ => unreachable!(),
                };
            }
            OP_DUP => {
                if depth == 0 {
                    return Err(Trap::StackUnderflow);
                }
                let value = stack[depth - 1];
                push(&mut stack, &mut depth, value)?;
            }
            OP_DROP => {
                if depth == 0 {
                    return Err(Trap::StackUnderflow);
                }
                depth -= 1;
            }
            _ => return Err(Trap::UnknownOpcode),
        }
    }

    Err(Trap::MissingHalt)
}

/// Validate the full instruction stream before executing any instruction.
pub fn validate(module: &[u8]) -> Result<(&[u8], u32), Trap> {
    if module.len() < HEADER_LEN {
        return Err(Trap::TruncatedHeader);
    }
    if &module[0..4] != MAGIC {
        return Err(Trap::BadMagic);
    }
    let version = u16::from_le_bytes([module[4], module[5]]);
    if version != FORMAT_VERSION {
        return Err(Trap::UnsupportedVersion);
    }
    let flags = u16::from_le_bytes([module[6], module[7]]);
    if flags != 0 {
        return Err(Trap::UnsupportedFlags);
    }
    let count = u32::from_le_bytes([module[8], module[9], module[10], module[11]]);
    if count == 0 {
        return Err(Trap::InvalidInstructionCount);
    }

    let code = &module[HEADER_LEN..];
    if code.len() > MAX_CODE_BYTES {
        return Err(Trap::CodeTooLarge);
    }
    // Every instruction occupies at least one byte. Reject impossible counts
    // before decoding so malformed headers cannot change the reported error
    // depending on which opcode happens to appear first.
    if u64::from(count) > code.len() as u64 {
        return Err(Trap::InvalidInstructionCount);
    }

    let mut pc = 0usize;
    let mut saw_halt = false;
    for index in 0..count {
        let opcode = *code.get(pc).ok_or(Trap::InvalidInstructionCount)?;
        pc += 1;
        match opcode {
            OP_HALT => {
                if index + 1 != count {
                    return Err(Trap::HaltNotLast);
                }
                saw_halt = true;
            }
            OP_PUSH_I64 => {
                if code.len().saturating_sub(pc) < 8 {
                    return Err(Trap::TruncatedOperand);
                }
                pc += 8;
            }
            OP_ADD | OP_SUB | OP_MUL | OP_DUP | OP_DROP | OP_EQ => {}
            _ => return Err(Trap::UnknownOpcode),
        }
    }
    if pc != code.len() {
        return Err(Trap::TrailingBytes);
    }
    if !saw_halt {
        return Err(Trap::MissingHalt);
    }
    Ok((code, count))
}

fn push(stack: &mut [i64; STACK_CAPACITY], depth: &mut usize, value: i64) -> Result<(), Trap> {
    if *depth == STACK_CAPACITY {
        return Err(Trap::StackOverflow);
    }
    stack[*depth] = value;
    *depth += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(code: &[u8], count: u32) -> std::vec::Vec<u8> {
        let mut bytes = std::vec::Vec::from(*MAGIC);
        bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(code);
        bytes
    }

    fn push_i64(code: &mut std::vec::Vec<u8>, value: i64) {
        code.push(OP_PUSH_I64);
        code.extend_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn executes_arithmetic_and_returns_top_value() {
        let mut code = std::vec::Vec::new();
        push_i64(&mut code, 19);
        push_i64(&mut code, 23);
        code.extend_from_slice(&[OP_ADD, OP_HALT]);
        let result = execute(&module(&code, 4), 4).unwrap();
        assert_eq!(result.result, Some(42));
        assert_eq!(result.final_stack_depth, 1);
        assert_eq!(result.instructions_executed, 4);
    }

    #[test]
    fn rejects_unknown_opcode_before_execution() {
        assert_eq!(validate(&module(&[0xff, OP_HALT], 2)), Err(Trap::UnknownOpcode));
    }

    #[test]
    fn rejects_truncated_immediate() {
        assert_eq!(validate(&module(&[OP_PUSH_I64, 1, OP_HALT], 2)), Err(Trap::TruncatedOperand));
    }

    #[test]
    fn enforces_fuel_budget() {
        let mut code = std::vec::Vec::new();
        push_i64(&mut code, 7);
        code.extend_from_slice(&[OP_DUP, OP_HALT]);
        assert_eq!(execute(&module(&code, 3), 1), Err(Trap::FuelExhausted));
    }

    #[test]
    fn traps_on_stack_underflow() {
        assert_eq!(execute(&module(&[OP_ADD, OP_HALT], 2), 2), Err(Trap::StackUnderflow));
    }

    #[test]
    fn rejects_halt_before_end() {
        assert_eq!(validate(&module(&[OP_HALT, OP_HALT], 2)), Err(Trap::HaltNotLast));
    }

    #[test]
    fn rejects_unsupported_flags() {
        let mut bytes = module(&[OP_HALT], 1);
        bytes[6] = 1;
        assert_eq!(validate(&bytes), Err(Trap::UnsupportedFlags));
    }

    #[test]
    fn equality_produces_integer_boolean() {
        let mut code = std::vec::Vec::new();
        push_i64(&mut code, 5);
        push_i64(&mut code, 5);
        code.extend_from_slice(&[OP_EQ, OP_HALT]);
        assert_eq!(execute(&module(&code, 4), 4).unwrap().result, Some(1));
    }
}
