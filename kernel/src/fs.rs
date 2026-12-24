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
