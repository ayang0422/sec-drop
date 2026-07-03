use crate::crypto::decrypt::decrypt_file as crypto_decrypt;
use crate::crypto::encrypt::encrypt_file as crypto_encrypt;
use crate::error::SecDropError;

#[tauri::command]
pub fn ping(message: String) -> String {
    format!("pong: {}", message)
}

#[tauri::command]
pub async fn encrypt_file(
    app_handle: tauri::AppHandle,
    path: String,
    password: Option<String>,
    keyfile_path: Option<String>,
    split_config: Option<SplitConfig>,
) -> Result<String, SecDropError> {
    let pw = password.ok_or_else(|| SecDropError::Crypto("password required".into()))?;
    let output = format!("{}.enc", path);
    crypto_encrypt(&path, &output, &pw)?;
    Ok(output)
}

#[tauri::command]
pub async fn decrypt_file(
    app_handle: tauri::AppHandle,
    path: String,
    password: Option<String>,
    keyfile_path: Option<String>,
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
