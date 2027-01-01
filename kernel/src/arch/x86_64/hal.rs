//! Minimal x86_64 HAL discovery adapter.
//!
//! This reports architectural CPU capabilities through CPUID only. It does
//! not enable interrupts, program an APIC, alter control registers, or claim
//! that the imported LiberNT HAL is built into Oreboot.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CpuIdentity {
    pub vendor: [u8; 12],
    pub max_basic_leaf: u32,
    pub max_extended_leaf: u32,
    pub apic: bool,
    pub nx: bool,
    pub physical_address_bits: u8,
}

impl CpuIdentity {
    pub fn discover() -> Self {
        // CPUID is available in x86_64 mode. Leaf availability is checked
        // before reading optional feature leaves.
        // SAFETY: CPUID is a non-privileged architectural instruction.
        let basic = unsafe { core::arch::x86_64::__cpuid(0) };
        let mut vendor = [0u8; 12];
        vendor[0..4].copy_from_slice(&basic.ebx.to_le_bytes());
        vendor[4..8].copy_from_slice(&basic.edx.to_le_bytes());
        vendor[8..12].copy_from_slice(&basic.ecx.to_le_bytes());
        let feature = if basic.eax >= 1 {
            // SAFETY: leaf 1 is within the maximum basic leaf.
            unsafe { core::arch::x86_64::__cpuid(1) }
        } else { core::arch::x86_64::CpuidResult { eax: 0, ebx: 0, ecx: 0, edx: 0 } };
        // SAFETY: querying the maximum extended leaf is always permitted.
        let extended = unsafe { core::arch::x86_64::__cpuid(0x8000_0000) };
        let ext_features = if extended.eax >= 0x8000_0001 {
            // SAFETY: leaf 0x80000001 is advertised above.
            unsafe { core::arch::x86_64::__cpuid(0x8000_0001) }
        } else { core::arch::x86_64::CpuidResult { eax: 0, ebx: 0, ecx: 0, edx: 0 } };
        let address = if extended.eax >= 0x8000_0008 {
            // SAFETY: leaf 0x80000008 is advertised above.
            unsafe { core::arch::x86_64::__cpuid(0x8000_0008) }.eax as u8
        } else { 0 };
        Self {
            vendor,
            max_basic_leaf: basic.eax,
            max_extended_leaf: extended.eax,
            apic: feature.edx & (1 << 9) != 0,
            nx: ext_features.edx & (1 << 20) != 0,
            physical_address_bits: address,
        }
    }

    pub fn vendor_str(&self) -> &str {
        core::str::from_utf8(&self.vendor).unwrap_or("unknown CPU")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_field_is_exactly_the_cpuid_vendor_width() {
        let identity = CpuIdentity {
            vendor: *b"GenuineIntel",
            max_basic_leaf: 1,
            max_extended_leaf: 0x8000_0008,
            apic: true,
            nx: true,
            physical_address_bits: 48,
        };
        assert_eq!(identity.vendor_str(), "GenuineIntel");
        assert!(identity.apic && identity.nx);
        assert_eq!(identity.physical_address_bits, 48);
    }
}
