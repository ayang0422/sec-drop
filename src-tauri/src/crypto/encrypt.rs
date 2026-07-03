use crate::error::SecDropError;

pub struct EncryptStream;

impl EncryptStream {
    pub fn new() -> Self {
        Self
    }

    pub fn encrypt_chunk(
        &mut self,
        plaintext: &[u8],
        aad: &[u8],
    ) -> Result<(Vec<u8>, Vec<u8>, Vec<u8>), SecDropError> {
        let _ = (plaintext, aad);
        todo!("encrypt_chunk not yet implemented")
    }

    pub fn finalize(&mut self) {}
}

impl Drop for EncryptStream {
    fn drop(&mut self) {}
}
