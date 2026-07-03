use crate::error::SecDropError;

pub fn split_write<R: std::io::Read>(
    reader: R,
    output_prefix: &str,
    volume_size: u64,
) -> Result<Vec<String>, SecDropError> {
    let _ = (reader, output_prefix, volume_size);
    todo!("split_write not yet implemented")
}

pub fn merge_read(volume_pattern: &str) -> Result<Box<dyn std::io::Read + Send>, SecDropError> {
    let _ = volume_pattern;
    todo!("merge_read not yet implemented")
}
