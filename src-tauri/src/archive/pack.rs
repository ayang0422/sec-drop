use crate::error::SecDropError;
use std::io::Cursor;

pub fn pack_to_tar_stream(source_dir: &str) -> Result<Box<dyn std::io::Read + Send>, SecDropError> {
    let source = std::path::Path::new(source_dir);
    if !source.is_dir() {
        return Err(SecDropError::Archive("source is not a directory".into()));
    }

    let mut bytes = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut bytes);
        builder
            .append_dir_all(".", source)
            .map_err(|err| SecDropError::Archive(format!("pack directory: {}", err)))?;
        builder
            .finish()
            .map_err(|err| SecDropError::Archive(format!("finish tar: {}", err)))?;
    }
    Ok(Box::new(Cursor::new(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::unpack::unpack_from_tar_stream;
    use std::io::Read;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn packs_directory_and_unpacks_nested_files() {
        let root = unique_test_dir("archive-pack");
        let source = root.join("source");
        let nested = source.join("nested");
        let target = root.join("target");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(source.join("hello.txt"), b"hello").unwrap();
        std::fs::write(nested.join("world.txt"), b"world").unwrap();

        let mut stream = pack_to_tar_stream(&source.to_string_lossy()).unwrap();
        let mut tar_bytes = Vec::new();
        stream.read_to_end(&mut tar_bytes).unwrap();
        unpack_from_tar_stream(&tar_bytes[..], &target.to_string_lossy()).unwrap();

        assert_eq!(std::fs::read(target.join("hello.txt")).unwrap(), b"hello");
        assert_eq!(
            std::fs::read(target.join("nested/world.txt")).unwrap(),
            b"world"
        );
    }

    fn unique_test_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("secdrop-{}-{}", name, nanos))
    }
}
