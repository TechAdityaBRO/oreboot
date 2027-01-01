use oreboot_oar_core::{execute, validate, Trap, FORMAT_VERSION, HEADER_LEN, MAGIC};

const HALT: u8 = 0x00;
const PUSH_I64: u8 = 0x01;
const ADD: u8 = 0x02;

fn module(code: &[u8], instruction_count: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(HEADER_LEN + code.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&instruction_count.to_le_bytes());
    bytes.extend_from_slice(code);
    bytes
}

fn push_i64(code: &mut Vec<u8>, value: i64) {
    code.push(PUSH_I64);
    code.extend_from_slice(&value.to_le_bytes());
}

#[test]
fn rejects_instruction_count_larger_than_stream() {
    assert_eq!(
        validate(&module(&[HALT], 2)),
        Err(Trap::InvalidInstructionCount)
    );
}

#[test]
fn rejects_trailing_bytes_after_declared_program() {
    assert_eq!(
        validate(&module(&[HALT, 0xAA], 1)),
        Err(Trap::TrailingBytes)
    );
}

#[test]
fn enforces_maximum_code_size_before_decoding() {
    let code = vec![HALT; oreboot_oar_core::MAX_CODE_BYTES + 1];
    assert_eq!(validate(&module(&code, 1)), Err(Trap::CodeTooLarge));
}

#[test]
fn arithmetic_has_explicit_wrapping_semantics() {
    let mut code = Vec::new();
    push_i64(&mut code, i64::MAX);
    push_i64(&mut code, 1);
    code.extend_from_slice(&[ADD, HALT]);
    let execution = execute(&module(&code, 4), 4).unwrap();
    assert_eq!(execution.result, Some(i64::MIN));
}

#[test]
fn stack_limit_is_enforced() {
    let mut code = Vec::new();
    for _ in 0..=oreboot_oar_core::STACK_CAPACITY {
        push_i64(&mut code, 1);
    }
    code.push(HALT);
    let count = (oreboot_oar_core::STACK_CAPACITY + 2) as u32;
    assert_eq!(
        execute(&module(&code, count), count),
        Err(Trap::StackOverflow)
    );
}
