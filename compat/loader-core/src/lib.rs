#![no_std]
//! Bounded executable-header recognition for compatibility research.
//!
//! This crate reports limited metadata only. It does not map segments, resolve
//! imports, execute code, emulate syscalls, or establish that a file is safe.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExecutableFormat { Elf64, Pe32Plus, MachO64 }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Machine { X86_64, Aarch64, Other(u32) }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExecutableMetadata {
    pub format: ExecutableFormat,
    pub machine: Machine,
    /// ELF virtual entry address; PE entry RVA; zero when not parsed.
    pub entry: u64,
    pub header_size: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseError {
    Truncated,
    BadMagic,
    UnsupportedClass,
    UnsupportedEndian,
    InvalidHeader,
}

fn u16le(b: &[u8], o: usize) -> Result<u16, ParseError> {
    let s = b.get(o..o + 2).ok_or(ParseError::Truncated)?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}
fn u32le(b: &[u8], o: usize) -> Result<u32, ParseError> {
    let s = b.get(o..o + 4).ok_or(ParseError::Truncated)?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn u64le(b: &[u8], o: usize) -> Result<u64, ParseError> {
    let s = b.get(o..o + 8).ok_or(ParseError::Truncated)?;
    Ok(u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}
fn machine16(v: u16) -> Machine {
    match v { 0x003e | 0x8664 => Machine::X86_64, 0x00b7 | 0xaa64 => Machine::Aarch64, n => Machine::Other(n as u32) }
}
fn machine32(v: u32) -> Machine {
    match v { 0x0100_0007 | 0x003e | 0x8664 => Machine::X86_64, 0x0100_000c | 0x00b7 | 0xaa64 => Machine::Aarch64, n => Machine::Other(n) }
}

/// Recognize a supported little-endian 64-bit executable header.
pub fn inspect(bytes: &[u8]) -> Result<ExecutableMetadata, ParseError> {
    if bytes.starts_with(b"\x7FELF") { return inspect_elf64(bytes); }
    if bytes.starts_with(b"MZ") { return inspect_pe32_plus(bytes); }
    if bytes.starts_with(b"\xCF\xFA\xED\xFE") { return inspect_macho64(bytes); }
    Err(ParseError::BadMagic)
}

fn inspect_elf64(b: &[u8]) -> Result<ExecutableMetadata, ParseError> {
    if b.len() < 64 { return Err(ParseError::Truncated); }
    if b[4] != 2 { return Err(ParseError::UnsupportedClass); }
    if b[5] != 1 { return Err(ParseError::UnsupportedEndian); }
    if b[6] != 1 { return Err(ParseError::InvalidHeader); }
    let size = u16le(b, 52)?;
    if size < 64 { return Err(ParseError::InvalidHeader); }
    Ok(ExecutableMetadata {
        format: ExecutableFormat::Elf64,
        machine: machine16(u16le(b, 18)?),
        entry: u64le(b, 24)?,
        header_size: size as u32,
    })
}

fn inspect_pe32_plus(b: &[u8]) -> Result<ExecutableMetadata, ParseError> {
    let pe = u32le(b, 0x3c)? as usize;
    let signature_end = pe.checked_add(24).ok_or(ParseError::InvalidHeader)?;
    if b.len() < signature_end { return Err(ParseError::Truncated); }
    if b.get(pe..pe + 4) != Some(b"PE\0\0") { return Err(ParseError::BadMagic); }
    let coff = pe + 4;
    let machine = machine16(u16le(b, coff)?);
    let optional_size = u16le(b, coff + 16)? as usize;
    let optional = coff + 20;
    let optional_end = optional.checked_add(optional_size).ok_or(ParseError::InvalidHeader)?;
    if optional_end > b.len() { return Err(ParseError::Truncated); }
    if optional_size < 0x70 || u16le(b, optional)? != 0x020b {
        return Err(ParseError::UnsupportedClass);
    }
    Ok(ExecutableMetadata {
        format: ExecutableFormat::Pe32Plus,
        machine,
        entry: u32le(b, optional + 16)? as u64,
        header_size: (optional_size + 24) as u32,
    })
}

fn inspect_macho64(b: &[u8]) -> Result<ExecutableMetadata, ParseError> {
    if b.len() < 32 { return Err(ParseError::Truncated); }
    let cpu = u32le(b, 4)?;
    let commands = u32le(b, 16)?;
    let command_bytes = u32le(b, 20)?;
    let end = 32usize.checked_add(command_bytes as usize).ok_or(ParseError::InvalidHeader)?;
    if end > b.len() || commands > command_bytes / 8 {
        return Err(ParseError::InvalidHeader);
    }
    Ok(ExecutableMetadata {
        format: ExecutableFormat::MachO64,
        machine: machine32(cpu),
        entry: 0,
        header_size: 32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_short_dos_header() {
        assert_eq!(inspect(b"MZ"), Err(ParseError::Truncated));
    }

    #[test]
    fn rejects_unknown_magic() {
        assert_eq!(inspect(b"not an executable"), Err(ParseError::BadMagic));
    }
}
