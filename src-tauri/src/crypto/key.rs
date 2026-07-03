use crate::error::SecDropError;
use zeroize::Zeroizing;

pub fn derive_key_password(password: &str) -> Result<(Zeroizing<Vec<u8>>, Vec<u8>), SecDropError> {
    let _ = password;
    todo!("derive_key_password not yet implemented")
}

pub fn derive_key_keyfile(key_material: &[u8; 32], file_salt: &[u8; 32]) -> Result<Zeroizing<Vec<u8>>, SecDropError> {
    let _ = (key_material, file_salt);
    todo!("derive_key_keyfile not yet implemented")
}

pub fn derive_aead_key(master_key: &[u8], file_salt: &[u8]) -> Result<Zeroizing<Vec<u8>>, SecDropError> {
    let _ = (master_key, file_salt);
    todo!("derive_aead_key not yet implemented")
}
