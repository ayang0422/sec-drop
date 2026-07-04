# Phase 2: v0.1 MVP Crypto Core — Design Spec

## Overview

实现单文件 AES-256-GCM 加密/解密闭环：拖入文件 → 密码加密 → .enc；拖入 .enc → 密码解密 → 原文件。严格 TDD 顺序开发。

## 1. .enc File Format

```
┌──────────────────────────────────────────────┐
│  MAGIC      4 bytes  "SDRP"                  │  ← plaintext
│  VERSION    1 byte   0x01                    │
│  CRED_MODE  1 byte   0=Password, 1=KeyFile   │
│  AEAD_ALG   1 byte   1=AES-256-GCM           │
│  KDF_ALG    1 byte   0=None, 1=Argon2id      │
│  HEADER_LEN 2 bytes  u16 LE                  │
├──────────────────────────────────────────────┤
│  EncHeader   N bytes  JSON (serde)           │  ← plaintext, AAD-authenticated
├──────────────────────────────────────────────┤
│  [AEAD Record 0]                             │  ← encrypted metadata
│    nonce: 12 bytes, tag: 16 bytes            │
│    ciphertext: EncMetadata JSON              │
│  [AEAD Record 1]                             │  ← file data chunk 0
│    nonce: 12 bytes, tag: 16 bytes            │
│    ciphertext: file data (≤64KB)             │
│  [AEAD Record 2..] ...                       │  ← subsequent chunks
└──────────────────────────────────────────────┘
```

### AAD Construction
```
AAD = EncHeader_JSON_bytes || chunk_index (u64 LE, 8 bytes) || nonce (12 bytes)
```

- Each record binds to the full header + its own position + its own nonce
- Reordering, insertion, deletion of any record → AEAD tag failure

### Chunk Size
- Fixed 64 KB (65536 bytes)
- Last chunk may be smaller (including empty file = 1 metadata-only record)

### Temporary File Strategy
- Decrypt to `<output>.tmp` → verify all records → atomic `rename` to `<output>`
- On error, delete `.tmp` file

## 2. Key Derivation

### Password Mode
```
password → Argon2id(mem=64MB, iter=3, parallel=4) → master_key (32 bytes)
master_key + file_salt → HKDF-SHA256(info="secdrop-aead-v1") → aead_key (32 bytes)
```

### Key File Mode (Phase 3, stub only in Phase 2)
```
keyfile (32 bytes raw) → master_key
master_key + file_salt → HKDF-SHA256(info="secdrop-aead-v1") → aead_key (32 bytes)
```

### Security
- Every encryption generates new random `file_salt` and `kdf_salt` (32 bytes each)
- `Zeroizing<Vec<u8>>` for master_key and aead_key
- `#![deny(unsafe_code)]` enforced

## 3. Encrypt Stream

```
encrypt_stream(input_path, output_path, password):
  1. Generate random file_id[32], file_salt[32], kdf_salt[32]
  2. master_key = derive_key_password(password, kdf_salt)
  3. aead_key = derive_aead_key(master_key, file_salt)
  4. Build EncHeader, serialize to JSON → header_json
  5. Write file header (MAGIC..HEADER_LEN + header_json)
  6. AEAD Record 0: encrypt EncMetadata JSON
     AAD = header_json || 0u64 LE || nonce
  7. Loop: read 64KB plaintext → AEAD Record N+1
     AAD = header_json || (N+1)u64 LE || nonce
     Each chunk uses fresh random nonce
  8. zeroize(aead_key, master_key)
```

## 4. Decrypt Stream

```
decrypt_stream(input_path, output_path, password):
  1. Read file header → validate MAGIC, VERSION
  2. Read header_json → deserialize EncHeader
  3. Check credential_mode == Password
  4. master_key = derive_key_password(password, kdf_salt)
  5. aead_key = derive_aead_key(master_key, file_salt)
  6. Open output.tmp for writing
  7. Loop: read each AEAD record (nonce + tag + ciphertext)
     AAD = header_json || chunk_index_u64 LE || nonce
     Decrypt + verify tag
     Tag failure → delete output.tmp → return WrongPassword
  8. Record 0 plaintext → deserialize EncMetadata
  9. Records 1..N plaintext → write to output.tmp
  10. atomic rename(output.tmp → output_path)
  11. zeroize(aead_key, master_key)
```

## 5. Progress Reporting

Rust → React via Tauri events:

```rust
app_handle.emit("encrypt-progress", Payload {
    percent: f64,
    speed_mbps: f64,
    eta_secs: f64,
})?;
```

Frontend:
```typescript
listen<ProgressPayload>("encrypt-progress", (event) => {
    store.setProgress(event.payload);
});
```

## 6. Frontend State Machine

```
IDLE → CONFIGURE → ENCRYPTING → RESULT
IDLE → UNLOCK → DECRYPTING → RESULT
```

| State | View | Key Interactions |
|-------|------|-----------------|
| IDLE | DropZone (dashed border) | Drag file → CONFIGURE; drag .enc → UNLOCK |
| CONFIGURE | PasswordInput + strength + credential export | Generate random password and copy immediately, optional "保存密钥文件" checkbox, [加密] |
| ENCRYPTING | ProgressBar + cancel | Real-time % + MB/s + ETA |
| UNLOCK | PasswordInput + .key drop zone | [原路解密] + [解密到...] |
| DECRYPTING | ProgressBar + cancel | Same as ENCRYPTING |
| RESULT | Success icon + file card | [打开文件夹] + [继续] |

### Auto Mode Detection
- `.enc` extension → `mode=decrypt`, `status=unlock`
- Everything else → `mode=encrypt`, `status=configure`

### Credential Gate (FR-04.10)
- Random password generated → copy directly to clipboard and show success/fallback toast
- Password ≥ 8 chars → [加密] enabled; no "我已保存密码" gate
- User-typed password ≥ 8 chars → [加密] enabled immediately

## 7. TDD Test Plan (16 cases)

### 2.1.1 format.rs (4 tests)
- `test_write_read_header_roundtrip`
- `test_magic_mismatch_rejected`
- `test_version_mismatch_rejected`
- `test_header_truncated_rejected`

### 2.1.2 format.rs metadata (2 tests)
- `test_metadata_encrypt_decrypt_roundtrip`
- `test_tampered_metadata_rejected`

### 2.1.3 key.rs (4 tests)
- `test_argon2id_produces_32_byte_key`
- `test_same_password_same_params_produces_same_key`
- `test_different_salt_produces_different_key`
- `test_hkdf_derive_aead_key_deterministic`

### 2.1.4 encrypt.rs (3 tests)
- `test_encrypt_1kb_file_roundtrip`
- `test_encrypt_empty_file`
- `test_encrypt_64kb_boundary`

### 2.1.5 decrypt.rs (5 tests)
- `test_wrong_password_rejected`
- `test_tampered_ciphertext_rejected`
- `test_truncated_file_rejected`
- `test_chunk_reorder_rejected`
- (2.1.4 roundtrip test doubles as decrypt verification)

## 8. Dependencies

### Rust
Already in Cargo.toml: `aes-gcm 0.10`, `argon2 0.5`, `hkdf 0.12`, `sha2 0.10`, `rand 0.8`, `zeroize 1`, `serde 1`, `serde_json 1`, `thiserror 2`

### Frontend
Already in package.json: `react 19`, `zustand 4`, `@tauri-apps/api 2`
