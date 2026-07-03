use crate::error::SecDropError;

pub fn unpack_from_tar_stream<R: std::io::Read>(
    reader: R,
    target_dir: &str,
) -> Result<(), SecDropError> {
    let _ = (reader, target_dir);
    todo!("unpack_from_tar_stream not yet implemented")
}
