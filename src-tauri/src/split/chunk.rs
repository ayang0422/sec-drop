use crate::error::SecDropError;
use crate::split::metadata::{read_split_volume, write_split_volume, SplitMeta};
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::io::{Cursor, Write};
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

    let mut data = Vec::new();
    reader.read_to_end(&mut data)?;
    let original_size = data.len() as u64;
    let total_volumes = if data.is_empty() {
        0
    } else {
        ((original_size + volume_size - 1) / volume_size) as u32
    };
    let mut file_id = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut file_id);
    let header_hash: [u8; 32] = Sha256::digest(&data).into();

    let mut volumes = Vec::new();
    let output_dir = PathBuf::from(output_dir);
    std::fs::create_dir_all(&output_dir)?;
    let prefix_name = output_dir
        .file_name()
        .ok_or_else(|| SecDropError::Format("split output folder name missing".into()))?
        .to_string_lossy()
        .to_string();
    for (offset, payload) in data.chunks(volume_size as usize).enumerate() {
        if should_cancel() {
            cleanup_volumes(&volumes);
            let _ = std::fs::remove_dir(&output_dir);
            return Err(SecDropError::Canceled);
        }
        let index = offset as u32 + 1;
        let path = output_dir.join(format!("{}.{:03}", prefix_name, index));
        let mut output = std::fs::File::create(&path)?;
        let meta = SplitMeta {
            file_id,
            total_volumes,
            volume_index: index,
            volume_size,
            original_size,
            header_hash,
        };
        write_split_volume(&mut output, &meta, payload)?;
        output.flush()?;
        volumes.push(path.to_string_lossy().to_string());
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
    let first_path = split_dir.join(format!("{}.001", prefix_name));
    if !first_path.exists() {
        return Err(SecDropError::MissingVolumes(format!(
            "missing first volume: {}",
            first_path.display()
        )));
    }
    let (first_meta, first_payload) = read_split_volume(&mut std::fs::File::open(&first_path)?)?;
    if first_meta.volume_index != 1 {
        return Err(SecDropError::Format("first split volume index must be 1".into()));
    }
    let mut bytes = first_payload;

    for expected in 2..=first_meta.total_volumes {
        if should_cancel() {
            return Err(SecDropError::Canceled);
        }
        let volume = split_dir.join(format!("{}.{:03}", prefix_name, expected));
        if !volume.exists() {
            return Err(SecDropError::MissingVolumes(format!(
                "missing volume {}: {}",
                expected,
                volume.display()
            )));
        }
        let (meta, payload) = read_split_volume(&mut std::fs::File::open(&volume)?)?;
        validate_volume_metadata(&first_meta, &meta, expected)?;
        bytes.extend_from_slice(&payload);
    }

    let sibling_next = split_dir.join(format!("{}.{:03}", prefix_name, first_meta.total_volumes + 1));
    if sibling_next.exists() {
        return Err(SecDropError::MissingVolumes(format!(
            "unexpected extra volume {}",
            sibling_next.display()
        )));
    }

    let restored_hash: [u8; 32] = Sha256::digest(&bytes).into();
    if restored_hash != first_meta.header_hash {
        return Err(SecDropError::Format("split volume payload hash mismatch".into()));
    }
    if bytes.len() as u64 != first_meta.original_size {
        return Err(SecDropError::Format("split volume size mismatch".into()));
    }

    Ok(Box::new(Cursor::new(bytes)))
}

pub fn split_folder_required_message() -> String {
    "分卷文件解密需要选择加密后的文件夹进行才能进行解密".into()
}

fn validate_volume_metadata(
    expected: &SplitMeta,
    actual: &SplitMeta,
    expected_index: u32,
) -> Result<(), SecDropError> {
    if actual.file_id != expected.file_id
        || actual.total_volumes != expected.total_volumes
        || actual.volume_size != expected.volume_size
        || actual.original_size != expected.original_size
        || actual.header_hash != expected.header_hash
    {
        return Err(SecDropError::Format("split volume metadata mismatch".into()));
    }
    if actual.volume_index != expected_index {
        return Err(SecDropError::Format(format!(
            "split volume index mismatch: expected {}, got {}",
            expected_index, actual.volume_index
        )));
    }
    Ok(())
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

    #[test]
    fn split_write_embeds_metadata_in_each_volume() {
        let dir = unique_test_dir("split-metadata");
        std::fs::create_dir_all(&dir).unwrap();
        let split_dir = dir.join("movie.bin.enc");
        let data = b"abcdefghijklmnop";

        let volumes = split_write(&data[..], &split_dir.to_string_lossy(), 6).unwrap();

        let first =
            crate::split::metadata::read_split_metadata(&volumes[0]).expect("read first metadata");
        let second =
            crate::split::metadata::read_split_metadata(&volumes[1]).expect("read second metadata");
        assert_eq!(first.total_volumes, 3);
        assert_eq!(first.volume_index, 1);
        assert_eq!(second.volume_index, 2);
        assert_eq!(first.volume_size, 6);
        assert_eq!(first.original_size, data.len() as u64);
        assert_eq!(first.file_id, second.file_id);
    }

    #[test]
    fn merge_read_rejects_mixed_file_id_in_folder() {
        let dir = unique_test_dir("split-mixed-file-id");
        std::fs::create_dir_all(&dir).unwrap();
        let split_dir = dir.join("movie.bin.enc");
        let other_dir = dir.join("other.bin.enc");

        split_write(b"abcdefghijklmnop".as_slice(), &split_dir.to_string_lossy(), 6).unwrap();
        let other = split_write(b"qrstuvwxyz".as_slice(), &other_dir.to_string_lossy(), 6).unwrap();
        std::fs::copy(&other[1], split_dir.join("movie.bin.enc.002")).unwrap();

        match merge_read(&split_dir.to_string_lossy()) {
            Err(SecDropError::MissingVolumes(_)) | Err(SecDropError::Format(_)) => {}
            Err(other) => panic!("expected metadata mismatch failure, got {}", other),
            Ok(_) => panic!("expected mixed file_id failure"),
        }
    }

    fn unique_test_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("secdrop-{}-{}", name, nanos))
    }
}
