use crate::error::SecDropError;

pub fn pack_to_tar_stream(source_dir: &str) -> Result<Box<dyn std::io::Read + Send>, SecDropError> {
    let _ = source_dir;
    todo!("pack_to_tar_stream not yet implemented")
}
