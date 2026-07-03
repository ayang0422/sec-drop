use serde::{Deserialize, Serialize};
use crate::error::SecDropError;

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

pub fn write_header<W: std::io::Write>(
    writer: &mut W,
    header: &EncHeader,
) -> Result<(), SecDropError> {
    let _ = (writer, header);
    todo!("write_header not yet implemented")
}

pub fn read_header<R: std::io::Read>(
    reader: &mut R,
) -> Result<(EncHeader, Vec<u8>), SecDropError> {
    let _ = reader;
    todo!("read_header not yet implemented")
}
