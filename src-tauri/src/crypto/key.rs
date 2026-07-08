use crate::error::SecDropError;
use rand::RngCore;
use zeroize::Zeroizing;

pub fn derive_key_password(
    password: &str,
    salt: &[u8; 32],
) -> Result<(Zeroizing<Vec<u8>>, [u8; 32]), SecDropError> {
    let mut kdf_salt = *salt;
    if kdf_salt == [0u8; 32] {
        rand::rngs::OsRng.fill_bytes(&mut kdf_salt);
    }
    let mut mk = Zeroizing::new(vec![0u8; 32]);
    argon2::Argon2::default()
        .hash_password_into(password.as_bytes(), &kdf_salt, &mut *mk)
        .map_err(|e| SecDropError::Crypto(format!("argon2id: {}", e)))?;
    Ok((mk, kdf_salt))
}

pub fn derive_aead_key(
    master_key: &[u8],
    file_salt: &[u8],
) -> Result<Zeroizing<Vec<u8>>, SecDropError> {
    let hk = hkdf::Hkdf::<sha2::Sha256>::new(Some(file_salt), master_key);
    let mut aead_key = Zeroizing::new(vec![0u8; 32]);
    hk.expand(b"secdrop-aead-v1", &mut *aead_key)
        .map_err(|e| SecDropError::Crypto(format!("hkdf: {}", e)))?;
    Ok(aead_key)
}

pub fn derive_key_keyfile(
    key_material: &[u8],
    file_salt: &[u8],
) -> Result<Zeroizing<Vec<u8>>, SecDropError> {
    if key_material.len() != 32 {
        return Err(SecDropError::KeyMismatch);
    }
    derive_aead_key(key_material, file_salt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derive_key_password_produces_32_bytes() {
        let (key, salt) = derive_key_password("test-pw", &[0u8; 32]).unwrap();
        assert_eq!(key.len(), 32);
        assert_ne!(salt, [0u8; 32]);
    }

    #[test]
    fn test_same_password_same_salt_produces_same_key() {
        let s = [0x42u8; 32];
        let (k1, _) = derive_key_password("hunter2", &s).unwrap();
        let (k2, _) = derive_key_password("hunter2", &s).unwrap();
        assert_eq!(&*k1, &*k2);
    }

    #[test]
    fn test_different_password_produces_different_key() {
        let s = [0x42u8; 32];
        let (k1, _) = derive_key_password("pw-a", &s).unwrap();
        let (k2, _) = derive_key_password("pw-b", &s).unwrap();
        assert_ne!(&*k1, &*k2);
    }

    #[test]
    fn test_hkdf_deterministic() {
        let mk = Zeroizing::new(vec![0xAAu8; 32]);
        let fs = [0xBBu8; 32];
        assert_eq!(
            &*derive_aead_key(&mk, &fs).unwrap(),
            &*derive_aead_key(&mk, &fs).unwrap()
        );
    }

    #[test]
    fn test_keyfile_requires_raw_32_bytes() {
        let fs = [0xBBu8; 32];

        assert!(derive_key_keyfile(&[0xAAu8; 31], &fs).is_err());
        assert!(derive_key_keyfile(&[0xAAu8; 33], &fs).is_err());
        assert_eq!(derive_key_keyfile(&[0xAAu8; 32], &fs).unwrap().len(), 32);
    }
}
