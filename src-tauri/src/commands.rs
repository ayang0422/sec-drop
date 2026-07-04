use crate::crypto::decrypt::decrypt_file as crypto_decrypt;
use crate::crypto::encrypt::encrypt_file as crypto_encrypt;
use crate::error::SecDropError;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[tauri::command]
pub fn ping(message: String) -> String {
    format!("pong: {}", message)
}

#[tauri::command]
pub async fn encrypt_file(
    _app_handle: tauri::AppHandle,
    path: String,
    password: Option<String>,
    _keyfile_path: Option<String>,
    _split_config: Option<SplitConfig>,
    save_password_file: Option<bool>,
) -> Result<String, SecDropError> {
    let pw = password.ok_or_else(|| SecDropError::Crypto("password required".into()))?;
    let output = format!("{}.enc", path);
    crypto_encrypt(&path, &output, &pw)?;
    if save_password_file.unwrap_or(false) {
        write_credential_file(Path::new(&path), Path::new(&output), &pw)?;
    }
    Ok(output)
}

#[tauri::command]
pub async fn decrypt_file(
    _app_handle: tauri::AppHandle,
    path: String,
    password: Option<String>,
    _keyfile_path: Option<String>,
    output_dir: Option<String>,
) -> Result<String, SecDropError> {
    let pw = password.ok_or_else(|| SecDropError::Crypto("password required".into()))?;
    let output = if let Some(dir) = output_dir {
        let fname = std::path::Path::new(&path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let base = fname
            .strip_suffix(".enc")
            .map(String::from)
            .unwrap_or(fname);
        format!("{}/{}", dir, base)
    } else {
        path.strip_suffix(".enc")
            .map(String::from)
            .unwrap_or_else(|| format!("{}.dec", path))
    };
    crypto_decrypt(&path, &output, &pw)?;
    Ok(output)
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SplitConfig {
    pub enabled: bool,
    pub volume_size_mb: u64,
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
    Ok(path)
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
}
