use crate::crypto::encrypt::CHUNK_SIZE;
use crate::crypto::format::{read_binary_header, CredentialMode};
use crate::crypto::key::{derive_aead_key, derive_key_keyfile, derive_key_password};
use crate::error::SecDropError;
use aes_gcm::aead::generic_array::GenericArray;
use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use std::fs;
use std::io::{Read, Write};
use zeroize::Zeroizing;

pub fn decrypt_file(
    input_path: &str,
    output_path: &str,
    password: &str,
) -> Result<(), SecDropError> {
    decrypt_file_with_progress_and_cancel(
        input_path,
        output_path,
        password,
        |_, _| Ok(()),
        || false,
    )
}

pub fn decrypt_file_with_cancel<F>(
    input_path: &str,
    output_path: &str,
    password: &str,
    should_cancel: F,
) -> Result<(), SecDropError>
where
    F: FnMut() -> bool,
{
    decrypt_file_with_progress_and_cancel(
        input_path,
        output_path,
        password,
        |_, _| Ok(()),
        should_cancel,
    )
}

pub fn decrypt_file_with_progress<F>(
    input_path: &str,
    output_path: &str,
    password: &str,
    on_progress: F,
) -> Result<(), SecDropError>
where
    F: FnMut(u64, u64) -> Result<(), SecDropError>,
{
    decrypt_file_with_progress_and_cancel(input_path, output_path, password, on_progress, || false)
}

pub fn decrypt_file_with_progress_and_cancel<F, C>(
    input_path: &str,
    output_path: &str,
    password: &str,
    on_progress: F,
    should_cancel: C,
) -> Result<(), SecDropError>
where
    F: FnMut(u64, u64) -> Result<(), SecDropError>,
    C: FnMut() -> bool,
{
    decrypt_with_master_key(
        input_path,
        output_path,
        CredentialSource::Password(password.to_string()),
        on_progress,
        should_cancel,
    )
}

pub fn decrypt_file_with_keyfile(
    input_path: &str,
    output_path: &str,
    keyfile_path: &str,
) -> Result<(), SecDropError> {
    decrypt_file_with_keyfile_cancel(input_path, output_path, keyfile_path, || false)
}

pub fn decrypt_file_with_keyfile_progress_and_cancel<F, C>(
    input_path: &str,
    output_path: &str,
    keyfile_path: &str,
    on_progress: F,
    should_cancel: C,
) -> Result<(), SecDropError>
where
    F: FnMut(u64, u64) -> Result<(), SecDropError>,
    C: FnMut() -> bool,
{
    let key_material = fs::read(keyfile_path)?;
    decrypt_with_master_key(
        input_path,
        output_path,
        CredentialSource::KeyFile(key_material),
        on_progress,
        should_cancel,
    )
}

pub fn decrypt_file_with_keyfile_cancel<F>(
    input_path: &str,
    output_path: &str,
    keyfile_path: &str,
    should_cancel: F,
) -> Result<(), SecDropError>
where
    F: FnMut() -> bool,
{
    decrypt_file_with_keyfile_progress_and_cancel(
        input_path,
        output_path,
        keyfile_path,
        |_, _| Ok(()),
        should_cancel,
    )
}

enum CredentialSource {
    Password(String),
    KeyFile(Vec<u8>),
}

fn decrypt_with_master_key(
    input_path: &str,
    output_path: &str,
    credential: CredentialSource,
    mut on_progress: impl FnMut(u64, u64) -> Result<(), SecDropError>,
    mut should_cancel: impl FnMut() -> bool,
) -> Result<(), SecDropError> {
    let mut input = fs::File::open(input_path)?;
    let (header, header_json) = read_binary_header(&mut input)?;

    let master_key = match (header.credential_mode, credential) {
        (CredentialMode::Password, CredentialSource::Password(password)) => {
            let kdf_salt = header
                .kdf_salt
                .ok_or_else(|| SecDropError::Format("missing kdf_salt".into()))?;
            derive_key_password(&password, &kdf_salt)?.0
        }
        (CredentialMode::KeyFile, CredentialSource::KeyFile(key_material)) => {
            Zeroizing::new(key_material)
        }
        (CredentialMode::Password, CredentialSource::KeyFile(_)) => {
            return Err(SecDropError::Format("password credential required".into()));
        }
        (CredentialMode::KeyFile, CredentialSource::Password(_)) => {
            return Err(SecDropError::Format("key file credential required".into()));
        }
    };
    let aead_key = match header.credential_mode {
        CredentialMode::Password => derive_aead_key(&master_key, &header.file_salt)?,
        CredentialMode::KeyFile => derive_key_keyfile(&master_key, &header.file_salt)?,
    };
    let cipher = Aes256Gcm::new(GenericArray::from_slice(&aead_key));

    // Read the first nonce (record 0 = metadata)
    let mut nonce_buf = [0u8; 12];
    input.read_exact(&mut nonce_buf)?;
    let mut remaining = Vec::new();
    input.read_to_end(&mut remaining)?;
    if remaining.len() < 16 {
        return Err(SecDropError::Format("file too short".into()));
    }

    let mut aad0 = header_json.clone();
    aad0.extend_from_slice(&0u64.to_le_bytes());
    aad0.extend_from_slice(&nonce_buf);

    // Scan metadata record: try decrypting at various lengths until valid JSON
    struct ScanResult {
        metadata: crate::crypto::format::EncMetadata,
        data_start: usize,
    }
    let mut scan: Option<ScanResult> = None;
    let max_guess = 4096.min(remaining.len());
    for guess_len in 16..=max_guess {
        let ct0 = &remaining[..guess_len];
        if let Ok(pt) = cipher.decrypt(
            Nonce::from_slice(&nonce_buf),
            Payload {
                msg: ct0,
                aad: &aad0,
            },
        ) {
            if let Ok(md) = serde_json::from_slice::<crate::crypto::format::EncMetadata>(&pt) {
                scan = Some(ScanResult {
                    metadata: md,
                    data_start: guess_len,
                });
                break;
            }
        }
    }
    let scan = scan.ok_or(SecDropError::WrongPassword)?;
    let metadata = scan.metadata;
    let mut offset = scan.data_start;

    let temp_path = if metadata.is_archive {
        format!("{}.tar.tmp", output_path)
    } else {
        format!("{}.tmp", output_path)
    };
    let result = (|| -> Result<(), SecDropError> {
        if should_cancel() {
            return Err(SecDropError::Canceled);
        }
        let mut output = fs::File::create(&temp_path)?;
        let mut chunk_index: u64 = 1;
        let mut decoded_bytes: u64 = 0;
        on_progress(decoded_bytes, metadata.original_size)?;

        while offset + 12 + 16 <= remaining.len() {
            if should_cancel() {
                return Err(SecDropError::Canceled);
            }
            let mut nonce_bytes = [0u8; 12];
            nonce_bytes.copy_from_slice(&remaining[offset..offset + 12]);
            offset += 12;

            let expected_pt_len =
                std::cmp::min(CHUNK_SIZE as u64, metadata.original_size - decoded_bytes) as usize;
            let ct_end = offset + expected_pt_len + 16;
            if ct_end > remaining.len() {
                return Err(SecDropError::Format("chunk truncated".into()));
            }
            let ct = &remaining[offset..ct_end];

            let mut aad = header_json.clone();
            aad.extend_from_slice(&chunk_index.to_le_bytes());
            aad.extend_from_slice(&nonce_bytes);

            match cipher.decrypt(
                Nonce::from_slice(&nonce_bytes),
                Payload { msg: ct, aad: &aad },
            ) {
                Ok(pt) => {
                    output.write_all(&pt)?;
                    decoded_bytes += pt.len() as u64;
                    on_progress(decoded_bytes, metadata.original_size)?;
                    offset = ct_end;
                    chunk_index += 1;
                }
                Err(_) => {
                    return Err(SecDropError::WrongPassword);
                }
            }
            if offset >= remaining.len() {
                break;
            }
        }

        if decoded_bytes != metadata.original_size {
            return Err(SecDropError::Format(format!(
                "size mismatch: decoded {} != original {}",
                decoded_bytes, metadata.original_size
            )));
        }

        output.flush()?;
        drop(output);
        drop(master_key);
        drop(aead_key);
        if metadata.is_archive {
            if should_cancel() {
                return Err(SecDropError::Canceled);
            }
            crate::archive::unpack::unpack_from_tar_stream(
                fs::File::open(&temp_path)?,
                output_path,
            )?;
            fs::remove_file(&temp_path)?;
        } else {
            fs::rename(&temp_path, output_path)?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::encrypt::{encrypt_file, encrypt_keyfile};
    use std::fs;

    fn test_path(name: &str) -> String {
        std::env::temp_dir()
            .join(format!("secdrop_{}", name))
            .to_string_lossy()
            .into_owned()
    }

    fn cleanup(path: &str) {
        let _ = fs::remove_file(path);
    }

    fn cleanup_dir(path: &str) {
        let _ = fs::remove_dir_all(path);
    }

    #[test]
    fn test_decrypt_roundtrip() {
        let input = test_path("dec_roundtrip_in");
        let enc = test_path("dec_roundtrip_enc");
        let output = test_path("dec_roundtrip_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        let data =
            b"Hello SecureDrop! This is a test file for roundtrip encryption and decryption.";
        fs::write(&input, data).unwrap();

        encrypt_file(&input, &enc, "test-password").unwrap();
        decrypt_file(&enc, &output, "test-password").unwrap();

        let decrypted = fs::read(&output).unwrap();
        assert_eq!(decrypted, data);

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }

    #[test]
    fn test_decrypt_keyfile_roundtrip_rejects_password_mode() {
        let input = test_path("dec_keyfile_in");
        let enc = test_path("dec_keyfile_enc");
        let key = test_path("dec_keyfile_key");
        let output = test_path("dec_keyfile_out");
        let wrong_output = test_path("dec_keyfile_wrong_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&key);
        cleanup(&output);
        cleanup(&wrong_output);

        fs::write(&input, b"keyfile data").unwrap();
        encrypt_keyfile(&input, &enc, &key).unwrap();

        assert_eq!(fs::metadata(&key).unwrap().len(), 32);
        assert!(decrypt_file(&enc, &wrong_output, "test-password").is_err());
        decrypt_file_with_keyfile(&enc, &output, &key).unwrap();

        assert_eq!(fs::read(&output).unwrap(), b"keyfile data");

        cleanup(&input);
        cleanup(&enc);
        cleanup(&key);
        cleanup(&output);
        cleanup(&wrong_output);
    }

    #[test]
    fn test_decrypt_directory_archive_roundtrip() {
        let source = test_path("dec_dir_source");
        let nested = format!("{}/nested", source);
        let enc = test_path("dec_dir_enc");
        let output = test_path("dec_dir_output");
        cleanup_dir(&source);
        cleanup(&enc);
        cleanup_dir(&output);

        fs::create_dir_all(&nested).unwrap();
        fs::write(format!("{}/hello.txt", source), b"hello").unwrap();
        fs::write(format!("{}/nested/world.txt", source), b"world").unwrap();

        crate::crypto::encrypt::encrypt_path(&source, &enc, "test-password").unwrap();
        decrypt_file(&enc, &output, "test-password").unwrap();

        assert_eq!(fs::read(format!("{}/hello.txt", output)).unwrap(), b"hello");
        assert_eq!(
            fs::read(format!("{}/nested/world.txt", output)).unwrap(),
            b"world"
        );

        cleanup_dir(&source);
        cleanup(&enc);
        cleanup_dir(&output);
    }

    #[test]
    fn test_decrypt_keyfile_directory_archive_roundtrip() {
        let source = test_path("dec_keyfile_dir_source");
        let nested = format!("{}/nested", source);
        let enc = test_path("dec_keyfile_dir_enc");
        let key = test_path("dec_keyfile_dir_key");
        let output = test_path("dec_keyfile_dir_output");
        cleanup_dir(&source);
        cleanup(&enc);
        cleanup(&key);
        cleanup_dir(&output);

        fs::create_dir_all(&nested).unwrap();
        fs::write(format!("{}/hello.txt", source), b"hello").unwrap();
        fs::write(format!("{}/nested/world.txt", source), b"world").unwrap();

        encrypt_keyfile(&source, &enc, &key).unwrap();
        decrypt_file_with_keyfile(&enc, &output, &key).unwrap();

        assert_eq!(fs::read(format!("{}/hello.txt", output)).unwrap(), b"hello");
        assert_eq!(
            fs::read(format!("{}/nested/world.txt", output)).unwrap(),
            b"world"
        );

        cleanup_dir(&source);
        cleanup(&enc);
        cleanup(&key);
        cleanup_dir(&output);
    }

    #[test]
    fn test_decrypt_roundtrip_128kb() {
        let input = test_path("dec_roundtrip128_in");
        let enc = test_path("dec_roundtrip128_enc");
        let output = test_path("dec_roundtrip128_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        let data = vec![0xBBu8; 131072];
        fs::write(&input, &data).unwrap();

        encrypt_file(&input, &enc, "test-password").unwrap();
        decrypt_file(&enc, &output, "test-password").unwrap();

        let decrypted = fs::read(&output).unwrap();
        assert_eq!(decrypted, data);

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }

    #[test]
    fn test_decrypt_wrong_password() {
        let input = test_path("dec_wrongpw_in");
        let enc = test_path("dec_wrongpw_enc");
        let output = test_path("dec_wrongpw_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        fs::write(&input, b"some data").unwrap();
        encrypt_file(&input, &enc, "correct-password").unwrap();

        let result = decrypt_file(&enc, &output, "wrong-password");
        assert!(result.is_err());

        // output.tmp should have been cleaned up on error
        assert!(!fs::metadata(&format!("{}.tmp", output)).is_ok());

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }

    #[test]
    fn test_decrypt_cancel_removes_partial_output() {
        let input = test_path("dec_cancel_in");
        let enc = test_path("dec_cancel_enc");
        let output = test_path("dec_cancel_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
        cleanup(&format!("{}.tmp", output));

        fs::write(&input, vec![0xBBu8; CHUNK_SIZE + 17]).unwrap();
        encrypt_file(&input, &enc, "test-password").unwrap();

        let mut checks = 0usize;
        let result = decrypt_file_with_cancel(&enc, &output, "test-password", || {
            checks += 1;
            checks > 1
        });

        assert!(matches!(result, Err(SecDropError::Canceled)));
        assert!(!std::path::Path::new(&output).exists());
        assert!(!std::path::Path::new(&format!("{}.tmp", output)).exists());

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }

    #[test]
    fn test_decrypt_reports_progress_until_complete() {
        let input = test_path("dec_progress_in");
        let enc = test_path("dec_progress_enc");
        let output = test_path("dec_progress_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        let data = vec![0xCCu8; CHUNK_SIZE + 17];
        fs::write(&input, &data).unwrap();
        encrypt_file(&input, &enc, "test-password").unwrap();
        let mut events = Vec::new();

        decrypt_file_with_progress(&enc, &output, "test-password", |processed, total| {
            events.push((processed, total));
            Ok(())
        })
        .unwrap();

        assert_eq!(events.first(), Some(&(0, data.len() as u64)));
        assert_eq!(events.last(), Some(&(data.len() as u64, data.len() as u64)));
        assert!(events.len() >= 3);

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }

    #[test]
    fn test_decrypt_tampered_ciphertext() {
        let input = test_path("dec_tamper_in");
        let enc = test_path("dec_tamper_enc");
        let output = test_path("dec_tamper_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        fs::write(&input, b"tamper test data").unwrap();
        encrypt_file(&input, &enc, "test-password").unwrap();

        // Read and tamper with encrypted file (flip a byte in the first chunk)
        let mut enc_data = fs::read(&enc).unwrap();
        // Find a byte past the header + metadata record
        if enc_data.len() > 100 {
            enc_data[80] ^= 0xFF;
        }
        fs::write(&enc, &enc_data).unwrap();

        let result = decrypt_file(&enc, &output, "test-password");
        assert!(result.is_err());

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }

    #[test]
    fn test_decrypt_truncated_file() {
        let input = test_path("dec_trunc_in");
        let enc = test_path("dec_trunc_enc");
        let output = test_path("dec_trunc_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        fs::write(&input, b"truncation test data").unwrap();
        encrypt_file(&input, &enc, "test-password").unwrap();

        // Truncate the encrypted file to only the header
        let enc_data = fs::read(&enc).unwrap();
        let header_end = 10 + u16::from_le_bytes([enc_data[8], enc_data[9]]) as usize;
        fs::write(&enc, &enc_data[..header_end]).unwrap();

        let result = decrypt_file(&enc, &output, "test-password");
        assert!(result.is_err());

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }

    #[test]
    fn test_decrypt_chunk_integrity() {
        let input = test_path("dec_chunk_in");
        let enc = test_path("dec_chunk_enc");
        let output = test_path("dec_chunk_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        // Use data larger than one chunk to test multi-chunk integrity
        let data = vec![0xAAu8; 70000];
        fs::write(&input, &data).unwrap();
        encrypt_file(&input, &enc, "test-password").unwrap();

        // Flip a byte mid-file after AEAD records start
        let mut enc_data = fs::read(&enc).unwrap();
        let header_end = 10 + u16::from_le_bytes([enc_data[8], enc_data[9]]) as usize;

        // Find a position in the second record (past metadata nonce+ct + first chunk nonce+ct)
        // Metadata = nonce(12) + ct(variable)
        // We'll target a byte around header + 200
        let target = header_end + 200;
        if target < enc_data.len() {
            enc_data[target] ^= 0xFF;
        }
        fs::write(&enc, &enc_data).unwrap();

        let result = decrypt_file(&enc, &output, "test-password");
        assert!(result.is_err());

        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);
    }
}
