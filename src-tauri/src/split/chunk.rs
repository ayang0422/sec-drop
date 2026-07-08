use crate::error::SecDropError;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

pub fn split_write<R: std::io::Read>(
    reader: R,
    output_prefix: &str,
    volume_size: u64,
) -> Result<Vec<String>, SecDropError> {
    split_write_with_cancel(reader, output_prefix, volume_size, || false)
}

pub fn split_write_with_cancel<R: std::io::Read, F>(
    mut reader: R,
    output_dir: &str,
    volume_size: u64,
    mut should_cancel: F,
) -> Result<Vec<String>, SecDropError>
where
    F: FnMut() -> bool,
{
    if volume_size == 0 {
        return Err(SecDropError::Format(
            "volume_size must be greater than zero".into(),
        ));
    }

    let mut volumes = Vec::new();
    let mut index = 1u32;
    let output_dir = PathBuf::from(output_dir);
    std::fs::create_dir_all(&output_dir)?;
    let prefix_name = output_dir
        .file_name()
        .ok_or_else(|| SecDropError::Format("split output folder name missing".into()))?
        .to_string_lossy()
        .to_string();
    loop {
        if should_cancel() {
            cleanup_volumes(&volumes);
            let _ = std::fs::remove_dir(&output_dir);
            return Err(SecDropError::Canceled);
        }
        let path = output_dir.join(format!("{}.{:03}", prefix_name, index));
        let mut output = std::fs::File::create(&path)?;
        let written = copy_limited(&mut reader, &mut output, volume_size)?;
        if written == 0 {
            let _ = std::fs::remove_file(&path);
            break;
        }
        output.flush()?;
        volumes.push(path.to_string_lossy().to_string());
        index += 1;
        if written < volume_size {
            break;
        }
    }
    Ok(volumes)
}

fn cleanup_volumes(volumes: &[String]) {
    for volume in volumes {
        let _ = std::fs::remove_file(volume);
    }
}

pub fn merge_read(volume_pattern: &str) -> Result<Box<dyn std::io::Read + Send>, SecDropError> {
    merge_read_with_cancel(volume_pattern, || false)
}

pub fn merge_read_with_cancel<F>(
    split_dir: &str,
    mut should_cancel: F,
) -> Result<Box<dyn std::io::Read + Send>, SecDropError>
where
    F: FnMut() -> bool,
{
    let split_dir = Path::new(split_dir);
    if !split_dir.is_dir() {
        return Err(SecDropError::MissingVolumes(split_folder_required_message()));
    }
    let prefix_name = split_dir
        .file_name()
        .ok_or_else(|| SecDropError::Format("split folder name missing".into()))?
        .to_string_lossy()
        .to_string();
    let mut bytes = Vec::new();
    let mut expected = 1u32;
    loop {
        if should_cancel() {
            return Err(SecDropError::Canceled);
        }
        let volume = split_dir.join(format!("{}.{:03}", prefix_name, expected));
        if !volume.exists() {
            if expected == 1 {
                return Err(SecDropError::MissingVolumes(format!(
                    "missing first volume: {}",
                    volume.display()
                )));
            }
            break;
        }
        bytes.extend_from_slice(&std::fs::read(&volume)?);
        expected += 1;
    }

    let sibling_next = split_dir.join(format!("{}.{:03}", prefix_name, expected + 1));
    if sibling_next.exists() {
        return Err(SecDropError::MissingVolumes(format!(
            "missing volume {} before {}",
            expected,
            sibling_next.display()
        )));
    }

    Ok(Box::new(Cursor::new(bytes)))
}

pub fn split_folder_required_message() -> String {
    "分卷文件解密需要选择加密后的文件夹进行才能进行解密".into()
}

fn copy_limited<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    limit: u64,
) -> Result<u64, SecDropError> {
    let mut remaining = limit;
    let mut written = 0u64;
    let mut buf = vec![0u8; 64 * 1024];
    while remaining > 0 {
        let max = std::cmp::min(buf.len() as u64, remaining) as usize;
        let n = reader.read(&mut buf[..max])?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        written += n as u64;
        remaining -= n as u64;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn split_write_creates_prefixed_folder_and_merge_read_roundtrip() {
        let dir = unique_test_dir("split-roundtrip");
        std::fs::create_dir_all(&dir).unwrap();
        let split_dir = dir.join("movie.bin.enc");
        let data = b"abcdefghijklmnop";

        let volumes = split_write(&data[..], &split_dir.to_string_lossy(), 6).unwrap();
        let mut merged = merge_read(&split_dir.to_string_lossy()).unwrap();
        let mut restored = Vec::new();
        merged.read_to_end(&mut restored).unwrap();

        assert_eq!(volumes.len(), 3);
        assert!(split_dir.is_dir());
        assert_eq!(
            PathBuf::from(&volumes[0]),
            split_dir.join("movie.bin.enc.001")
        );
        assert_eq!(restored, data);
    }

    #[test]
    fn merge_read_rejects_single_volume_file() {
        let dir = unique_test_dir("split-single-file");
        std::fs::create_dir_all(&dir).unwrap();
        let volume = dir.join("movie.bin.enc.001");
        std::fs::write(&volume, b"partial").unwrap();

        match merge_read(&volume.to_string_lossy()) {
            Err(SecDropError::MissingVolumes(_)) => {}
            Err(other) => panic!("expected MissingVolumes, got {}", other),
            Ok(_) => panic!("expected single volume file failure"),
        }
    }

    #[test]
    fn merge_read_rejects_missing_middle_volume_in_folder() {
        let dir = unique_test_dir("split-missing");
        std::fs::create_dir_all(&dir).unwrap();
        let split_dir = dir.join("movie.bin.enc");
        let data = b"abcdefghijklmnop";

        let volumes = split_write(&data[..], &split_dir.to_string_lossy(), 6).unwrap();
        std::fs::remove_file(&volumes[1]).unwrap();

        match merge_read(&split_dir.to_string_lossy()) {
            Err(SecDropError::MissingVolumes(_)) => {}
            Err(other) => panic!("expected MissingVolumes, got {}", other),
            Ok(_) => panic!("expected missing volume failure"),
        }
    }

    #[test]
    fn encrypted_split_folder_merges_and_decrypts_roundtrip() {
        let dir = unique_test_dir("split-encrypted-roundtrip");
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("video.mov");
        let enc = dir.join("video.mov.enc.tmp");
        let split_dir = dir.join("video.mov.enc");
        let output = dir.join("video.mov.out");
        let data = vec![0xABu8; 131_123];
        std::fs::write(&input, &data).unwrap();

        crate::crypto::encrypt::encrypt_path(
            &input.to_string_lossy(),
            &enc.to_string_lossy(),
            "test-password",
        )
        .unwrap();
        let encrypted = std::fs::File::open(&enc).unwrap();
        split_write(encrypted, &split_dir.to_string_lossy(), 32_768).unwrap();
        std::fs::remove_file(&enc).unwrap();

        let mut merged = merge_read(&split_dir.to_string_lossy()).unwrap();
        let merged_path = dir.join("merged.enc");
        let mut merged_file = std::fs::File::create(&merged_path).unwrap();
        std::io::copy(&mut merged, &mut merged_file).unwrap();
        drop(merged_file);
        crate::crypto::decrypt::decrypt_file(
            &merged_path.to_string_lossy(),
            &output.to_string_lossy(),
            "test-password",
        )
        .unwrap();

        assert_eq!(std::fs::read(&output).unwrap(), data);
    }

    fn unique_test_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("secdrop-{}-{}", name, nanos))
    }
}
