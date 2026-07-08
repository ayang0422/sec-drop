use crate::error::SecDropError;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

pub const MAGIC: &[u8; 4] = b"SDRP";
pub const FORMAT_VERSION: u8 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CredentialMode {
    Password = 0,
    KeyFile = 1,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AeadAlg {
    Aes256Gcm = 1,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KdfAlg {
    None = 0,
    Argon2id = 1,
}

#[derive(Serialize, Deserialize)]
pub struct EncHeader {
    pub file_id: [u8; 32],
    pub file_salt: [u8; 32],
    pub kdf_salt: Option<[u8; 32]>,
    pub credential_mode: CredentialMode,
    pub aead_alg: AeadAlg,
    pub kdf_alg: KdfAlg,
    pub argon2_mem_cost: Option<u32>,
    pub argon2_time_cost: Option<u32>,
    pub argon2_parallelism: Option<u32>,
    pub split_total_volumes: Option<u32>,
    pub split_volume_index: Option<u32>,
    pub split_volume_size: Option<u64>,
    pub created_at: String,
    pub header_schema_version: u8,
}

#[derive(Serialize, Deserialize)]
pub struct EncMetadata {
    pub original_filename: String,
    pub original_size: u64,
    pub input_type: String,
    pub is_archive: bool,
}

pub fn write_binary_header<W: Write>(
    writer: &mut W,
    header: &EncHeader,
) -> Result<(), SecDropError> {
    let header_json = serde_json::to_vec(header)
        .map_err(|e| SecDropError::Format(format!("header serialize: {}", e)))?;
    let header_len: u16 = header_json
        .len()
        .try_into()
        .map_err(|_| SecDropError::Format("header too large".into()))?;
    writer.write_all(MAGIC)?;
    writer.write_all(&[FORMAT_VERSION])?;
    writer.write_all(&[header.credential_mode as u8])?;
    writer.write_all(&[header.aead_alg as u8])?;
    writer.write_all(&[header.kdf_alg as u8])?;
    writer.write_all(&header_len.to_le_bytes())?;
    writer.write_all(&header_json)?;
    Ok(())
}

pub fn read_binary_header<R: Read>(reader: &mut R) -> Result<(EncHeader, Vec<u8>), SecDropError> {
    let mut prefix = [0u8; 10];
    reader.read_exact(&mut prefix)?;
    if prefix[0..4] != *MAGIC {
        return Err(SecDropError::Format("invalid magic bytes".into()));
    }
    if prefix[4] != FORMAT_VERSION {
        return Err(SecDropError::Format(format!(
            "unsupported version: {}, expected {}",
            prefix[4], FORMAT_VERSION
        )));
    }
    let header_len = u16::from_le_bytes([prefix[8], prefix[9]]) as usize;
    let mut header_json = vec![0u8; header_len];
    reader.read_exact(&mut header_json)?;
    let header: EncHeader = serde_json::from_slice(&header_json)
        .map_err(|e| SecDropError::Format(format!("header deserialize: {}", e)))?;
    Ok((header, header_json))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn make_test_header() -> EncHeader {
        EncHeader {
            file_id: [0u8; 32],
            file_salt: [1u8; 32],
            kdf_salt: Some([2u8; 32]),
            credential_mode: CredentialMode::Password,
            aead_alg: AeadAlg::Aes256Gcm,
            kdf_alg: KdfAlg::Argon2id,
            argon2_mem_cost: Some(65536),
            argon2_time_cost: Some(3),
            argon2_parallelism: Some(4),
            split_total_volumes: None,
            split_volume_index: None,
            split_volume_size: None,
            created_at: "2026-07-03T00:00:00Z".to_string(),
            header_schema_version: 1,
        }
    }

    #[test]
    fn test_write_read_header_roundtrip() {
        let header = make_test_header();
        let mut buf = Vec::new();
        write_binary_header(&mut buf, &header).unwrap();
        let (recovered, _header_bytes) = read_binary_header(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(header.file_id, recovered.file_id);
    }

    #[test]
    fn test_magic_mismatch_rejected() {
        let buf = vec![b'B', b'A', b'D', 0u8, 1u8, 0u8, 0u8, 0u8, 0u8, 0u8];
        assert!(read_binary_header(&mut Cursor::new(&buf)).is_err());
    }

    #[test]
    fn test_version_mismatch_rejected() {
        let buf = vec![b'S', b'D', b'R', b'P', 99u8, 0u8, 0u8, 0u8, 0u8, 0u8];
        assert!(read_binary_header(&mut Cursor::new(&buf)).is_err());
    }

    #[test]
    fn test_header_truncated_rejected() {
        let buf = vec![b'S', b'D', b'R', b'P', 1u8];
        assert!(read_binary_header(&mut Cursor::new(&buf)).is_err());
    }
}
