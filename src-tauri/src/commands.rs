use crate::crypto::decrypt::{
    decrypt_file_with_keyfile_progress_and_cancel as crypto_decrypt_keyfile,
    decrypt_file_with_progress_and_cancel as crypto_decrypt,
};
use crate::crypto::encrypt::{
    encrypt_keyfile_with_progress as crypto_encrypt_keyfile,
    encrypt_path_with_progress as crypto_encrypt_with_progress,
};
use crate::error::SecDropError;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, State};

#[tauri::command]
pub fn ping(message: String) -> String {
    format!("pong: {}", message)
}

#[tauri::command]
pub fn get_path_info(path: String) -> Result<PathInfo, SecDropError> {
    path_info(Path::new(&path))
}

#[tauri::command]
pub fn cancel_current_operation(control: State<'_, OperationControl>) {
    control.cancel();
}

#[tauri::command]
pub async fn encrypt_file(
    app_handle: tauri::AppHandle,
    control: State<'_, OperationControl>,
    path: String,
    password: Option<String>,
    keyfile_path: Option<String>,
    split_config: Option<SplitConfig>,
    save_password_file: Option<bool>,
    output_dir: Option<String>,
) -> Result<String, SecDropError> {
    control.reset();
    let output = encrypt_output_path(Path::new(&path), output_dir);
    let output_string = output.to_string_lossy().to_string();
    let password_for_credential = password.clone();
    let cancel_flag = control.token();
    match password {
        Some(pw) => {
            let progress_handle = app_handle.clone();
            let encrypt_path = path.clone();
            let encrypt_output = output_string.clone();
            let cancel_flag = cancel_flag.clone();
            tauri::async_runtime::spawn_blocking(move || {
                let mut last_emit_at = Instant::now();
                let mut last_emit_bytes = 0u64;
                crypto_encrypt_with_progress(
                    &encrypt_path,
                    &encrypt_output,
                    &pw,
                    |bytes_processed, total_bytes| {
                        if cancel_flag.load(Ordering::SeqCst) {
                            return Err(SecDropError::Canceled);
                        }
                        let is_boundary = bytes_processed == 0 || bytes_processed >= total_bytes;
                        let enough_bytes =
                            bytes_processed.saturating_sub(last_emit_bytes) >= 16 * 1024 * 1024;
                        let enough_time = last_emit_at.elapsed() >= Duration::from_millis(250);
                        if !is_boundary && !enough_bytes && !enough_time {
                            return Ok(());
                        }
                        last_emit_at = Instant::now();
                        last_emit_bytes = bytes_processed;
                        progress_handle
                            .emit(
                                "encrypt-progress",
                                ProgressPayload {
                                    bytes_processed,
                                    total_bytes,
                                },
                            )
                            .map_err(|err| {
                                SecDropError::Io(std::io::Error::new(
                                    std::io::ErrorKind::Other,
                                    err,
                                ))
                            })?;
                        Ok(())
                    },
                )
            })
            .await
            .map_err(|err| SecDropError::Crypto(format!("encrypt task failed: {}", err)))??;
        }
        None => {
            let key_path = keyfile_path
                .map(PathBuf::from)
                .unwrap_or_else(|| output.with_extension("key"));
            let encrypt_path = path.clone();
            let encrypt_output = output_string.clone();
            let encrypt_key = key_path.to_string_lossy().to_string();
            let cancel_flag = cancel_flag.clone();
            tauri::async_runtime::spawn_blocking(move || {
                crypto_encrypt_keyfile(&encrypt_path, &encrypt_output, &encrypt_key, |_, _| {
                    if cancel_flag.load(Ordering::SeqCst) {
                        return Err(SecDropError::Canceled);
                    }
                    Ok(())
                })
            })
            .await
            .map_err(|err| SecDropError::Crypto(format!("encrypt task failed: {}", err)))??;
        }
    }
    if save_password_file.unwrap_or(false) {
        if let Some(pw) = password_for_credential {
            write_credential_file(Path::new(&path), &output, &pw)?;
        }
    }
    if split_config
        .as_ref()
        .map(|config| config.enabled)
        .unwrap_or(false)
    {
        let config = split_config.unwrap();
        let volume_size = config.volume_size_mb * 1024 * 1024;
        let split_folder = split_output_folder(&output);
        let split_source = split_source_temp_path(&output);
        std::fs::rename(&output, &split_source)?;
        let data = std::fs::File::open(&split_source)?;
        let split_cancel = control.token();
        let split_result = crate::split::chunk::split_write_with_cancel(
            data,
            &split_folder.to_string_lossy(),
            volume_size,
            || split_cancel.load(Ordering::SeqCst),
        );
        let _ = std::fs::remove_file(&split_source);
        let volumes = split_result?;
        return Ok(volumes.join("\n"));
    }
    Ok(output_string)
}

#[tauri::command]
pub async fn decrypt_file(
    app_handle: tauri::AppHandle,
    control: State<'_, OperationControl>,
    path: String,
    password: Option<String>,
    keyfile_path: Option<String>,
    output_dir: Option<String>,
) -> Result<String, SecDropError> {
    control.reset();
    let output = decrypt_output_path(Path::new(&path), output_dir);
    let output_string = output.to_string_lossy().to_string();
    let cancel_flag = control.token();
    let source_kind = decrypt_source_kind(Path::new(&path))?;
    let decrypt_input;
    let source_path = if matches!(source_kind, DecryptSourceKind::SplitFolder) {
        let merge_cancel = cancel_flag.clone();
        let mut merged = crate::split::chunk::merge_read_with_cancel(&path, || {
            merge_cancel.load(Ordering::SeqCst)
        })?;
        let temp = split_merge_temp_path(Path::new(&path));
        let mut temp_file = std::fs::File::create(&temp)?;
        std::io::copy(&mut merged, &mut temp_file)?;
        std::io::Write::flush(&mut temp_file)?;
        drop(temp_file);
        decrypt_input = temp;
        decrypt_input.to_string_lossy().to_string()
    } else {
        path.clone()
    };
    let decrypt_source = source_path.clone();
    let decrypt_output = output_string.clone();
    let progress_handle = app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut last_emit_at = Instant::now();
        let mut last_emit_bytes = 0u64;
        let mut emit_progress = |bytes_processed: u64, total_bytes: u64| {
            if cancel_flag.load(Ordering::SeqCst) {
                return Err(SecDropError::Canceled);
            }
            let is_boundary = bytes_processed == 0 || bytes_processed >= total_bytes;
            let enough_bytes = bytes_processed.saturating_sub(last_emit_bytes) >= 16 * 1024 * 1024;
            let enough_time = last_emit_at.elapsed() >= Duration::from_millis(250);
            if !is_boundary && !enough_bytes && !enough_time {
                return Ok(());
            }
            last_emit_at = Instant::now();
            last_emit_bytes = bytes_processed;
            progress_handle
                .emit(
                    "decrypt-progress",
                    ProgressPayload {
                        bytes_processed,
                        total_bytes,
                    },
                )
                .map_err(|err| {
                    SecDropError::Io(std::io::Error::new(std::io::ErrorKind::Other, err))
                })?;
            Ok(())
        };
        if let Some(keyfile) = keyfile_path {
            crypto_decrypt_keyfile(
                &decrypt_source,
                &decrypt_output,
                &keyfile,
                &mut emit_progress,
                || cancel_flag.load(Ordering::SeqCst),
            )
        } else {
            let pw = password.ok_or_else(|| SecDropError::Crypto("password required".into()))?;
            crypto_decrypt(
                &decrypt_source,
                &decrypt_output,
                &pw,
                &mut emit_progress,
                || cancel_flag.load(Ordering::SeqCst),
            )
        }
    })
    .await
    .map_err(|err| SecDropError::Crypto(format!("decrypt task failed: {}", err)))??;
    if matches!(source_kind, DecryptSourceKind::SplitFolder) {
        let _ = std::fs::remove_file(&source_path);
    }
    Ok(output_string)
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SplitConfig {
    pub enabled: bool,
    pub volume_size_mb: u64,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PathInfo {
    pub size: u64,
    pub is_directory: bool,
}

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProgressPayload {
    pub bytes_processed: u64,
    pub total_bytes: u64,
}

#[derive(Clone, Default)]
pub struct OperationControl {
    canceled: Arc<AtomicBool>,
}

impl OperationControl {
    fn token(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.canceled)
    }

    fn reset(&self) {
        self.canceled.store(false, Ordering::SeqCst);
    }

    fn cancel(&self) {
        self.canceled.store(true, Ordering::SeqCst);
    }
}

fn path_info(path: &Path) -> Result<PathInfo, SecDropError> {
    let metadata = std::fs::metadata(path)?;
    Ok(PathInfo {
        size: metadata.len(),
        is_directory: metadata.is_dir(),
    })
}

fn write_credential_file(
    input_path: &Path,
    output_path: &Path,
    password: &str,
) -> Result<(), SecDropError> {
    let credential_path = credential_file_path(input_path, output_path)?;
    let file_name = input_path
        .file_name()
        .ok_or_else(|| SecDropError::Format("input file name missing".into()))?
        .to_string_lossy();
    let content = credential_file_content(&file_name, &output_path.to_string_lossy(), password);
    std::fs::write(credential_path, content)?;
    Ok(())
}

fn credential_file_path(input_path: &Path, output_path: &Path) -> Result<PathBuf, SecDropError> {
    let file_name = input_path
        .file_name()
        .ok_or_else(|| SecDropError::Format("input file name missing".into()))?
        .to_string_lossy();
    let credential_name = format!("{}-密钥.txt", file_name);

    let path = match output_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(credential_name),
        _ => PathBuf::from(credential_name),
    };
    Ok(available_output_path(&path))
}

fn encrypt_output_path(input_path: &Path, output_dir: Option<String>) -> PathBuf {
    let file_name = input_path
        .file_name()
        .unwrap_or_else(|| input_path.as_os_str())
        .to_string_lossy();
    let output_name = format!("{}.enc", file_name);
    let candidate = if let Some(dir) = output_dir {
        PathBuf::from(dir).join(output_name)
    } else {
        match input_path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.join(output_name),
            _ => PathBuf::from(output_name),
        }
    };
    available_output_path(&candidate)
}

fn decrypt_output_path(input_path: &Path, output_dir: Option<String>) -> PathBuf {
    let file_name = input_path
        .file_name()
        .unwrap_or_else(|| input_path.as_os_str())
        .to_string_lossy()
        .to_string();
    let normalized_name = strip_split_suffix(&file_name).unwrap_or(file_name);
    let output_name = normalized_name
        .strip_suffix(".enc")
        .map(String::from)
        .unwrap_or_else(|| format!("{}.dec", normalized_name));
    let candidate = if let Some(dir) = output_dir {
        PathBuf::from(dir).join(output_name)
    } else {
        match input_path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.join(output_name),
            _ => PathBuf::from(output_name),
        }
    };
    available_output_path(&candidate)
}

fn is_split_volume(path: &Path) -> bool {
    path.to_string_lossy()
        .rsplit_once('.')
        .map(|(_, ext)| ext.len() == 3 && ext.chars().all(|c| c.is_ascii_digit()))
        .unwrap_or(false)
}

#[derive(Debug, PartialEq, Eq)]
enum DecryptSourceKind {
    NormalFile,
    SplitFolder,
}

fn decrypt_source_kind(path: &Path) -> Result<DecryptSourceKind, SecDropError> {
    if path.is_dir() {
        return Ok(DecryptSourceKind::SplitFolder);
    }
    if is_split_volume(path) {
        return Err(SecDropError::MissingVolumes(
            crate::split::chunk::split_folder_required_message(),
        ));
    }
    Ok(DecryptSourceKind::NormalFile)
}

fn split_output_folder(output_path: &Path) -> PathBuf {
    output_path.to_path_buf()
}

fn strip_split_suffix(file_name: &str) -> Option<String> {
    let (prefix, ext) = file_name.rsplit_once('.')?;
    if ext.len() == 3 && ext.chars().all(|c| c.is_ascii_digit()) {
        return Some(prefix.to_string());
    }
    None
}

fn split_merge_temp_path(path: &Path) -> PathBuf {
    let mut temp = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let file_name = path
        .file_name()
        .unwrap_or_else(|| path.as_os_str())
        .to_string_lossy();
    temp.push(format!("secdrop-merge-{}-{}.enc", file_name, nanos));
    temp
}

fn split_source_temp_path(path: &Path) -> PathBuf {
    let mut temp = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let file_name = path
        .file_name()
        .unwrap_or_else(|| path.as_os_str())
        .to_string_lossy();
    temp.push(format!("secdrop-split-source-{}-{}", file_name, nanos));
    temp
}

fn available_output_path(candidate: &Path) -> PathBuf {
    if !candidate.exists() {
        return candidate.to_path_buf();
    }

    for index in 1.. {
        let next = candidate_with_index(candidate, index);
        if !next.exists() {
            return next;
        }
    }

    candidate.to_path_buf()
}

fn candidate_with_index(candidate: &Path, index: u32) -> PathBuf {
    let suffix = format!(" ({})", index);
    let file_name = candidate
        .file_name()
        .unwrap_or_else(|| candidate.as_os_str())
        .to_string_lossy();
    let stem = candidate
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| file_name.to_string());
    let next_name = match candidate.extension() {
        Some(extension) => format!("{}{}.{}", stem, suffix, extension.to_string_lossy()),
        None => format!("{}{}", stem, suffix),
    };

    match candidate.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(next_name),
        _ => PathBuf::from(next_name),
    }
}

fn credential_file_content(file_name: &str, output_path: &str, password: &str) -> String {
    let encrypted_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();

    format!(
        "SecureDrop 加密凭证\n文件名: {}\n加密产物: {}\n密码: {}\n加密时间: {} Unix\n",
        file_name, output_path, password, encrypted_at
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn credential_file_path_uses_source_filename_next_to_encrypted_file() {
        let output = Path::new("/tmp/secure-drop/红楼梦.txt.enc");
        let input = Path::new("/tmp/secure-drop/红楼梦.txt");

        let path = credential_file_path(input, output).unwrap();

        assert_eq!(path, Path::new("/tmp/secure-drop/红楼梦.txt-密钥.txt"));
    }

    #[test]
    fn credential_file_content_contains_filename_output_and_password() {
        let content = credential_file_content("红楼梦.txt", "/tmp/红楼梦.txt.enc", "Pw123456!");

        assert!(content.contains("文件名: 红楼梦.txt"));
        assert!(content.contains("加密产物: /tmp/红楼梦.txt.enc"));
        assert!(content.contains("密码: Pw123456!"));
    }

    #[test]
    fn path_info_reads_file_size_from_metadata() {
        let dir = unique_test_dir("path-info-file");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("large.bin");
        std::fs::write(&file, vec![1u8; 4097]).unwrap();

        let info = path_info(&file).unwrap();

        assert_eq!(
            info,
            PathInfo {
                size: 4097,
                is_directory: false,
            }
        );
    }

    #[test]
    fn path_info_marks_directories() {
        let dir = unique_test_dir("path-info-dir");
        std::fs::create_dir_all(&dir).unwrap();

        let info = path_info(&dir).unwrap();

        assert!(info.is_directory);
    }

    #[test]
    fn available_output_path_appends_browser_style_suffix_before_extension() {
        let dir = unique_test_dir("available-output");
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("红楼梦.txt.enc");
        let first_duplicate = dir.join("红楼梦.txt (1).enc");
        std::fs::write(&original, "existing").unwrap();
        std::fs::write(&first_duplicate, "existing").unwrap();

        let path = available_output_path(&original);

        assert_eq!(path, dir.join("红楼梦.txt (2).enc"));
    }

    #[test]
    fn encrypt_output_path_uses_selected_directory_and_avoids_overwrite() {
        let dir = unique_test_dir("encrypt-output");
        std::fs::create_dir_all(&dir).unwrap();
        let input = Path::new("/tmp/source/红楼梦.txt");
        std::fs::write(dir.join("红楼梦.txt.enc"), "existing").unwrap();

        let path = encrypt_output_path(input, Some(dir.to_string_lossy().to_string()));

        assert_eq!(path, dir.join("红楼梦.txt (1).enc"));
    }

    #[test]
    fn decrypt_output_path_uses_selected_directory_and_avoids_overwrite() {
        let dir = unique_test_dir("decrypt-output");
        std::fs::create_dir_all(&dir).unwrap();
        let input = Path::new("/tmp/source/红楼梦.txt.enc");
        std::fs::write(dir.join("红楼梦.txt"), "existing").unwrap();

        let path = decrypt_output_path(input, Some(dir.to_string_lossy().to_string()));

        assert_eq!(path, dir.join("红楼梦 (1).txt"));
    }

    #[test]
    fn credential_file_path_avoids_overwriting_existing_key_file() {
        let dir = unique_test_dir("credential-output");
        std::fs::create_dir_all(&dir).unwrap();
        let input = Path::new("/tmp/source/红楼梦.txt");
        let output = dir.join("红楼梦.txt.enc");
        std::fs::write(dir.join("红楼梦.txt-密钥.txt"), "existing").unwrap();

        let path = credential_file_path(input, &output).unwrap();

        assert_eq!(path, dir.join("红楼梦.txt-密钥 (1).txt"));
    }

    #[test]
    fn split_output_folder_uses_encrypted_output_name() {
        let output = Path::new("/tmp/secure-drop/video.mov.enc");

        let folder = split_output_folder(output);

        assert_eq!(folder, Path::new("/tmp/secure-drop/video.mov.enc"));
    }

    #[test]
    fn decrypt_input_rejects_single_split_volume_file() {
        let file = Path::new("/tmp/secure-drop/video.mov.enc.001");

        match decrypt_source_kind(file) {
            Err(SecDropError::MissingVolumes(_)) => {}
            Err(other) => panic!("expected MissingVolumes, got {}", other),
            Ok(_) => panic!("expected single split volume rejection"),
        }
    }

    #[test]
    fn decrypt_input_accepts_split_folder() {
        let dir = unique_test_dir("split-folder-kind").join("video.mov.enc");
        std::fs::create_dir_all(&dir).unwrap();

        assert!(matches!(
            decrypt_source_kind(&dir),
            Ok(DecryptSourceKind::SplitFolder)
        ));
    }

    fn unique_test_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("secdrop-{}-{}", name, nanos))
    }
}
