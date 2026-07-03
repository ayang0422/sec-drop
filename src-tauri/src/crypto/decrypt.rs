use crate::error::SecDropError;

pub struct DecryptStream;

impl DecryptStream {
    pub fn new() -> Self {
        Self
    }

    pub fn decrypt_chunk(
        &mut self,
        ciphertext: &[u8],
        nonce: &[u8],
        tag: &[u8],
        aad: &[u8],
    ) -> Result<Vec<u8>, SecDropError> {
        let _ = (ciphertext, nonce, tag, aad);
        todo!("decrypt_chunk not yet implemented")
    }

    pub fn finalize(&mut self) {}
}
