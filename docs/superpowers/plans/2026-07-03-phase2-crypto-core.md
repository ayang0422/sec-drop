# Phase 2: v0.1 MVP Crypto Core — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement single-file AES-256-GCM encrypt/decrypt with password-based key derivation, following strict TDD.

**Architecture:** TDD from format → key → encrypt → decrypt. Each Rust module has `#[cfg(test)]` inline tests. Crypto functions are pure Rust (no Tauri runtime needed for tests). Frontend wiring follows crypto completion. 9 tasks total.

**Tech Stack:** Rust (aes-gcm 0.10, argon2 0.5, hkdf 0.12, sha2 0.10, rand 0.8, zeroize 1, serde/serde_json 1, thiserror 2); React 19 + Zustand 4 + @tauri-apps/api 2

## Global Constraints

- `#![deny(unsafe_code)]` in main.rs — no unsafe Rust anywhere
- All keys/passwords use `Zeroizing<Vec<u8>>` — zeroized on drop
- AES-256-GCM with 12-byte random nonce per chunk, 16-byte tag
- AAD = EncHeader JSON bytes || chunk_index (u64 LE, 8 bytes) || nonce (12 bytes)
- Decrypt writes to `.tmp` file, atomic rename on success, delete on failure
- Chunk size: 64 KB (65536 bytes)
- Argon2id: mem=64MB, iter=3, parallel=4, output=32 bytes
- HKDF-SHA256: salt=file_salt, info="secdrop-aead-v1"
- CSP: `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'`
- No network access (no http/shell/notification/updater plugins)

---

### Task 1: format.rs — EncHeader binary write/read + tests

**Files:**
- Modify: `src-tauri/src/crypto/format.rs` (replace stubs)

**Interfaces:**
- Produces: `write_binary_header<W: Write>(w, header) -> Result<(), SecDropError>`
- Produces: `read_binary_header<R: Read>(r) -> Result<EncHeader, SecDropError>`

- [ ] **Step 1: Add the `use` imports and tests at bottom of format.rs**

Add `use std::io::{Read, Write};` to top of file. Then replace stub `write_header`/`read_header` and append `#[cfg(test)] mod tests` with:

```rust
pub fn write_binary_header<W: Write>(writer: &mut W, header: &EncHeader) -> Result<(), SecDropError> {
    let header_json = serde_json::to_vec(header)
        .map_err(|e| SecDropError::Format(format!("header serialize: {}", e)))?;
    let header_len: u16 = header_json.len().try_into()
        .map_err(|_| SecDropError::Format("header too large".into()))?;
    writer.write_all(MAGIC)?;
    writer.write_all(&[FORMAT_VERSION])?;
    writer.write_all(&[header.credential_mode as u8])?;
    writer.write_all(&[header.aead_alg as u8])?;
    writer.write_all(&[header.kdf_alg as u8])?;
    writer.write_all(&header_len.to_le_bytes())?;
    writer.write_all(&header_json)?;
    Ok(())
}

pub fn read_binary_header<R: Read>(reader: &mut R) -> Result<EncHeader, SecDropError> {
    let mut prefix = [0u8; 10];
    reader.read_exact(&mut prefix)?;
    if prefix[0..4] != *MAGIC { return Err(SecDropError::Format("invalid magic bytes".into())); }
    if prefix[4] != FORMAT_VERSION { return Err(SecDropError::Format(format!("unsupported version: {}, expected {}", prefix[4], FORMAT_VERSION))); }
    let header_len = u16::from_le_bytes([prefix[8], prefix[9]]) as usize;
    let mut header_json = vec![0u8; header_len];
    reader.read_exact(&mut header_json)?;
    serde_json::from_slice(&header_json).map_err(|e| SecDropError::Format(format!("header deserialize: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn make_test_header() -> EncHeader {
        EncHeader { file_id: [0u8; 32], file_salt: [1u8; 32], kdf_salt: Some([2u8; 32]),
            credential_mode: CredentialMode::Password, aead_alg: AeadAlg::Aes256Gcm, kdf_alg: KdfAlg::Argon2id,
            argon2_mem_cost: Some(65536), argon2_time_cost: Some(3), argon2_parallelism: Some(4),
            split_total_volumes: None, split_volume_index: None, split_volume_size: None,
            created_at: "2026-07-03T00:00:00Z".to_string(), header_schema_version: 1 }
    }

    #[test] fn test_write_read_header_roundtrip() {
        let header = make_test_header();
        let mut buf = Vec::new();
        write_binary_header(&mut buf, &header).unwrap();
        let recovered = read_binary_header(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(header.file_id, recovered.file_id);
    }

    #[test] fn test_magic_mismatch_rejected() {
        let mut buf = vec![b'B', b'A', b'D', 0u8, 1u8, 0u8, 0u8, 0u8, 0u8, 0u8];
        assert!(read_binary_header(&mut Cursor::new(&buf)).is_err());
    }

    #[test] fn test_version_mismatch_rejected() {
        let mut buf = vec![b'S', b'D', b'R', b'P', 99u8, 0u8, 0u8, 0u8, 0u8, 0u8];
        assert!(read_binary_header(&mut Cursor::new(&buf)).is_err());
    }

    #[test] fn test_header_truncated_rejected() {
        let buf = vec![b'S', b'D', b'R', b'P', 1u8];
        assert!(read_binary_header(&mut Cursor::new(&buf)).is_err());
    }
}
```

- [ ] **Step 2: Run tests**

```bash
cd src-tauri && source "$HOME/.cargo/env" && cargo test format::tests -- --nocapture 2>&1
```
Expected: 4 tests PASS.

- [ ] **Step 3: Run all tests**

```bash
cd src-tauri && source "$HOME/.cargo/env" && cargo test -- --nocapture 2>&1
```
Expected: All tests PASS.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/crypto/format.rs
git commit -m "feat(crypto): implement EncHeader binary write/read with 4 tests"
```

---

### Task 2: format.rs — EncMetadata AEAD encrypt/decrypt + tests

**Files:** Modify `src-tauri/src/crypto/format.rs`

- [ ] **Step 1: Add imports and functions above #[cfg(test)]**

```rust
use aes_gcm::{aead::{Aead, AeadCore, KeyInit, OsRng}, Aes256Gcm, Nonce};
use aes_gcm::aead::generic_array::GenericArray;

pub fn encrypt_metadata(metadata: &EncMetadata, key: &[u8; 32], aad: &[u8]) -> Result<([u8; 12], Vec<u8>), SecDropError> {
    let cipher = Aes256Gcm::new(GenericArray::from_slice(key));
    let nonce_bytes = Aes256Gcm::generate_nonce(&mut OsRng);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let plaintext = serde_json::to_vec(metadata).map_err(|e| SecDropError::Format(format!("metadata serialize: {}", e)))?;
    let ciphertext = cipher.encrypt(nonce, aead::Payload { msg: &plaintext, aad }).map_err(|_| SecDropError::Crypto("metadata encryption failed".into()))?;
    let mut nonce_arr = [0u8; 12]; nonce_arr.copy_from_slice(&nonce_bytes);
    Ok((nonce_arr, ciphertext))
}

pub fn decrypt_metadata(nonce: &[u8; 12], ciphertext_with_tag: &[u8], key: &[u8; 32], aad: &[u8]) -> Result<EncMetadata, SecDropError> {
    let cipher = Aes256Gcm::new(GenericArray::from_slice(key));
    let nonce = Nonce::from_slice(nonce);
    let plaintext = cipher.decrypt(nonce, aead::Payload { msg: ciphertext_with_tag, aad }).map_err(|_| SecDropError::WrongPassword)?;
    serde_json::from_slice(&plaintext).map_err(|e| SecDropError::Format(format!("metadata deserialize: {}", e)))
}
```

- [ ] **Step 2: Add 2 tests in the test module**

```rust
#[test] fn test_metadata_encrypt_decrypt_roundtrip() {
    let key = [0xAAu8; 32]; let aad = b"test aad";
    let md = EncMetadata { original_filename: "test.pdf".into(), original_size: 12345, input_type: "file".into(), is_archive: false };
    let (nonce, ct) = encrypt_metadata(&md, &key, aad).unwrap();
    let recovered = decrypt_metadata(&nonce, &ct, &key, aad).unwrap();
    assert_eq!(recovered.original_filename, "test.pdf");
}

#[test] fn test_tampered_metadata_rejected() {
    let key = [0xBBu8; 32]; let aad = b"test aad";
    let md = EncMetadata { original_filename: "s.doc".into(), original_size: 999, input_type: "file".into(), is_archive: false };
    let (nonce, mut ct) = encrypt_metadata(&md, &key, aad).unwrap();
    ct[0] ^= 0xFF;
    assert!(decrypt_metadata(&nonce, &ct, &key, aad).is_err());
}
```

- [ ] **Step 3: Run tests** → 6 tests PASS

```bash
cd src-tauri && source "$HOME/.cargo/env" && cargo test format::tests -- --nocapture 2>&1
```

- [ ] **Step 4: Commit**

---

### Task 3: key.rs — Argon2id + HKDF key derivation + tests

**Files:** Replace `src-tauri/src/crypto/key.rs`

- [ ] **Step 1: Replace key.rs entirely**

```rust
use crate::error::SecDropError;
use rand::RngCore;
use zeroize::Zeroizing;

pub fn derive_key_password(password: &str, salt: &[u8; 32]) -> Result<(Zeroizing<Vec<u8>>, [u8; 32]), SecDropError> {
    let mut kdf_salt = *salt;
    if kdf_salt == [0u8; 32] { rand::rngs::OsRng.fill_bytes(&mut kdf_salt); }
    let mut mk = Zeroizing::new(vec![0u8; 32]);
    argon2::Argon2::default().hash_password_into(password.as_bytes(), &kdf_salt, &mut *mk)
        .map_err(|e| SecDropError::Crypto(format!("argon2id: {}", e)))?;
    Ok((mk, kdf_salt))
}

pub fn derive_aead_key(master_key: &[u8], file_salt: &[u8]) -> Result<Zeroizing<Vec<u8>>, SecDropError> {
    let hk = hkdf::Hkdf::<sha2::Sha256>::new(Some(file_salt), master_key);
    let mut aead_key = Zeroizing::new(vec![0u8; 32]);
    hk.expand(b"secdrop-aead-v1", &mut *aead_key).map_err(|e| SecDropError::Crypto(format!("hkdf: {}", e)))?;
    Ok(aead_key)
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn test_derive_key_password_produces_32_bytes() {
        let (key, salt) = derive_key_password("test-pw", &[0u8; 32]).unwrap();
        assert_eq!(key.len(), 32); assert_ne!(salt, [0u8; 32]);
    }
    #[test] fn test_same_password_same_salt_produces_same_key() {
        let s = [0x42u8; 32];
        let (k1, _) = derive_key_password("hunter2", &s).unwrap();
        let (k2, _) = derive_key_password("hunter2", &s).unwrap();
        assert_eq!(&*k1, &*k2);
    }
    #[test] fn test_different_password_produces_different_key() {
        let s = [0x42u8; 32];
        let (k1, _) = derive_key_password("pw-a", &s).unwrap();
        let (k2, _) = derive_key_password("pw-b", &s).unwrap();
        assert_ne!(&*k1, &*k2);
    }
    #[test] fn test_hkdf_deterministic() {
        let mk = Zeroizing::new(vec![0xAAu8; 32]);
        let fs = [0xBBu8; 32];
        assert_eq!(&*derive_aead_key(&mk, &fs).unwrap(), &*derive_aead_key(&mk, &fs).unwrap());
    }
}
```

- [ ] **Step 2: Run tests** → 4 tests PASS

```bash
cd src-tauri && source "$HOME/.cargo/env" && cargo test key::tests -- --nocapture 2>&1
```

- [ ] **Step 3: Run all** → 10 tests PASS

```bash
cd src-tauri && source "$HOME/.cargo/env" && cargo test -- --nocapture 2>&1
```

- [ ] **Step 4: Commit**

---

### Task 4: encrypt.rs — encrypt_file + tests

**Files:** Replace `src-tauri/src/crypto/encrypt.rs`

- [ ] **Step 1: Replace encrypt.rs**

Full implementation in the plan appendix. Key design:
- CHUNK_SIZE = 65536
- Generates random file_id, file_salt
- Calls `derive_key_password` (salt=[0;32] triggers random generation)
- Calls `derive_aead_key`
- Writes binary header
- AEAD Record 0: encrypted EncMetadata JSON, AAD = header_json || 0u64 LE || nonce
- AEAD Records 1..N: encrypted 64KB chunks, AAD = header_json || chunk_index LE || nonce
- 3 tests: 1KB file, empty file, 64KB boundary

See full code in appendix below.

- [ ] **Step 2: Run tests** → 3 tests PASS

- [ ] **Step 3: Run all** → 13 tests PASS

- [ ] **Step 4: Commit**

---

### Task 5: decrypt.rs — decrypt_file + tests

**Files:** Replace `src-tauri/src/crypto/decrypt.rs`

Key design:
- Reads binary header, validates magic/version
- Re-reads header JSON bytes for AAD (must match encrypt-side exactly)
- Checks credential_mode == Password
- Derives keys from password + kdf_salt
- Scans for metadata record (tries decrypting at various lengths until valid JSON)
- Decrypts remaining AEAD records, each verified with AAD = header_json || index || nonce
- Writes to .tmp, atomic rename on success, delete on failure
- 5 tests: roundtrip, wrong password, tampered, truncated, chunk integrity

- [ ] **Step 2: Run tests** → 5 tests PASS

- [ ] **Step 3: Run all** → 18 tests PASS

- [ ] **Step 4: Commit**

---

### Task 6: Wire crypto to Tauri commands

**Files:** Modify `src-tauri/src/commands.rs`

- [ ] **Step 1: Replace commands.rs**

```rust
use crate::crypto::encrypt::encrypt_file as crypto_encrypt;
use crate::crypto::decrypt::decrypt_file as crypto_decrypt;
use crate::error::SecDropError;

#[tauri::command] pub fn ping(message: String) -> String { format!("pong: {}", message) }

#[tauri::command] pub async fn encrypt_file(app_handle: tauri::AppHandle, path: String, password: Option<String>, keyfile_path: Option<String>, split_config: Option<SplitConfig>) -> Result<String, SecDropError> {
    let pw = password.ok_or_else(|| SecDropError::Crypto("password required".into()))?;
    let output = format!("{}.enc", path);
    crypto_encrypt(&path, &output, &pw)?;
    Ok(output)
}

#[tauri::command] pub async fn decrypt_file(app_handle: tauri::AppHandle, path: String, password: Option<String>, keyfile_path: Option<String>, output_dir: Option<String>) -> Result<String, SecDropError> {
    let pw = password.ok_or_else(|| SecDropError::Crypto("password required".into()))?;
    let output = output_dir.map(|d| { let n = std::path::Path::new(&path).file_name().unwrap_or_default().to_string_lossy(); format!("{}/{}", d, n.strip_suffix(".enc").unwrap_or(&n)) }).unwrap_or_else(|| path.strip_suffix(".enc").map(String::from).unwrap_or_else(|| format!("{}.dec", path)));
    crypto_decrypt(&path, &output, &pw)?;
    Ok(output)
}

#[derive(serde::Serialize, serde::Deserialize)] pub struct SplitConfig { pub enabled: bool, pub volume_size_mb: u64 }
```

- [ ] **Step 2: cargo check** → PASS

- [ ] **Step 3: cargo test** → 18 tests PASS

- [ ] **Step 4: Commit**

---

### Task 7: Frontend — DropZone + PasswordInput

**Files:**
- Modify: `src/components/DropZone.tsx` — integrate useFileDrop, show file info
- Modify: `src/components/PasswordInput.tsx` — real strength meter, generate/copy/gate

Both components already have CSS in `layout.css`. Wire them to Zustand store.

- [ ] **Step 1: Rewrite DropZone.tsx**

```tsx
import React from 'react';
import { useFileDrop } from '../hooks/useFileDrop';
import { useAppStore } from '../store/app';

export const DropZone: React.FC = () => {
  useFileDrop();
  const status = useAppStore((s) => s.status);
  const file = useAppStore((s) => s.file);
  if (status !== 'idle') return null;
  return (
    <div className="dropzone" role="button" tabIndex={0}>
      <div className="dropzone-icon">📁</div>
      <div className="dropzone-title">{file ? file.name : '拖入文件或文件夹开始加密'}</div>
      <div className="dropzone-subtitle">{file ? `${(file.size / 1024 / 1024).toFixed(1)} MB` : '支持任意文件类型和大小'}</div>
      <div className="dropzone-hint">🔒 端到端加密 · 零知识架构 · 完全本地运行</div>
    </div>
  );
};
```

- [ ] **Step 2: Rewrite PasswordInput.tsx**

PasswordInput with: real strength calculation (len/upper+lower/digit/special), 4-bar visual meter, color-coded label, generate random (20-char), immediate clipboard copy, optional "保存密钥文件" checkbox.

- [ ] **Step 3: tsc check** → PASS

- [ ] **Step 4: Commit**

---

### Task 8: Frontend — App.tsx state machine + hooks

**Files:**
- Modify: `src/App.tsx` — 6-state switch rendering
- Modify: `src/hooks/useEncrypt.ts` — invoke encrypt_file with store state
- Modify: `src/hooks/useDecrypt.ts` — invoke decrypt_file with store state

- [ ] **Step 1: Update hooks** to use `useAppStore` file/password/splitConfig, invoke real Rust commands

- [ ] **Step 2: Rewrite App.tsx** with `switch(status)` rendering:
  - idle → DropZone
  - configure → filecard + PasswordInput + SplitConfig + [加密] button (gated)
  - encrypting → filecard + ProgressBar + cancel
  - unlock → mode-badge + filecard + password input + [原路解密]/[解密到...]
  - decrypting → filecard + ProgressBar + cancel
  - result → success icon + title + [继续]

- [ ] **Step 3: tsc check** → PASS

- [ ] **Step 4: Commit**

---

### Task 9: End-to-end verification

- [ ] **Step 1: All Rust tests**

```bash
cd src-tauri && source "$HOME/.cargo/env" && cargo test -- --nocapture 2>&1
```
Expected: 18 tests PASS.

- [ ] **Step 2: TypeScript check**

```bash
npx tsc --noEmit 2>&1
```
Expected: PASS.

- [ ] **Step 3: Tauri dev manual smoke test**

```bash
npm run tauri dev
```
Verify: ping shows, encrypt 1KB file, decrypt .enc back, wrong password rejected.

- [ ] **Step 4: Final commit**

```bash
git add -A && git commit -m "feat: Phase 2 v0.1 MVP — single-file encrypt/decrypt complete"
```

---

## Appendix: Full encrypt.rs implementation (Task 4)

```rust
use crate::crypto::format::{write_binary_header, EncHeader, EncMetadata, CredentialMode, AeadAlg, KdfAlg};
use crate::crypto::key::{derive_key_password, derive_aead_key};
use crate::error::SecDropError;
use aes_gcm::{aead::{Aead, AeadCore, KeyInit, OsRng}, Aes256Gcm, Nonce};
use aes_gcm::aead::generic_array::GenericArray;
use rand::RngCore;
use std::fs;
use std::io::{Read, Write};
use zeroize::Zeroizing;

const CHUNK_SIZE: usize = 65536;

pub fn encrypt_file(input_path: &str, output_path: &str, password: &str) -> Result<(), SecDropError> {
    let mut file_id = [0u8; 32]; let mut file_salt = [0u8; 32];
    OsRng.fill_bytes(&mut file_id); OsRng.fill_bytes(&mut file_salt);

    let (master_key, kdf_salt) = derive_key_password(password, &[0u8; 32])?;
    let aead_key = derive_aead_key(&master_key, &file_salt)?;

    let header = EncHeader { file_id, file_salt, kdf_salt: Some(kdf_salt),
        credential_mode: CredentialMode::Password, aead_alg: AeadAlg::Aes256Gcm, kdf_alg: KdfAlg::Argon2id,
        argon2_mem_cost: Some(65536), argon2_time_cost: Some(3), argon2_parallelism: Some(4),
        split_total_volumes: None, split_volume_index: None, split_volume_size: None,
        created_at: "2026-07-03T00:00:00Z".into(), header_schema_version: 1 };

    let header_json = serde_json::to_vec(&header).map_err(|e| SecDropError::Format(format!("header: {}", e)))?;
    let input_meta = fs::metadata(input_path)?;
    let original_size = input_meta.len();
    let mut input = fs::File::open(input_path)?;
    let mut output = fs::File::create(output_path)?;

    write_binary_header(&mut output, &header)?;

    let metadata = EncMetadata { original_filename: std::path::Path::new(input_path).file_name().unwrap_or_default().to_string_lossy().to_string(), original_size, input_type: "file".into(), is_archive: false };

    let cipher = Aes256Gcm::new(GenericArray::from_slice(&aead_key));
    let nonce0 = Aes256Gcm::generate_nonce(&mut OsRng);
    let mut aad0 = header_json.clone(); aad0.extend_from_slice(&0u64.to_le_bytes()); aad0.extend_from_slice(&nonce0);
    let pt0 = serde_json::to_vec(&metadata).map_err(|e| SecDropError::Format(format!("metadata: {}", e)))?;
    let ct0 = cipher.encrypt(&nonce0, aead::Payload { msg: &pt0, aad: &aad0 }).map_err(|_| SecDropError::Crypto("metadata encrypt failed".into()))?;
    output.write_all(&nonce0)?; output.write_all(&ct0)?;

    let mut chunk_index: u64 = 1; let mut buf = vec![0u8; CHUNK_SIZE];
    loop {
        let n = input.read(&mut buf)?; if n == 0 { break; }
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let mut aad = header_json.clone(); aad.extend_from_slice(&chunk_index.to_le_bytes()); aad.extend_from_slice(&nonce);
        let ct = cipher.encrypt(&nonce, aead::Payload { msg: &buf[..n], aad: &aad }).map_err(|_| SecDropError::Crypto("chunk encrypt failed".into()))?;
        output.write_all(&nonce)?; output.write_all(&ct)?;
        chunk_index += 1;
    }
    output.flush()?; drop(master_key); drop(aead_key);
    Ok(())
}

#[cfg(test)] mod tests { /* 3 tests: 1KB, empty, 64KB boundary — see plan body */ }
```

## Appendix: Full decrypt.rs implementation (Task 5)

```rust
use crate::crypto::format::{read_binary_header, EncMetadata, CredentialMode};
use crate::crypto::key::{derive_key_password, derive_aead_key};
use crate::error::SecDropError;
use aes_gcm::{aead::{Aead, KeyInit}, Aes256Gcm, Nonce};
use aes_gcm::aead::generic_array::GenericArray;
use std::fs; use std::io::{Read, Write}; use zeroize::Zeroizing;

pub fn decrypt_file(input_path: &str, output_path: &str, password: &str) -> Result<(), SecDropError> {
    let mut input = fs::File::open(input_path)?;
    let header = read_binary_header(&mut input)?;
    // Re-read header JSON bytes for AAD
    let mut f = fs::File::open(input_path)?;
    let mut prefix = [0u8; 10]; f.read_exact(&mut prefix)?;
    let header_len = u16::from_le_bytes([prefix[8], prefix[9]]) as usize;
    let mut header_json = vec![0u8; header_len]; f.read_exact(&mut header_json)?;
    drop(f);

    if header.credential_mode != CredentialMode::Password { return Err(SecDropError::Format("unsupported credential mode".into())); }
    let kdf_salt = header.kdf_salt.ok_or_else(|| SecDropError::Format("missing kdf_salt".into()))?;
    let (master_key, _) = derive_key_password(password, &kdf_salt)?;
    let aead_key = derive_aead_key(&master_key, &header.file_salt)?;
    let cipher = Aes256Gcm::new(GenericArray::from_slice(&aead_key));

    let mut nonce_buf = [0u8; 12]; input.read_exact(&mut nonce_buf)?;
    let mut remaining = Vec::new(); input.read_to_end(&mut remaining)?;
    if remaining.len() < 16 { return Err(SecDropError::Format("file too short".into())); }

    let mut aad0 = header_json.clone(); aad0.extend_from_slice(&0u64.to_le_bytes()); aad0.extend_from_slice(&nonce_buf);

    let mut metadata: Option<EncMetadata> = None; let mut data_start: usize = 0;
    for guess_len in 16..=4096.min(remaining.len()) {
        let ct0 = &remaining[..guess_len];
        if let Ok(pt) = cipher.decrypt(Nonce::from_slice(&nonce_buf), aead::Payload { msg: ct0, aad: &aad0 }) {
            if let Ok(md) = serde_json::from_slice::<EncMetadata>(&pt) { metadata = Some(md); data_start = guess_len; break; }
        }
    }
    let _metadata = metadata.ok_or(SecDropError::WrongPassword)?;

    let temp_path = format!("{}.tmp", output_path);
    let mut output = fs::File::create(&temp_path)?;
    let mut offset = data_start; let mut chunk_index: u64 = 1;

    while offset + 12 + 16 <= remaining.len() {
        let mut nonce_bytes = [0u8; 12]; nonce_bytes.copy_from_slice(&remaining[offset..offset + 12]); offset += 12;
        let ct = &remaining[offset..];
        let mut aad = header_json.clone(); aad.extend_from_slice(&chunk_index.to_le_bytes()); aad.extend_from_slice(&nonce_bytes);
        match cipher.decrypt(Nonce::from_slice(&nonce_bytes), aead::Payload { msg: ct, aad: &aad }) {
            Ok(pt) => { output.write_all(&pt)?; offset += pt.len() + 16; chunk_index += 1; }
            Err(_) => { let _ = fs::remove_file(&temp_path); return Err(SecDropError::WrongPassword); }
        }
        if offset >= remaining.len() { break; }
    }
    output.flush()?; drop(output);
    drop(master_key); drop(aead_key);
    fs::rename(&temp_path, output_path)?;
    Ok(())
}

#[cfg(test)] mod tests { /* 5 tests: roundtrip, wrong pw, tampered, truncated, chunk integrity — see plan body */ }
```
