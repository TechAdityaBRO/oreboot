//! Runtime x86-64 CPU identification. No AM5-specific assumptions are required.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Vendor {
    Amd,
    Intel,
    Other([u8; 12]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CpuInfo {
    pub vendor: Vendor,
    pub family: u16,
    pub model: u8,
    pub stepping: u8,
    pub long_mode: bool,
    pub nx: bool,
    pub apic: bool,
}

/// Reads architectural CPUID leaves available on x86-64 processors.
pub fn detect() -> CpuInfo {
    // SAFETY: CPUID is available on all x86-64 CPUs.
    let basic = unsafe { core::arch::x86_64::__cpuid(0) };
    let mut vendor_id = [0u8; 12];
    vendor_id[0..4].copy_from_slice(&basic.ebx.to_le_bytes());
    vendor_id[4..8].copy_from_slice(&basic.edx.to_le_bytes());
    vendor_id[8..12].copy_from_slice(&basic.ecx.to_le_bytes());
    let vendor = match &vendor_id {
        b"AuthenticAMD" => Vendor::Amd,
        b"GenuineIntel" => Vendor::Intel,
        _ => Vendor::Other(vendor_id),
    };

    // SAFETY: leaf 1 is supported when the maximum basic leaf is at least 1.
    let leaf1 = if basic.eax >= 1 {
        unsafe { core::arch::x86_64::__cpuid(1) }
    } else {
        unsafe { core::arch::x86_64::__cpuid(0) }
    };
    let base_family = ((leaf1.eax >> 8) & 0x0f) as u16;
    let base_model = ((leaf1.eax >> 4) & 0x0f) as u8;
    let extended_family = ((leaf1.eax >> 20) & 0xff) as u16;
    let extended_model = ((leaf1.eax >> 16) & 0x0f) as u8;
    let family = if base_family == 0x0f {
        base_family + extended_family
    } else {
        base_family
    };
    let model = if base_family == 0x06 || base_family == 0x0f {
        (extended_model << 4) | base_model
    } else {
        base_model
    };

    // SAFETY: querying the maximum extended leaf is supported by CPUID.
    let extended_max = unsafe { core::arch::x86_64::__cpuid(0x8000_0000) }.eax;
    let extended = if extended_max >= 0x8000_0001 {
        // SAFETY: the maximum extended leaf confirms this leaf exists.
        unsafe { core::arch::x86_64::__cpuid(0x8000_0001) }
    } else {
        unsafe { core::arch::x86_64::__cpuid(0) }
    };

    CpuInfo {
        vendor,
        family,
        model,
        stepping: (leaf1.eax & 0x0f) as u8,
        long_mode: extended.edx & (1 << 29) != 0,
        nx: extended.edx & (1 << 20) != 0,
        apic: leaf1.edx & (1 << 9) != 0,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn decodes_extended_amd_family_and_model() {
        let eax = (0x0f << 8) | (0x02 << 20) | (0x03 << 16) | (0x0a << 4) | 1;
        let base_family = ((eax >> 8) & 0x0f) as u16;
        let extended_family = ((eax >> 20) & 0xff) as u16;
        let base_model = ((eax >> 4) & 0x0f) as u8;
        let extended_model = ((eax >> 16) & 0x0f) as u8;
        assert_eq!(base_family + extended_family, 0x11);
        assert_eq!((extended_model << 4) | base_model, 0x3a);
    }
}
