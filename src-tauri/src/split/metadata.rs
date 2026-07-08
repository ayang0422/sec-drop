use crate::error::SecDropError;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct SplitMeta {
    pub file_id: [u8; 32],
    pub total_volumes: u32,
    pub volume_index: u32,
    pub volume_size: u64,
    pub original_size: u64,
}

pub fn read_split_metadata(path: &str) -> Result<SplitMeta, SecDropError> {
    let _ = path;
    todo!("read_split_metadata not yet implemented")
}

pub fn write_split_metadata(path: &str, meta: &SplitMeta) -> Result<(), SecDropError> {
    let _ = (path, meta);
    todo!("write_split_metadata not yet implemented")
}
