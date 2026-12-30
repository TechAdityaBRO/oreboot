//! Filesystem-facing primitives and the early drive-letter namespace.
//!
//! This is not a VFS or a filesystem driver. It provides a bounded, allocation-free
//! mapping from familiar drive letters to stable volume IDs. Physical disk discovery,
//! partition parsing, mounting and file operations remain separate future layers.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct FileHandle(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileType {
    Regular,
    Directory,
    Symlink,
    Device,
}

/// Stable internal identity for a mounted volume. Never derived from its drive letter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct VolumeId(pub u64);

/// An ASCII drive letter (A-Z), stored uppercase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct DriveLetter(u8);

impl DriveLetter {
    pub fn new(letter: char) -> Result<Self, MountError> {
        if !letter.is_ascii_alphabetic() {
            return Err(MountError::InvalidDriveLetter);
        }
        Ok(Self(letter.to_ascii_uppercase() as u8))
    }

    pub const fn as_char(self) -> char {
        self.0 as char
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MountError {
    InvalidDriveLetter,
    Full,
    DriveLetterInUse,
    VolumeAlreadyMounted,
    NotMounted,
}

/// A resolved path keeps the volume identity separate from its user-visible alias.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolvedPath<'a> {
    pub volume: VolumeId,
    /// Path after the drive prefix and optional leading slash.
    pub relative_path: &'a str,
}

/// Fixed-capacity drive-letter table suitable for early no_std code.
pub struct MountTable<const N: usize> {
    entries: [Option<(DriveLetter, VolumeId)>; N],
}

impl<const N: usize> MountTable<N> {
    pub const fn new() -> Self {
        Self { entries: [None; N] }
    }

    pub fn mount(&mut self, letter: DriveLetter, volume: VolumeId) -> Result<(), MountError> {
        if self.entries.iter().flatten().any(|(l, _)| *l == letter) {
            return Err(MountError::DriveLetterInUse);
        }
        if self.entries.iter().flatten().any(|(_, v)| *v == volume) {
            return Err(MountError::VolumeAlreadyMounted);
        }
        let slot = self.entries.iter_mut().find(|entry| entry.is_none())
            .ok_or(MountError::Full)?;
        *slot = Some((letter, volume));
        Ok(())
    }

    pub fn unmount(&mut self, letter: DriveLetter) -> Result<VolumeId, MountError> {
        let slot = self.entries.iter_mut()
            .find(|entry| entry.as_ref().map(|(l, _)| *l) == Some(letter))
            .ok_or(MountError::NotMounted)?;
        let (_, volume) = slot.take().ok_or(MountError::NotMounted)?;
        Ok(volume)
    }

    pub fn volume_for(&self, letter: DriveLetter) -> Option<VolumeId> {
        self.entries.iter().flatten()
            .find(|(l, _)| *l == letter)
            .map(|(_, volume)| *volume)
    }

    /// Resolve paths such as C:\\Windows or d:folder.
    /// UNC and device paths are intentionally handled by future namespace layers.
    ///
    /// The returned relative path borrows from the input path, not from this table.
    pub fn resolve<'a>(&self, path: &'a str) -> Result<ResolvedPath<'a>, MountError> {
        let bytes = path.as_bytes();
        if bytes.len() < 2 || bytes[1] != b':' {
            return Err(MountError::InvalidDriveLetter);
        }
        let letter = DriveLetter::new(bytes[0] as char)?;
        let volume = self.volume_for(letter).ok_or(MountError::NotMounted)?;
        let mut rest = &path[2..];
        if rest.starts_with('\\') || rest.starts_with('/') {
            rest = &rest[1..];
        }
        Ok(ResolvedPath { volume, relative_path: rest })
    }
}

impl<const N: usize> Default for MountTable<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letter(c: char) -> DriveLetter {
        DriveLetter::new(c).unwrap()
    }

    #[test]
    fn drive_letters_are_case_insensitive() {
        let mut mounts = MountTable::<4>::new();
        mounts.mount(letter('c'), VolumeId(7)).unwrap();
        assert_eq!(mounts.volume_for(letter('C')), Some(VolumeId(7)));
    }

    #[test]
    fn resolves_windows_style_paths_without_binding_ids_to_letters() {
        let mut mounts = MountTable::<4>::new();
        mounts.mount(letter('C'), VolumeId(42)).unwrap();
        let resolved = mounts.resolve("c:\\Windows\\System32").unwrap();
        assert_eq!(resolved.volume, VolumeId(42));
        assert_eq!(resolved.relative_path, "Windows\\System32");
    }

    #[test]
    fn resolves_paths_without_a_separator() {
        let mut mounts = MountTable::<2>::new();
        mounts.mount(letter('D'), VolumeId(9)).unwrap();
        let resolved = mounts.resolve("D:notes.txt").unwrap();
        assert_eq!(resolved.volume, VolumeId(9));
        assert_eq!(resolved.relative_path, "notes.txt");
    }

    #[test]
    fn rejects_duplicate_letters_and_volume_aliases() {
        let mut mounts = MountTable::<2>::new();
        mounts.mount(letter('C'), VolumeId(1)).unwrap();
        assert_eq!(mounts.mount(letter('c'), VolumeId(2)), Err(MountError::DriveLetterInUse));
        assert_eq!(mounts.mount(letter('D'), VolumeId(1)), Err(MountError::VolumeAlreadyMounted));
    }

    #[test]
    fn unmount_releases_letter_for_reuse() {
        let mut mounts = MountTable::<1>::new();
        mounts.mount(letter('C'), VolumeId(1)).unwrap();
        assert_eq!(mounts.unmount(letter('C')), Ok(VolumeId(1)));
        mounts.mount(letter('D'), VolumeId(2)).unwrap();
        assert_eq!(mounts.volume_for(letter('D')), Some(VolumeId(2)));
    }

    #[test]
    fn rejects_invalid_or_unmounted_paths() {
        let mounts = MountTable::<2>::new();
        assert_eq!(mounts.resolve("/boot"), Err(MountError::InvalidDriveLetter));
        assert_eq!(mounts.resolve("Z:\\missing"), Err(MountError::NotMounted));
        assert_eq!(DriveLetter::new('1'), Err(MountError::InvalidDriveLetter));
    }
}


/// Read-only block-device contract used by partition and filesystem parsers.
pub trait BlockDevice {
    fn sector_size(&self) -> u32;
    fn sector_count(&self) -> u64;
    fn read_sectors(&self, start_lba: u64, sector_count: u32, destination: &mut [u8]) -> Result<(), BlockReadError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlockReadError { OutOfRange, InvalidBuffer, DeviceFailure }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GptError {
    UnsupportedSectorSize, DiskTooSmall, ReadFailure, InvalidSignature,
    UnsupportedRevision, InvalidHeaderSize, HeaderChecksumMismatch,
    InvalidCurrentLba, InvalidBackupLba, InvalidUsableRange,
    InvalidEntryGeometry, EntryArrayTooLarge, EntryArrayOutOfRange,
    EntryArrayChecksumMismatch, InvalidPartition,
}

/// Validated primary GPT metadata borrowing the caller's entry-array scratch buffer.
pub struct GptTable<'a> {
    entries: &'a [u8],
    entry_count: u32,
    entry_size: u32,
    first_usable_lba: u64,
    last_usable_lba: u64,
    disk_guid: [u8; 16],
    backup_lba: u64,
    sector_count: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GptPartition {
    pub type_guid: [u8; 16],
    pub unique_guid: [u8; 16],
    pub first_lba: u64,
    pub last_lba: u64,
    pub attributes: u64,
}

impl GptPartition {
    pub const fn sector_count(self) -> u64 { self.last_lba - self.first_lba + 1 }
}

impl<'a> GptTable<'a> {
    pub const fn disk_guid(&self) -> [u8; 16] { self.disk_guid }
    pub const fn backup_lba(&self) -> u64 { self.backup_lba }
    pub const fn entry_count(&self) -> u32 { self.entry_count }
    pub const fn first_usable_lba(&self) -> u64 { self.first_usable_lba }
    pub const fn last_usable_lba(&self) -> u64 { self.last_usable_lba }

    pub fn partition(&self, index: u32) -> Result<Option<GptPartition>, GptError> {
        if index >= self.entry_count { return Err(GptError::InvalidPartition); }
        let offset = (index as usize).checked_mul(self.entry_size as usize).ok_or(GptError::InvalidPartition)?;
        let end = offset.checked_add(self.entry_size as usize).ok_or(GptError::InvalidPartition)?;
        let entry = self.entries.get(offset..end).ok_or(GptError::InvalidPartition)?;
        let mut type_guid = [0u8; 16];
        type_guid.copy_from_slice(&entry[0..16]);
        if type_guid.iter().all(|byte| *byte == 0) { return Ok(None); }
        let mut unique_guid = [0u8; 16];
        unique_guid.copy_from_slice(&entry[16..32]);
        if unique_guid.iter().all(|byte| *byte == 0) { return Err(GptError::InvalidPartition); }
        let first_lba = read_u64(entry, 32).ok_or(GptError::InvalidPartition)?;
        let last_lba = read_u64(entry, 40).ok_or(GptError::InvalidPartition)?;
        let attributes = read_u64(entry, 48).ok_or(GptError::InvalidPartition)?;
        if first_lba > last_lba || first_lba < self.first_usable_lba
            || last_lba > self.last_usable_lba || last_lba >= self.sector_count {
            return Err(GptError::InvalidPartition);
        }
        Ok(Some(GptPartition { type_guid, unique_guid, first_lba, last_lba, attributes }))
    }
}

/// Validates a primary GPT header and complete partition-entry array.
/// sector must be exactly one device sector; entry_scratch must hold the
/// sector-rounded entry array. The returned view borrows entry_scratch.
pub fn read_gpt<'a, D: BlockDevice>(
    device: &D, sector: &mut [u8], entry_scratch: &'a mut [u8],
) -> Result<GptTable<'a>, GptError> {
    let sector_size = device.sector_size() as usize;
    let sector_count = device.sector_count();
    if !(512..=4096).contains(&sector_size) || !sector_size.is_power_of_two() || sector.len() != sector_size {
        return Err(GptError::UnsupportedSectorSize);
    }
    if sector_count < 3 { return Err(GptError::DiskTooSmall); }
    device.read_sectors(1, 1, sector).map_err(|_| GptError::ReadFailure)?;
    if sector.get(0..8) != Some(b"EFI PART") { return Err(GptError::InvalidSignature); }
    if read_u32(sector, 8) != Some(0x0001_0000) { return Err(GptError::UnsupportedRevision); }
    let header_size = read_u32(sector, 12).ok_or(GptError::InvalidHeaderSize)? as usize;
    if !(92..=sector_size).contains(&header_size) { return Err(GptError::InvalidHeaderSize); }
    let expected_header_crc = read_u32(sector, 16).ok_or(GptError::InvalidHeaderSize)?;
    if crc32_with_zeroed_range(&sector[..header_size], 16..20) != expected_header_crc {
        return Err(GptError::HeaderChecksumMismatch);
    }
    if read_u32(sector, 20) != Some(0) { return Err(GptError::InvalidHeaderSize); }
    let current_lba = read_u64(sector, 24).ok_or(GptError::InvalidHeaderSize)?;
    let backup_lba = read_u64(sector, 32).ok_or(GptError::InvalidHeaderSize)?;
    let first_usable_lba = read_u64(sector, 40).ok_or(GptError::InvalidHeaderSize)?;
    let last_usable_lba = read_u64(sector, 48).ok_or(GptError::InvalidHeaderSize)?;
    if current_lba != 1 { return Err(GptError::InvalidCurrentLba); }
    if backup_lba == current_lba || backup_lba >= sector_count { return Err(GptError::InvalidBackupLba); }
    if first_usable_lba > last_usable_lba || first_usable_lba < 2 || last_usable_lba >= sector_count
        || (backup_lba >= first_usable_lba && backup_lba <= last_usable_lba) {
        return Err(GptError::InvalidUsableRange);
    }
    let mut disk_guid = [0u8; 16];
    disk_guid.copy_from_slice(&sector[56..72]);
    if disk_guid.iter().all(|byte| *byte == 0) { return Err(GptError::InvalidHeaderSize); }
    let entries_lba = read_u64(sector, 72).ok_or(GptError::InvalidHeaderSize)?;
    let entry_count = read_u32(sector, 80).ok_or(GptError::InvalidHeaderSize)?;
    let entry_size = read_u32(sector, 84).ok_or(GptError::InvalidHeaderSize)?;
    let expected_entries_crc = read_u32(sector, 88).ok_or(GptError::InvalidHeaderSize)?;
    if entry_count == 0 || entry_count > 16_384 || entry_size < 128 || entry_size > 4096 || entry_size % 8 != 0 {
        return Err(GptError::InvalidEntryGeometry);
    }
    let entries_bytes = (entry_count as usize).checked_mul(entry_size as usize).ok_or(GptError::EntryArrayTooLarge)?;
    let rounded_bytes = entries_bytes.checked_add(sector_size - 1).ok_or(GptError::EntryArrayTooLarge)? / sector_size * sector_size;
    if rounded_bytes > entry_scratch.len() { return Err(GptError::EntryArrayTooLarge); }
    let entries_sectors = rounded_bytes / sector_size;
    let entries_sectors_u64 = u64::try_from(entries_sectors).map_err(|_| GptError::EntryArrayTooLarge)?;
    let entries_end = entries_lba.checked_add(entries_sectors_u64).ok_or(GptError::EntryArrayOutOfRange)?;
    if entries_lba < 2 || entries_end > first_usable_lba
        || (backup_lba >= entries_lba && backup_lba < entries_end) || entries_end > sector_count {
        return Err(GptError::EntryArrayOutOfRange);
    }
    device.read_sectors(entries_lba, entries_sectors as u32, &mut entry_scratch[..rounded_bytes])
        .map_err(|_| GptError::ReadFailure)?;
    if crc32(&entry_scratch[..entries_bytes]) != expected_entries_crc {
        return Err(GptError::EntryArrayChecksumMismatch);
    }
    let table = GptTable {
        entries: &entry_scratch[..entries_bytes], entry_count, entry_size,
        first_usable_lba, last_usable_lba, disk_guid, backup_lba, sector_count,
    };
    for index in 0..entry_count { let _ = table.partition(index)?; }
    Ok(table)
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?))
}
fn read_u64(bytes: &[u8], offset: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(offset..offset + 8)?.try_into().ok()?))
}
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in bytes {
        crc ^= *byte as u32;
        for _ in 0..8 { crc = (crc >> 1) ^ (0xedb8_8320 & (0u32.wrapping_sub(crc & 1))); }
    }
    !crc
}
fn crc32_with_zeroed_range(bytes: &[u8], zero: core::ops::Range<usize>) -> u32 {
    let mut crc = !0u32;
    for (index, byte) in bytes.iter().enumerate() {
        crc ^= (if zero.contains(&index) { 0 } else { *byte }) as u32;
        for _ in 0..8 { crc = (crc >> 1) ^ (0xedb8_8320 & (0u32.wrapping_sub(crc & 1))); }
    }
    !crc
}

#[cfg(test)]
mod gpt_tests {
    use super::*;
    use std::vec;
    use std::vec::Vec;

    struct MemoryDisk { bytes: Vec<u8>, sector_size: u32 }
    impl BlockDevice for MemoryDisk {
        fn sector_size(&self) -> u32 { self.sector_size }
        fn sector_count(&self) -> u64 { (self.bytes.len() / self.sector_size as usize) as u64 }
        fn read_sectors(&self, start_lba: u64, count: u32, destination: &mut [u8]) -> Result<(), BlockReadError> {
            let size = self.sector_size as usize;
            let length = (count as usize).checked_mul(size).ok_or(BlockReadError::InvalidBuffer)?;
            if destination.len() != length { return Err(BlockReadError::InvalidBuffer); }
            let start = usize::try_from(start_lba).ok().and_then(|lba| lba.checked_mul(size)).ok_or(BlockReadError::OutOfRange)?;
            let end = start.checked_add(length).ok_or(BlockReadError::OutOfRange)?;
            destination.copy_from_slice(self.bytes.get(start..end).ok_or(BlockReadError::OutOfRange)?);
            Ok(())
        }
    }
    fn put_u32(bytes: &mut [u8], offset: usize, value: u32) { bytes[offset..offset+4].copy_from_slice(&value.to_le_bytes()); }
    fn put_u64(bytes: &mut [u8], offset: usize, value: u64) { bytes[offset..offset+8].copy_from_slice(&value.to_le_bytes()); }
    fn valid_disk() -> MemoryDisk {
        let mut bytes = vec![0u8; 100 * 512];
        let entries = &mut bytes[2*512..3*512];
        entries[0..16].copy_from_slice(&[1;16]);
        entries[16..32].copy_from_slice(&[2;16]);
        put_u64(entries,32,34); put_u64(entries,40,50);
        let entries_crc = crc32(entries);
        let header = &mut bytes[512..1024];
        header[0..8].copy_from_slice(b"EFI PART");
        put_u32(header,8,0x0001_0000); put_u32(header,12,92);
        put_u64(header,24,1); put_u64(header,32,99);
        put_u64(header,40,34); put_u64(header,48,66);
        header[56..72].copy_from_slice(&[3;16]);
        put_u64(header,72,2); put_u32(header,80,4); put_u32(header,84,128);
        put_u32(header,88,entries_crc);
        let crc = crc32_with_zeroed_range(&header[..92],16..20);
        put_u32(header,16,crc);
        MemoryDisk { bytes, sector_size:512 }
    }

    #[test]
    fn reads_valid_gpt_and_partition_entry() {
        let disk=valid_disk(); let mut sector=[0u8;512]; let mut entries=[0u8;512];
        let table=read_gpt(&disk,&mut sector,&mut entries).unwrap();
        let p=table.partition(0).unwrap().unwrap();
        assert_eq!(p.first_lba,34); assert_eq!(p.last_lba,50); assert_eq!(p.sector_count(),17);
        assert_eq!(table.partition(1),Ok(None));
    }
    #[test]
    fn rejects_corrupt_header_and_entry_checksums() {
        let mut disk=valid_disk(); disk.bytes[512+40]^=1;
        let mut sector=[0u8;512]; let mut entries=[0u8;512];
        assert_eq!(read_gpt(&disk,&mut sector,&mut entries).err(),Some(GptError::HeaderChecksumMismatch));
        let mut disk=valid_disk(); disk.bytes[2*512+3]^=1;
        assert_eq!(read_gpt(&disk,&mut sector,&mut entries).err(),Some(GptError::EntryArrayChecksumMismatch));
    }
    #[test]
    fn rejects_entry_array_outside_usable_space() {
        let mut disk=valid_disk(); let header=&mut disk.bytes[512..1024];
        put_u64(header,72,34);
        let crc=crc32_with_zeroed_range(&header[..92],16..20); put_u32(header,16,crc);
        let mut sector=[0u8;512]; let mut entries=[0u8;512];
        assert_eq!(read_gpt(&disk,&mut sector,&mut entries).err(),Some(GptError::EntryArrayOutOfRange));
    }
    #[test]
    fn rejects_partition_outside_usable_range() {
        let mut disk=valid_disk(); put_u64(&mut disk.bytes,2*512+32,1);
        let entries_crc=crc32(&disk.bytes[2*512..3*512]); put_u32(&mut disk.bytes,512+88,entries_crc);
        let header_crc=crc32_with_zeroed_range(&disk.bytes[512..604],16..20); put_u32(&mut disk.bytes,512+16,header_crc);
        let mut sector=[0u8;512]; let mut entries=[0u8;512];
        assert_eq!(read_gpt(&disk,&mut sector,&mut entries).err(),Some(GptError::InvalidPartition));
    }
}
