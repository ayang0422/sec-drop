use crate::crypto::format::{
    write_binary_header, AeadAlg, CredentialMode, EncHeader, EncMetadata, KdfAlg,
};
use crate::crypto::key::{derive_aead_key, derive_key_keyfile, derive_key_password};
use crate::error::SecDropError;
use aes_gcm::aead::generic_array::GenericArray;
use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng, Payload},
    Aes256Gcm,
};
use rand::RngCore;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

pub const CHUNK_SIZE: usize = 65536;

pub fn encrypt_file(
    input_path: &str,
    output_path: &str,
    password: &str,
) -> Result<(), SecDropError> {
    encrypt_file_with_progress(input_path, output_path, password, |_, _| Ok(()))
}

pub fn encrypt_path(
    input_path: &str,
    output_path: &str,
    password: &str,
) -> Result<(), SecDropError> {
    encrypt_path_with_progress(input_path, output_path, password, |_, _| Ok(()))
}

pub fn encrypt_file_with_progress<F>(
    input_path: &str,
    output_path: &str,
    password: &str,
    on_progress: F,
) -> Result<(), SecDropError>
where
    F: FnMut(u64, u64) -> Result<(), SecDropError>,
{
    encrypt_path_with_progress(input_path, output_path, password, on_progress)
}

pub fn encrypt_path_with_progress<F>(
    input_path: &str,
    output_path: &str,
    password: &str,
    on_progress: F,
) -> Result<(), SecDropError>
where
    F: FnMut(u64, u64) -> Result<(), SecDropError>,
{
    let (payload, metadata) = payload_from_path(input_path)?;
    let (master_key, kdf_salt) = derive_key_password(password, &[0u8; 32])?;
    encrypt_payload(
        &payload,
        metadata,
        output_path,
        CredentialMode::Password,
        KdfAlg::Argon2id,
        Some(kdf_salt),
        master_key,
        on_progress,
    )
}

pub fn encrypt_keyfile(
    input_path: &str,
    output_path: &str,
    keyfile_path: &str,
) -> Result<(), SecDropError> {
    encrypt_keyfile_with_progress(input_path, output_path, keyfile_path, |_, _| Ok(()))
}

pub fn encrypt_keyfile_with_progress<F>(
    input_path: &str,
    output_path: &str,
    keyfile_path: &str,
    on_progress: F,
) -> Result<(), SecDropError>
where
    F: FnMut(u64, u64) -> Result<(), SecDropError>,
{
    let mut key_material = Zeroizing::new(vec![0u8; 32]);
    OsRng.fill_bytes(&mut key_material);
    fs::write(keyfile_path, &*key_material)?;

    let (payload, metadata) = payload_from_path(input_path)?;

    encrypt_payload(
        &payload,
        metadata,
        output_path,
        CredentialMode::KeyFile,
        KdfAlg::None,
        None,
        key_material,
        on_progress,
    )
}

fn payload_from_path(input_path: &str) -> Result<(Vec<u8>, EncMetadata), SecDropError> {
    let input = Path::new(input_path);
    if input.is_dir() {
        let mut stream = crate::archive::pack::pack_to_tar_stream(input_path)?;
        let mut payload = Vec::new();
        stream.read_to_end(&mut payload)?;
        let original_filename = input
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let original_size = payload.len() as u64;
        return Ok((
            payload,
            EncMetadata {
                original_filename,
                original_size,
                input_type: "directory".into(),
                is_archive: true,
            },
        ));
    }

    let payload = fs::read(input_path)?;
    let original_size = payload.len() as u64;
    Ok((
        payload,
        EncMetadata {
            original_filename: input
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            original_size,
            input_type: "file".into(),
            is_archive: false,
        },
    ))
}

fn encrypt_payload<F>(
    payload: &[u8],
    metadata: EncMetadata,
    output_path: &str,
    credential_mode: CredentialMode,
    kdf_alg: KdfAlg,
    kdf_salt: Option<[u8; 32]>,
    master_key: Zeroizing<Vec<u8>>,
    mut on_progress: F,
) -> Result<(), SecDropError>
where
    F: FnMut(u64, u64) -> Result<(), SecDropError>,
{
    let mut file_id = [0u8; 32];
    let mut file_salt = [0u8; 32];
    OsRng.fill_bytes(&mut file_id);
    OsRng.fill_bytes(&mut file_salt);

    let aead_key = match credential_mode {
        CredentialMode::Password => derive_aead_key(&master_key, &file_salt)?,
        CredentialMode::KeyFile => derive_key_keyfile(&master_key, &file_salt)?,
    };

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let header = EncHeader {
        file_id,
        file_salt,
        kdf_salt,
        credential_mode,
        aead_alg: AeadAlg::Aes256Gcm,
        kdf_alg,
        argon2_mem_cost: (credential_mode == CredentialMode::Password).then_some(19456),
        argon2_time_cost: (credential_mode == CredentialMode::Password).then_some(2),
        argon2_parallelism: (credential_mode == CredentialMode::Password).then_some(1),
        split_total_volumes: None,
        split_volume_index: None,
        split_volume_size: None,
        created_at: format!("{}", ts.as_secs()),
        header_schema_version: 1,
    };

    let header_json =
        serde_json::to_vec(&header).map_err(|e| SecDropError::Format(format!("header: {}", e)))?;
    let temp_path = format!("{}.tmp", output_path);
    let result = (|| -> Result<(), SecDropError> {
        let mut output = fs::File::create(&temp_path)?;
        let mut processed_size = 0u64;
        let original_size = payload.len() as u64;

        write_binary_header(&mut output, &header)?;
        on_progress(processed_size, original_size)?;

        let cipher = Aes256Gcm::new(GenericArray::from_slice(&aead_key));
        let nonce0 = Aes256Gcm::generate_nonce(&mut OsRng);
        let mut aad0 = header_json.clone();
        aad0.extend_from_slice(&0u64.to_le_bytes());
        aad0.extend_from_slice(&nonce0);
        let pt0 = serde_json::to_vec(&metadata)
            .map_err(|e| SecDropError::Format(format!("metadata: {}", e)))?;
        let ct0 = cipher
            .encrypt(
                &nonce0,
                Payload {
                    msg: &pt0,
                    aad: &aad0,
                },
            )
            .map_err(|_| SecDropError::Crypto("metadata encrypt failed".into()))?;
        output.write_all(&nonce0)?;
        output.write_all(&ct0)?;

        let mut chunk_index: u64 = 1;
        let mut input = std::io::Cursor::new(payload);
        let mut buf = vec![0u8; CHUNK_SIZE];
        loop {
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
            let mut aad = header_json.clone();
            aad.extend_from_slice(&chunk_index.to_le_bytes());
            aad.extend_from_slice(&nonce);
            let ct = cipher
                .encrypt(
                    &nonce,
                    Payload {
                        msg: &buf[..n],
                        aad: &aad,
                    },
                )
                .map_err(|_| SecDropError::Crypto("chunk encrypt failed".into()))?;
            output.write_all(&nonce)?;
            output.write_all(&ct)?;
            processed_size += n as u64;
            on_progress(processed_size, original_size)?;
            chunk_index += 1;
        }
        output.flush()?;
        drop(output);
        fs::rename(&temp_path, output_path)?;
        Ok(())
    })();
    drop(master_key);
    drop(aead_key);
    if let Err(err) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(err);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_path(name: &str) -> String {
        format!("/tmp/secdrop_test_{}", name)
    }

    fn cleanup(path: &str) {
        let _ = fs::remove_file(path);
    }

    #[test]
    fn test_encrypt_1kb_file() {
        let input = test_path("enc_1kb_in");
        let output = test_path("enc_1kb_out");
        cleanup(&input);
        cleanup(&output);

        let data = vec![0xABu8; 1024];
        fs::write(&input, &data).unwrap();

        encrypt_file(&input, &output, "test-password").unwrap();

        let out_meta = fs::metadata(&output).unwrap();
        assert!(out_meta.len() > 1024);

        let mut magic = [0u8; 4];
        let mut f = fs::File::open(&output).unwrap();
        f.read_exact(&mut magic).unwrap();
        assert_eq!(&magic, b"SDRP");

        cleanup(&input);
        cleanup(&output);
    }

    #[test]
    fn test_encrypt_empty_file() {
        let input = test_path("enc_empty_in");
        let output = test_path("enc_empty_out");
        cleanup(&input);
        cleanup(&output);

        fs::write(&input, b"").unwrap();

        encrypt_file(&input, &output, "test-password").unwrap();

        let out_meta = fs::metadata(&output).unwrap();
        assert!(out_meta.len() > 10);

        cleanup(&input);
        cleanup(&output);
    }

    #[test]
    fn test_encrypt_64kb_boundary() {
        let input = test_path("enc_64kb_in");
        let output = test_path("enc_64kb_out");
        cleanup(&input);
        cleanup(&output);

        let data = vec![0xCDu8; CHUNK_SIZE];
        fs::write(&input, &data).unwrap();

        encrypt_file(&input, &output, "test-password").unwrap();

        let out_meta = fs::metadata(&output).unwrap();
        assert!(out_meta.len() > CHUNK_SIZE as u64);

        cleanup(&input);
        cleanup(&output);
    }

    #[test]
    fn test_encrypt_reports_progress_until_complete() {
        let input = test_path("enc_progress_in");
        let output = test_path("enc_progress_out");
        cleanup(&input);
        cleanup(&output);

        let data = vec![0xEFu8; CHUNK_SIZE + 17];
        fs::write(&input, &data).unwrap();
        let mut events = Vec::new();

        encrypt_file_with_progress(&input, &output, "test-password", |processed, total| {
            events.push((processed, total));
            Ok(())
        })
        .unwrap();

        assert_eq!(events.first(), Some(&(0, data.len() as u64)));
        assert_eq!(events.last(), Some(&(data.len() as u64, data.len() as u64)));
        assert!(events.len() >= 3);

        cleanup(&input);
        cleanup(&output);
    }

    #[test]
    fn test_encrypt_cancel_removes_partial_output() {
        let input = test_path("enc_cancel_in");
        let output = test_path("enc_cancel_out");
        cleanup(&input);
        cleanup(&output);
        cleanup(&format!("{}.tmp", output));

        fs::write(&input, vec![0xEFu8; CHUNK_SIZE + 17]).unwrap();

        let result =
            encrypt_path_with_progress(&input, &output, "test-password", |processed, _| {
                if processed > 0 {
                    return Err(SecDropError::Canceled);
                }
                Ok(())
            });

        assert!(matches!(result, Err(SecDropError::Canceled)));
        assert!(!std::path::Path::new(&output).exists());
        assert!(!std::path::Path::new(&format!("{}.tmp", output)).exists());

        cleanup(&input);
        cleanup(&output);
    }
}
