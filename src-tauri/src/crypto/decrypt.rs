use crate::crypto::format::{read_binary_header, EncMetadata, CredentialMode};
use crate::crypto::key::{derive_key_password, derive_aead_key};
use crate::error::SecDropError;
use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use aes_gcm::aead::generic_array::GenericArray;
use std::fs;
use std::io::{Read, Write};

pub fn decrypt_file(input_path: &str, output_path: &str, password: &str) -> Result<(), SecDropError> {
    let mut input = fs::File::open(input_path)?;
    let header = read_binary_header(&mut input)?;

    // Re-read header JSON bytes from file for exact AAD construction
    let mut f = fs::File::open(input_path)?;
    let mut prefix = [0u8; 10];
    f.read_exact(&mut prefix)?;
    let header_len = u16::from_le_bytes([prefix[8], prefix[9]]) as usize;
    let mut header_json = vec![0u8; header_len];
    f.read_exact(&mut header_json)?;
    drop(f);

    if header.credential_mode != CredentialMode::Password {
        return Err(SecDropError::Format("unsupported credential mode".into()));
    }
    let kdf_salt = header
        .kdf_salt
        .ok_or_else(|| SecDropError::Format("missing kdf_salt".into()))?;
    let (master_key, _) = derive_key_password(password, &kdf_salt)?;
    let aead_key = derive_aead_key(&master_key, &header.file_salt)?;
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
    let mut metadata: Option<EncMetadata> = None;
    let mut data_start: usize = 0;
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
            if let Ok(md) = serde_json::from_slice::<EncMetadata>(&pt) {
                metadata = Some(md);
                data_start = guess_len;
                break;
            }
        }
    }
    let _metadata = metadata.ok_or(SecDropError::WrongPassword)?;

    let temp_path = format!("{}.tmp", output_path);
    let mut output = fs::File::create(&temp_path)?;
    let mut offset = data_start;
    let mut chunk_index: u64 = 1;

    while offset + 12 + 16 <= remaining.len() {
        let mut nonce_bytes = [0u8; 12];
        nonce_bytes.copy_from_slice(&remaining[offset..offset + 12]);
        offset += 12;
        let ct = &remaining[offset..];

        let mut aad = header_json.clone();
        aad.extend_from_slice(&chunk_index.to_le_bytes());
        aad.extend_from_slice(&nonce_bytes);

        match cipher.decrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: ct,
                aad: &aad,
            },
        ) {
            Ok(pt) => {
                output.write_all(&pt)?;
                offset += pt.len() + 16;
                chunk_index += 1;
            }
            Err(_) => {
                let _ = fs::remove_file(&temp_path);
                return Err(SecDropError::WrongPassword);
            }
        }
        if offset >= remaining.len() {
            break;
        }
    }

    output.flush()?;
    drop(output);
    drop(master_key);
    drop(aead_key);
    fs::rename(&temp_path, output_path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::encrypt::encrypt_file;
    use std::fs;

    fn test_path(name: &str) -> String {
        format!("/tmp/secdrop_{}", name)
    }

    fn cleanup(path: &str) {
        let _ = fs::remove_file(path);
    }

    #[test]
    fn test_decrypt_roundtrip() {
        let input = test_path("dec_roundtrip_in");
        let enc = test_path("dec_roundtrip_enc");
        let output = test_path("dec_roundtrip_out");
        cleanup(&input);
        cleanup(&enc);
        cleanup(&output);

        let data = b"Hello SecureDrop! This is a test file for roundtrip encryption and decryption.";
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
