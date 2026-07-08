pub mod archive;
pub mod commands;
pub mod crypto;
pub mod error;
pub mod split;

use commands::{
    cancel_current_operation, decrypt_file, encrypt_file, get_path_info, ping, OperationControl,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(OperationControl::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            ping,
            get_path_info,
            cancel_current_operation,
            encrypt_file,
            decrypt_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running securedrop");
}
