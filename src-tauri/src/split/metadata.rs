use crate::error::SecDropError;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

const SPLIT_MAGIC: &[u8; 8] = b"SDVOL1\0\0";

#[derive(Serialize, Deserialize, Clone)]
pub struct SplitMeta {
    pub file_id: [u8; 32],
    pub total_volumes: u32,
    pub volume_index: u32,
    pub volume_size: u64,
    pub original_size: u64,
    pub header_hash: [u8; 32],
}

pub fn read_split_metadata(path: &str) -> Result<SplitMeta, SecDropError> {
    let mut file = std::fs::File::open(path)?;
    let (meta, _) = read_split_volume(&mut file)?;
    Ok(meta)
}

pub fn write_split_metadata(path: &str, meta: &SplitMeta) -> Result<(), SecDropError> {
    let mut file = std::fs::File::create(path)?;
    write_split_volume(&mut file, meta, &[])
}

pub(crate) fn write_split_volume<W: Write>(
    writer: &mut W,
    meta: &SplitMeta,
    payload: &[u8],
) -> Result<(), SecDropError> {
    let metadata_json = serde_json::to_vec(meta)
        .map_err(|err| SecDropError::Format(format!("split metadata: {}", err)))?;
    if metadata_json.len() > u32::MAX as usize {
        return Err(SecDropError::Format("split metadata too large".into()));
    }
    writer.write_all(SPLIT_MAGIC)?;
    writer.write_all(&(metadata_json.len() as u32).to_le_bytes())?;
    writer.write_all(&metadata_json)?;
    writer.write_all(payload)?;
    Ok(())
}

pub(crate) fn read_split_volume<R: Read>(
    reader: &mut R,
) -> Result<(SplitMeta, Vec<u8>), SecDropError> {
    let mut magic = [0u8; 8];
    reader.read_exact(&mut magic)?;
    if &magic != SPLIT_MAGIC {
        return Err(SecDropError::Format("invalid split volume magic".into()));
    }

    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let metadata_len = u32::from_le_bytes(len_buf) as usize;
    if metadata_len == 0 || metadata_len > 64 * 1024 {
        return Err(SecDropError::Format("invalid split metadata length".into()));
    }

    let mut metadata_json = vec![0u8; metadata_len];
    reader.read_exact(&mut metadata_json)?;
    let meta = serde_json::from_slice::<SplitMeta>(&metadata_json)
        .map_err(|err| SecDropError::Format(format!("split metadata: {}", err)))?;
    let mut payload = Vec::new();
    reader.read_to_end(&mut payload)?;
    Ok((meta, payload))
}
