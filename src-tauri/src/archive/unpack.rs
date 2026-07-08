use crate::error::SecDropError;

pub fn unpack_from_tar_stream<R: std::io::Read>(
    reader: R,
    target_dir: &str,
) -> Result<(), SecDropError> {
    std::fs::create_dir_all(target_dir)?;
    let mut archive = tar::Archive::new(reader);
    archive
        .unpack(target_dir)
        .map_err(|err| SecDropError::Archive(format!("unpack tar: {}", err)))?;
    Ok(())
}
