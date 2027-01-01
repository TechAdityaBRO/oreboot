//! Four-level x86_64 page-table algorithms.
//!
//! This module builds and walks 4 KiB mappings through a PageTableStore.
//! A store must expose the actual physical backing pages at writable kernel
//! virtual addresses. No hardware CR3 switch occurs here: the current UEFI
//! page-table layout and a safe physical-memory mapping must be established
//! before a production store or activation path is added.

pub mod mapped_store;

use super::PhysAddr;

const PAGE_SIZE: u64 = 4096;
const PRESENT: u64 = 1 << 0;
const WRITABLE: u64 = 1 << 1;
const USER: u64 = 1 << 2;
const WRITE_THROUGH: u64 = 1 << 3;
const CACHE_DISABLE: u64 = 1 << 4;
const HUGE_PAGE: u64 = 1 << 7;
const GLOBAL: u64 = 1 << 8;
const NO_EXECUTE: u64 = 1 << 63;
const ALLOWED_FLAGS: u64 =
    PRESENT | WRITABLE | USER | WRITE_THROUGH | CACHE_DISABLE | GLOBAL | NO_EXECUTE;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PagingError {
    UnsupportedPhysicalAddressWidth,
    UnsupportedNx,
    FiveLevelPagingActive,
    InvalidRoot,
    InvalidVirtualAddress,
    InvalidPhysicalAddress,
    InvalidFlags,
    WritableExecutableMapping,
    AlreadyMapped,
    NotMapped,
    OutOfTableMemory,
    TableAccessFailed,
    HugePagesUnsupported,
    AncestorPermissionConflict,
    AliasedTableFrame,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PagingFeatures {
    /// True only when CPUID reports NX and EFER.NXE is already enabled.
    pub nx_enabled: bool,
    /// True when CR4.LA57 is set; this module deliberately supports 4-level only.
    pub five_level_active: bool,
    /// CPUID.80000008H:EAX[7:0], validated by the caller.
    pub physical_address_bits: u8,
}

impl PagingFeatures {
    pub fn validate(self) -> Result<(), PagingError> {
        if !(32..=52).contains(&self.physical_address_bits) {
            return Err(PagingError::UnsupportedPhysicalAddressWidth);
        }
        if self.five_level_active {
            return Err(PagingError::FiveLevelPagingActive);
        }
        Ok(())
    }

    const fn address_mask(self) -> u64 {
        ((1u64 << self.physical_address_bits) - 1) & !(PAGE_SIZE - 1)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageFlags(u64);

impl PageFlags {
    pub const KERNEL_CODE: Self = Self(PRESENT);
    pub const KERNEL_DATA: Self = Self(PRESENT | WRITABLE | NO_EXECUTE);
    pub const USER_DATA: Self = Self(PRESENT | WRITABLE | USER | NO_EXECUTE);
    pub const USER_CODE: Self = Self(PRESENT | USER);

    pub const fn from_bits(bits: u64) -> Option<Self> {
        if bits & !ALLOWED_FLAGS == 0 && bits & PRESENT != 0 {
            Some(Self(bits))
        } else {
            None
        }
    }

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn is_user(self) -> bool {
        self.0 & USER != 0
    }

    pub const fn is_writable(self) -> bool {
        self.0 & WRITABLE != 0
    }

    pub const fn is_executable(self) -> bool {
        self.0 & NO_EXECUTE == 0
    }
}

/// Backing storage for page tables.
///
/// Production implementations must return unique, 4 KiB-aligned physical pages
/// whose contents are zeroed and remain readable/writable through these methods.
/// Test stores may use symbolic physical addresses backed by ordinary host memory.
pub trait PageTableStore {
    fn allocate_zeroed_table(&mut self) -> Result<PhysAddr, PagingError>;
    fn read_entry(&self, table: PhysAddr, index: usize) -> Option<u64>;
    fn write_entry(
        &mut self,
        table: PhysAddr,
        index: usize,
        value: u64,
    ) -> Result<(), PagingError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageTranslation {
    pub physical: PhysAddr,
    pub writable: bool,
    pub user: bool,
    pub executable: bool,
}

fn indices(address: u64) -> [usize; 4] {
    [
        ((address >> 39) & 0x1ff) as usize,
        ((address >> 30) & 0x1ff) as usize,
        ((address >> 21) & 0x1ff) as usize,
        ((address >> 12) & 0x1ff) as usize,
    ]
}

fn is_canonical_48(address: u64) -> bool {
    let upper = address >> 48;
    if address & (1 << 47) == 0 {
        upper == 0
    } else {
        upper == 0xffff
    }
}

fn validate_root(root: PhysAddr, features: PagingFeatures) -> Result<(), PagingError> {
    features.validate()?;
    if root.0 == 0 || root.0 % PAGE_SIZE != 0 || root.0 & !features.address_mask() != 0 {
        return Err(PagingError::InvalidRoot);
    }
    Ok(())
}

fn validate_mapping(
    virtual_address: u64,
    physical: PhysAddr,
    flags: PageFlags,
    features: PagingFeatures,
) -> Result<(), PagingError> {
    features.validate()?;
    if !is_canonical_48(virtual_address) {
        return Err(PagingError::InvalidVirtualAddress);
    }
    if virtual_address % PAGE_SIZE != 0 {
        return Err(PagingError::InvalidVirtualAddress);
    }
    if physical.0 % PAGE_SIZE != 0
        || physical.0 & !features.address_mask() != 0
    {
        return Err(PagingError::InvalidPhysicalAddress);
    }
    if flags.0 & !ALLOWED_FLAGS != 0 || flags.0 & PRESENT == 0 {
        return Err(PagingError::InvalidFlags);
    }
    if flags.0 & NO_EXECUTE != 0 && !features.nx_enabled {
        return Err(PagingError::UnsupportedNx);
    }
    if flags.is_writable() && flags.is_executable() {
        return Err(PagingError::WritableExecutableMapping);
    }
    Ok(())
}

/// Installs one 4 KiB mapping. Intermediate tables are created as needed.
/// On allocation failure, already-created empty intermediate tables remain
/// attached and can be reused by a later mapping.
pub fn map_page<S: PageTableStore>(
    store: &mut S,
    root: PhysAddr,
    virtual_address: u64,
    physical: PhysAddr,
    flags: PageFlags,
    features: PagingFeatures,
) -> Result<(), PagingError> {
    validate_root(root, features)?;
    validate_mapping(virtual_address, physical, flags, features)?;
    let indexes = indices(virtual_address);
    let address_mask = features.address_mask();
    let mut table = root;

    // Track the active walk ancestry so a faulty store or corrupted table
    // cannot create a self-reference or a cycle in the page-table tree.
    let mut ancestors = [0u64; 4];
    ancestors[0] = root.0;
    let mut ancestor_count = 1usize;

    for index in indexes.iter().take(3) {
        let entry = store
            .read_entry(table, *index)
            .ok_or(PagingError::TableAccessFailed)?;

        if entry & PRESENT == 0 {
            let child = store.allocate_zeroed_table()?;
            if child.0 % PAGE_SIZE != 0 || child.0 & !address_mask != 0 {
                return Err(PagingError::InvalidPhysicalAddress);
            }
            if ancestors[..ancestor_count].contains(&child.0) {
                return Err(PagingError::AliasedTableFrame);
            }
            // Upper levels are permissive; leaf entries enforce actual
            // user/supervisor and write permissions for each mapped page.
            let parent_flags = PRESENT | WRITABLE | USER;
            store.write_entry(table, *index, child.0 | parent_flags)?;
            ancestors[ancestor_count] = child.0;
            ancestor_count += 1;
            table = child;
        } else {
            if entry & HUGE_PAGE != 0 {
                return Err(PagingError::HugePagesUnsupported);
            }
            if entry & NO_EXECUTE != 0 && !features.nx_enabled {
                return Err(PagingError::UnsupportedNx);
            }
            let child = entry & address_mask;
            if child == 0 {
                return Err(PagingError::TableAccessFailed);
            }
            if ancestors[..ancestor_count].contains(&child) {
                return Err(PagingError::AliasedTableFrame);
            }
            ancestors[ancestor_count] = child;
            ancestor_count += 1;
            // Never widen an existing ancestor permission: doing so could
            // silently expose sibling mappings that rely on the restriction.
            if flags.is_user() && entry & USER == 0
                || flags.is_writable() && entry & WRITABLE == 0
                || flags.is_executable() && entry & NO_EXECUTE != 0
            {
                return Err(PagingError::AncestorPermissionConflict);
            }
            table = PhysAddr(child);
        }
    }

    let leaf_index = indexes[3];
    let old = store
        .read_entry(table, leaf_index)
        .ok_or(PagingError::TableAccessFailed)?;
    if old & PRESENT != 0 {
        return Err(PagingError::AlreadyMapped);
    }
    store.write_entry(table, leaf_index, physical.0 | flags.bits())
}

/// Removes a 4 KiB leaf mapping. Intermediate tables are retained. The caller
/// must invalidate the corresponding TLB entry if this root is active.
pub fn unmap_page<S: PageTableStore>(
    store: &mut S,
    root: PhysAddr,
    virtual_address: u64,
    features: PagingFeatures,
) -> Result<PhysAddr, PagingError> {
    validate_root(root, features)?;
    if !is_canonical_48(virtual_address) || virtual_address % PAGE_SIZE != 0 {
        return Err(PagingError::InvalidVirtualAddress);
    }
    let indexes = indices(virtual_address);
    let address_mask = features.address_mask();
    let mut table = root;

    for index in indexes.iter().take(3) {
        let entry = store
            .read_entry(table, *index)
            .ok_or(PagingError::TableAccessFailed)?;
        if entry & PRESENT == 0 {
            return Err(PagingError::NotMapped);
        }
        if entry & HUGE_PAGE != 0 {
            return Err(PagingError::HugePagesUnsupported);
        }
        let child = entry & address_mask;
        if child == 0 {
            return Err(PagingError::TableAccessFailed);
        }
        table = PhysAddr(child);
    }

    let leaf = store
        .read_entry(table, indexes[3])
        .ok_or(PagingError::TableAccessFailed)?;
    if leaf & PRESENT == 0 {
        return Err(PagingError::NotMapped);
    }
    store.write_entry(table, indexes[3], 0)?;
    Ok(PhysAddr(leaf & address_mask))
}

/// Resolves a virtual address and reports effective permissions inherited
/// through all four paging levels.
pub fn translate<S: PageTableStore>(
    store: &S,
    root: PhysAddr,
    virtual_address: u64,
    features: PagingFeatures,
) -> Result<PageTranslation, PagingError> {
    validate_root(root, features)?;
    if !is_canonical_48(virtual_address) {
        return Err(PagingError::InvalidVirtualAddress);
    }
    let indexes = indices(virtual_address);
    let address_mask = features.address_mask();
    let mut table = root;
    let mut writable = true;
    let mut user = true;
    let mut executable = true;

    for (level, index) in indexes.iter().enumerate() {
        let entry = store
            .read_entry(table, *index)
            .ok_or(PagingError::TableAccessFailed)?;
        if entry & PRESENT == 0 {
            return Err(PagingError::NotMapped);
        }
        writable &= entry & WRITABLE != 0;
        user &= entry & USER != 0;
        if entry & NO_EXECUTE != 0 && !features.nx_enabled {
            return Err(PagingError::UnsupportedNx);
        }
        executable &= entry & NO_EXECUTE == 0;

        if level == 3 {
            let base = entry & address_mask;
            let offset = virtual_address & (PAGE_SIZE - 1);
            let physical = base.checked_add(offset).ok_or(PagingError::InvalidPhysicalAddress)?;
            return Ok(PageTranslation {
                physical: PhysAddr(physical),
                writable,
                user,
                executable,
            });
        }
        if entry & HUGE_PAGE != 0 {
            return Err(PagingError::HugePagesUnsupported);
        }
        let child = entry & address_mask;
        if child == 0 {
            return Err(PagingError::TableAccessFailed);
        }
        table = PhysAddr(child);
    }
    Err(PagingError::NotMapped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy)]
    struct TestTable {
        physical: PhysAddr,
        entries: [u64; 512],
    }

    impl TestTable {
        const EMPTY: Self = Self {
            physical: PhysAddr(0),
            entries: [0; 512],
        };
    }

    struct TestStore<const N: usize> {
        tables: [TestTable; N],
        count: usize,
        next_physical: u64,
    }

    impl<const N: usize> TestStore<N> {
        fn with_root(root: PhysAddr) -> Self {
            let mut store = Self {
                tables: [TestTable::EMPTY; N],
                count: 1,
                next_physical: root.0 + PAGE_SIZE,
            };
            store.tables[0].physical = root;
            store
        }

        fn table_index(&self, physical: PhysAddr) -> Option<usize> {
            self.tables[..self.count]
                .iter()
                .position(|table| table.physical == physical)
        }
    }

    impl<const N: usize> PageTableStore for TestStore<N> {
        fn allocate_zeroed_table(&mut self) -> Result<PhysAddr, PagingError> {
            if self.count == N {
                return Err(PagingError::OutOfTableMemory);
            }
            let physical = PhysAddr(self.next_physical);
            self.next_physical = self
                .next_physical
                .checked_add(PAGE_SIZE)
                .ok_or(PagingError::OutOfTableMemory)?;
            self.tables[self.count] = TestTable {
                physical,
                entries: [0; 512],
            };
            self.count += 1;
            Ok(physical)
        }

        fn read_entry(&self, table: PhysAddr, index: usize) -> Option<u64> {
            self.tables.get(self.table_index(table)?)?.entries.get(index).copied()
        }

        fn write_entry(
            &mut self,
            table: PhysAddr,
            index: usize,
            value: u64,
        ) -> Result<(), PagingError> {
            let table_index = self.table_index(table).ok_or(PagingError::TableAccessFailed)?;
            let entry = self.tables[table_index]
                .entries
                .get_mut(index)
                .ok_or(PagingError::TableAccessFailed)?;
            *entry = value;
            Ok(())
        }
    }

    fn features() -> PagingFeatures {
        PagingFeatures {
            nx_enabled: true,
            five_level_active: false,
            physical_address_bits: 36,
        }
    }

    #[test]
    fn maps_translates_and_unmaps_a_kernel_data_page() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<4>::with_root(root);
        let virtual_address = 0xffff_8000_0000_1000;
        let physical = PhysAddr(0x9000);

        map_page(
            &mut store,
            root,
            virtual_address,
            physical,
            PageFlags::KERNEL_DATA,
            features(),
        )
        .unwrap();

        let translation = translate(&store, root, virtual_address + 0x123, features()).unwrap();
        assert_eq!(translation.physical, PhysAddr(0x9123));
        assert!(translation.writable);
        assert!(!translation.user);
        assert!(!translation.executable);

        assert_eq!(
            unmap_page(&mut store, root, virtual_address, features()),
            Ok(physical)
        );
        assert_eq!(
            translate(&store, root, virtual_address, features()),
            Err(PagingError::NotMapped)
        );
    }

    #[test]
    fn user_permissions_are_propagated_through_all_levels() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<4>::with_root(root);
        map_page(
            &mut store,
            root,
            0x4000,
            PhysAddr(0x8000),
            PageFlags::USER_DATA,
            features(),
        )
        .unwrap();

        let translation = translate(&store, root, 0x4000, features()).unwrap();
        assert!(translation.user);
        assert!(translation.writable);
        assert!(!translation.executable);
    }

    #[test]
    fn rejects_page_table_frames_that_alias_the_walk_ancestry() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<4>::with_root(root);
        // Simulate a broken allocator returning the root frame as a child.
        store.next_physical = root.0;

        assert_eq!(
            map_page(
                &mut store,
                root,
                0x4000,
                PhysAddr(0x8000),
                PageFlags::KERNEL_DATA,
                features(),
            ),
            Err(PagingError::AliasedTableFrame)
        );

        // Also reject a pre-existing self-referential parent entry.
        let mut corrupted = TestStore::<4>::with_root(root);
        let root_index = indices(0x4000)[0];
        corrupted.write_entry(root, root_index, root.0 | PRESENT | WRITABLE).unwrap();
        assert_eq!(
            map_page(
                &mut corrupted,
                root,
                0x4000,
                PhysAddr(0x8000),
                PageFlags::KERNEL_DATA,
                features(),
            ),
            Err(PagingError::AliasedTableFrame)
        );
    }

    #[test]
    fn rejects_noncanonical_addresses_and_unsupported_nx() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<4>::with_root(root);
        assert_eq!(
            map_page(
                &mut store,
                root,
                0x0001_0000_0000_0000,
                PhysAddr(0x8000),
                PageFlags::KERNEL_CODE,
                features(),
            ),
            Err(PagingError::InvalidVirtualAddress)
        );

        let no_nx = PagingFeatures {
            nx_enabled: false,
            five_level_active: false,
            physical_address_bits: 36,
        };
        assert_eq!(
            map_page(
                &mut store,
                root,
                0x4000,
                PhysAddr(0x8000),
                PageFlags::KERNEL_DATA,
                no_nx,
            ),
            Err(PagingError::UnsupportedNx)
        );
    }

    #[test]
    fn rejects_writable_executable_mappings() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<4>::with_root(root);
        let writable_executable =
            PageFlags::from_bits(PRESENT | WRITABLE).unwrap();
        assert_eq!(
            map_page(
                &mut store,
                root,
                0x4000,
                PhysAddr(0x8000),
                writable_executable,
                features(),
            ),
            Err(PagingError::WritableExecutableMapping)
        );
    }

    #[test]
    fn reports_table_pool_exhaustion_without_installing_a_leaf() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<3>::with_root(root);
        assert_eq!(
            map_page(
                &mut store,
                root,
                0x4000_0000_0000,
                PhysAddr(0x8000),
                PageFlags::KERNEL_DATA,
                features(),
            ),
            Err(PagingError::OutOfTableMemory)
        );
    }
    #[test]
    fn rejects_five_level_paging_and_invalid_physical_width() {
        let five_level = PagingFeatures {
            five_level_active: true,
            ..features()
        };
        assert_eq!(
            five_level.validate(),
            Err(PagingError::FiveLevelPagingActive)
        );

        let invalid_width = PagingFeatures {
            physical_address_bits: 64,
            ..features()
        };
        assert_eq!(
            invalid_width.validate(),
            Err(PagingError::UnsupportedPhysicalAddressWidth)
        );
    }

    #[test]
    fn rejects_unaligned_virtual_pages() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<4>::with_root(root);
        assert_eq!(
            map_page(
                &mut store,
                root,
                0x4001,
                PhysAddr(0x8000),
                PageFlags::KERNEL_DATA,
                features(),
            ),
            Err(PagingError::InvalidVirtualAddress)
        );
    }

    #[test]
    fn refuses_to_widen_existing_ancestor_permissions() {
        let root = PhysAddr(0x1000);
        let mut store = TestStore::<4>::with_root(root);
        let first = 0x4000;
        map_page(
            &mut store,
            root,
            first,
            PhysAddr(0x8000),
            PageFlags::KERNEL_DATA,
            features(),
        )
        .unwrap();

        let root_index = indices(first)[0];
        let parent = store.read_entry(root, root_index).unwrap();
        store
            .write_entry(root, root_index, parent & !USER)
            .unwrap();

        assert_eq!(
            map_page(
                &mut store,
                root,
                0x5000,
                PhysAddr(0x9000),
                PageFlags::USER_DATA,
                features(),
            ),
            Err(PagingError::AncestorPermissionConflict)
        );
    }

}
