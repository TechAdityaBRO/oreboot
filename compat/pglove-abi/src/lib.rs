#![no_std]

//! Experimental, metadata-only PGlove application ABI contract.
//!
//! This crate does not launch applications or implement operating-system services.
//! Keep the C layout synchronized with include/oreboot_pglove_abi.h.

pub const ABI_MAJOR: u16 = 0;
pub const ABI_MINOR: u16 = 1;
pub const APP_NAME_CAPACITY: usize = 64;

pub const CAP_FILE_READ: u64 = 1 << 0;
pub const CAP_FILE_WRITE: u64 = 1 << 1;
pub const CAP_NETWORK_CLIENT: u64 = 1 << 2;
pub const CAP_WINDOW_CREATE: u64 = 1 << 3;
pub const CAP_INPUT_EVENTS: u64 = 1 << 4;
pub const CAP_CLIPBOARD_READ: u64 = 1 << 5;
pub const CAP_CLIPBOARD_WRITE: u64 = 1 << 6;
pub const CAP_AUDIO_OUTPUT: u64 = 1 << 7;

pub const KNOWN_CAPABILITIES: u64 = CAP_FILE_READ
    | CAP_FILE_WRITE
    | CAP_NETWORK_CLIENT
    | CAP_WINDOW_CREATE
    | CAP_INPUT_EVENTS
    | CAP_CLIPBOARD_READ
    | CAP_CLIPBOARD_WRITE
    | CAP_AUDIO_OUTPUT;

/// Fixed-layout package metadata. name is a NUL-terminated UTF-8 identifier.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppDescriptor {
    /// Size of this structure as understood by the producer.
    pub struct_size: u32,
    pub abi_major: u16,
    pub abi_minor: u16,
    pub required_capabilities: u64,
    pub optional_capabilities: u64,
    pub name: [u8; APP_NAME_CAPACITY],
}

pub const APP_DESCRIPTOR_SIZE: u32 = core::mem::size_of::<AppDescriptor>() as u32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum DescriptorError {
    TooSmall = 1,
    UnsupportedMajor = 2,
    UnsupportedMinor = 3,
    UnsupportedRequiredCapability = 4,
}

/// Validate metadata only. This does not grant capabilities or start a process.
pub const fn validate_descriptor(
    descriptor: &AppDescriptor,
    supported_capabilities: u64,
) -> Result<(), DescriptorError> {
    if descriptor.struct_size < APP_DESCRIPTOR_SIZE {
        return Err(DescriptorError::TooSmall);
    }
    if descriptor.abi_major != ABI_MAJOR {
        return Err(DescriptorError::UnsupportedMajor);
    }
    if descriptor.abi_minor > ABI_MINOR {
        return Err(DescriptorError::UnsupportedMinor);
    }
    if descriptor.required_capabilities & !supported_capabilities != 0 {
        return Err(DescriptorError::UnsupportedRequiredCapability);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor(required_capabilities: u64) -> AppDescriptor {
        let mut name = [0; APP_NAME_CAPACITY];
        name[..6].copy_from_slice(b"PGlove");
        AppDescriptor {
            struct_size: APP_DESCRIPTOR_SIZE,
            abi_major: ABI_MAJOR,
            abi_minor: ABI_MINOR,
            required_capabilities,
            optional_capabilities: 0,
            name,
        }
    }

    #[test]
    fn descriptor_layout_is_stable_for_x86_64() {
        assert_eq!(core::mem::size_of::<AppDescriptor>(), 88);
        assert_eq!(core::mem::align_of::<AppDescriptor>(), 8);
    }

    #[test]
    fn accepts_supported_requirements() {
        let app = descriptor(CAP_WINDOW_CREATE | CAP_INPUT_EVENTS);
        assert_eq!(validate_descriptor(&app, KNOWN_CAPABILITIES), Ok(()));
    }

    #[test]
    fn rejects_unknown_required_capabilities() {
        let app = descriptor(1 << 63);
        assert_eq!(
            validate_descriptor(&app, KNOWN_CAPABILITIES),
            Err(DescriptorError::UnsupportedRequiredCapability)
        );
    }

    #[test]
    fn rejects_incompatible_versions_and_short_structures() {
        let mut app = descriptor(0);
        app.struct_size = APP_DESCRIPTOR_SIZE - 1;
        assert_eq!(
            validate_descriptor(&app, KNOWN_CAPABILITIES),
            Err(DescriptorError::TooSmall)
        );

        app = descriptor(0);
        app.abi_major = ABI_MAJOR + 1;
        assert_eq!(
            validate_descriptor(&app, KNOWN_CAPABILITIES),
            Err(DescriptorError::UnsupportedMajor)
        );

        app = descriptor(0);
        app.abi_minor = ABI_MINOR + 1;
        assert_eq!(
            validate_descriptor(&app, KNOWN_CAPABILITIES),
            Err(DescriptorError::UnsupportedMinor)
        );
    }
}
