//! Address and region types. No mapping or allocation occurs in this module.

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct PhysAddr(pub u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct VirtAddr(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageRegion {
    pub start: VirtAddr,
    pub page_count: u64,
}

impl PageRegion {
    pub const fn is_empty(self) -> bool {
        self.page_count == 0
    }
}
