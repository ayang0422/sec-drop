use crate::error::SecDropError;

#[tauri::command]
pub fn ping(message: String) -> String {
    format!("pong: {}", message)
}

#[tauri::command]
pub async fn encrypt_file(
    path: String,
    password: Option<String>,
    keyfile_path: Option<String>,
    split_config: Option<SplitConfig>,
) -> Result<String, SecDropError> {
    let _ = (path, password, keyfile_path, split_config);
    todo!("encrypt_file not yet implemented")
}

#[tauri::command]
pub async fn decrypt_file(
    path: String,
    password: Option<String>,
    keyfile_path: Option<String>,
    output_dir: Option<String>,
) -> Result<String, SecDropError> {
    let _ = (path, password, keyfile_path, output_dir);
    todo!("decrypt_file not yet implemented")
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SplitConfig {
    pub enabled: bool,
    pub volume_size_mb: u64,
}
