#![no_std]

//! Bounded, read-only NTFS boot-sector metadata validation.
//!
//! This crate deliberately does not mount a volume, read MFT records, or write
//! to disk. It validates the geometry needed by a future read-only block reader.

#[cfg(test)]
extern crate std;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NtfsError {
    InvalidBootSectorLength,
    InvalidOemId,
    InvalidSignature,
    InvalidBytesPerSector,
    InvalidSectorsPerCluster,
    InvalidVolumeSize,
    VolumeExceedsPartition,
    InvalidMftLocation,
    InvalidRecordSize,
    ArithmeticOverflow,
}

/// Validated geometry extracted from an NTFS volume boot record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NtfsVolumeGeometry {
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub cluster_size: u32,
    pub total_sectors: u64,
    pub total_clusters: u64,
    pub mft_lcn: u64,
    pub mft_mirror_lcn: u64,
    pub file_record_size: u32,
    pub index_buffer_size: u32,
    pub volume_serial: u64,
}

impl NtfsVolumeGeometry {
    /// Validate one complete logical-sector boot record against its partition.
    ///
    /// The boot-sector slice must contain exactly one logical sector (512–4096
    /// bytes). The partition length is expressed in sectors, not whole-disk size.
    pub fn parse_boot_sector(
        boot_sector: &[u8],
        partition_sectors: u64,
    ) -> Result<Self, NtfsError> {
        if !(512..=4096).contains(&boot_sector.len())
            || !boot_sector.len().is_power_of_two()
        {
            return Err(NtfsError::InvalidBootSectorLength);
        }
        if boot_sector.get(3..11) != Some(&b"NTFS    "[..]) {
            return Err(NtfsError::InvalidOemId);
        }
        if boot_sector.get(510..512) != Some(&[0x55, 0xAA][..]) {
            return Err(NtfsError::InvalidSignature);
        }

        let bytes_per_sector = read_u16(boot_sector, 11)
            .ok_or(NtfsError::InvalidBootSectorLength)?;
        if !matches!(bytes_per_sector, 512 | 1024 | 2048 | 4096)
            || usize::from(bytes_per_sector) != boot_sector.len()
        {
            return Err(NtfsError::InvalidBytesPerSector);
        }

        let sectors_per_cluster = *boot_sector
            .get(13)
            .ok_or(NtfsError::InvalidBootSectorLength)?;
        if sectors_per_cluster == 0
            || !sectors_per_cluster.is_power_of_two()
            || sectors_per_cluster > 128
        {
            return Err(NtfsError::InvalidSectorsPerCluster);
        }
        let cluster_size = u32::from(bytes_per_sector)
            .checked_mul(u32::from(sectors_per_cluster))
            .ok_or(NtfsError::ArithmeticOverflow)?;

        let total_sectors = read_u64(boot_sector, 40)
            .ok_or(NtfsError::InvalidBootSectorLength)?;
        if total_sectors == 0 {
            return Err(NtfsError::InvalidVolumeSize);
        }
        if total_sectors > partition_sectors {
            return Err(NtfsError::VolumeExceedsPartition);
        }
        let total_clusters = total_sectors / u64::from(sectors_per_cluster);
        if total_clusters == 0 {
            return Err(NtfsError::InvalidVolumeSize);
        }

        let mft_lcn = read_u64(boot_sector, 48)
            .ok_or(NtfsError::InvalidBootSectorLength)?;
        let mft_mirror_lcn = read_u64(boot_sector, 56)
            .ok_or(NtfsError::InvalidBootSectorLength)?;
        if mft_lcn >= total_clusters || mft_mirror_lcn >= total_clusters {
            return Err(NtfsError::InvalidMftLocation);
        }

        let file_record_size = decode_record_size(
            *boot_sector.get(64).ok_or(NtfsError::InvalidBootSectorLength)? as i8,
            cluster_size,
        )?;
        let index_buffer_size = decode_record_size(
            *boot_sector.get(68).ok_or(NtfsError::InvalidBootSectorLength)? as i8,
            cluster_size,
        )?;
        let volume_serial = read_u64(boot_sector, 72)
            .ok_or(NtfsError::InvalidBootSectorLength)?;

        Ok(Self {
            bytes_per_sector,
            sectors_per_cluster,
            cluster_size,
            total_sectors,
            total_clusters,
            mft_lcn,
            mft_mirror_lcn,
            file_record_size,
            index_buffer_size,
            volume_serial,
        })
    }
}

fn decode_record_size(encoded: i8, cluster_size: u32) -> Result<u32, NtfsError> {
    if encoded == 0 {
        return Err(NtfsError::InvalidRecordSize);
    }
    let size = if encoded > 0 {
        u64::from(cluster_size)
            .checked_mul(encoded as u64)
            .ok_or(NtfsError::ArithmeticOverflow)?
    } else {
        1u64.checked_shl(u32::from(encoded.unsigned_abs()))
            .ok_or(NtfsError::InvalidRecordSize)?
    };
    if !(512..=1_048_576).contains(&size) {
        return Err(NtfsError::InvalidRecordSize);
    }
    u32::try_from(size).map_err(|_| NtfsError::InvalidRecordSize)
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(offset..offset + 2)?.try_into().ok()?))
}

fn read_u64(bytes: &[u8], offset: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(offset..offset + 8)?.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;

    fn valid_boot_sector() -> std::vec::Vec<u8> {
        let mut sector = vec![0u8; 512];
        sector[3..11].copy_from_slice(b"NTFS    ");
        sector[11..13].copy_from_slice(&512u16.to_le_bytes());
        sector[13] = 8;
        sector[40..48].copy_from_slice(&100_000u64.to_le_bytes());
        sector[48..56].copy_from_slice(&4u64.to_le_bytes());
        sector[56..64].copy_from_slice(&8u64.to_le_bytes());
        sector[64] = (-10i8) as u8;
        sector[68] = (-10i8) as u8;
        sector[72..80].copy_from_slice(&0x1234_5678_9ABC_DEF0u64.to_le_bytes());
        sector[510..512].copy_from_slice(&[0x55, 0xAA]);
        sector
    }

    #[test]
    fn parses_valid_ntfs_geometry() {
        let sector = valid_boot_sector();
        let geometry = NtfsVolumeGeometry::parse_boot_sector(&sector, 120_000).unwrap();
        assert_eq!(geometry.bytes_per_sector, 512);
        assert_eq!(geometry.sectors_per_cluster, 8);
        assert_eq!(geometry.cluster_size, 4096);
        assert_eq!(geometry.total_clusters, 12_500);
        assert_eq!(geometry.mft_lcn, 4);
        assert_eq!(geometry.mft_mirror_lcn, 8);
        assert_eq!(geometry.file_record_size, 1024);
        assert_eq!(geometry.index_buffer_size, 1024);
        assert_eq!(geometry.volume_serial, 0x1234_5678_9ABC_DEF0);
    }

    #[test]
    fn rejects_volume_larger_than_partition() {
        let sector = valid_boot_sector();
        assert_eq!(
            NtfsVolumeGeometry::parse_boot_sector(&sector, 99_999),
            Err(NtfsError::VolumeExceedsPartition)
        );
    }

    #[test]
    fn rejects_invalid_sector_and_cluster_geometry() {
        let mut sector = valid_boot_sector();
        sector[11..13].copy_from_slice(&768u16.to_le_bytes());
        assert_eq!(
            NtfsVolumeGeometry::parse_boot_sector(&sector, 120_000),
            Err(NtfsError::InvalidBytesPerSector)
        );

        let mut sector = valid_boot_sector();
        sector[13] = 3;
        assert_eq!(
            NtfsVolumeGeometry::parse_boot_sector(&sector, 120_000),
            Err(NtfsError::InvalidSectorsPerCluster)
        );
    }

    #[test]
    fn rejects_mft_locations_outside_volume() {
        let mut sector = valid_boot_sector();
        sector[48..56].copy_from_slice(&12_500u64.to_le_bytes());
        assert_eq!(
            NtfsVolumeGeometry::parse_boot_sector(&sector, 120_000),
            Err(NtfsError::InvalidMftLocation)
        );
    }

    #[test]
    fn rejects_bad_oem_id_signature_and_record_size() {
        let mut sector = valid_boot_sector();
        sector[3] = b'X';
        assert_eq!(
            NtfsVolumeGeometry::parse_boot_sector(&sector, 120_000),
            Err(NtfsError::InvalidOemId)
        );

        let mut sector = valid_boot_sector();
        sector[510] = 0;
        assert_eq!(
            NtfsVolumeGeometry::parse_boot_sector(&sector, 120_000),
            Err(NtfsError::InvalidSignature)
        );

        let mut sector = valid_boot_sector();
        sector[64] = 0;
        assert_eq!(
            NtfsVolumeGeometry::parse_boot_sector(&sector, 120_000),
            Err(NtfsError::InvalidRecordSize)
        );
    }

    #[test]
    fn accepts_large_logical_sector_when_buffer_matches_geometry() {
        let mut sector = vec![0u8; 4096];
        sector[3..11].copy_from_slice(b"NTFS    ");
        sector[11..13].copy_from_slice(&4096u16.to_le_bytes());
        sector[13] = 1;
        sector[40..48].copy_from_slice(&10_000u64.to_le_bytes());
        sector[48..56].copy_from_slice(&1u64.to_le_bytes());
        sector[56..64].copy_from_slice(&2u64.to_le_bytes());
        sector[64] = (-12i8) as u8;
        sector[68] = (-12i8) as u8;
        sector[510..512].copy_from_slice(&[0x55, 0xAA]);
        let geometry = NtfsVolumeGeometry::parse_boot_sector(&sector, 10_000).unwrap();
        assert_eq!(geometry.file_record_size, 4096);
    }
}
