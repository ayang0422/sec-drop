use thiserror::Error;

#[derive(Error, Debug)]
pub enum SecDropError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Encryption error: {0}")]
    Crypto(String),

    #[error("Invalid format: {0}")]
    Format(String),

    #[error("Password error or file corrupted")]
    WrongPassword,

    #[error("Key file mismatch")]
    KeyMismatch,

    #[error("Missing split volumes: {0}")]
    MissingVolumes(String),

    #[error("Archive error: {0}")]
    Archive(String),

    #[error("Operation canceled")]
    Canceled,
}

impl serde::Serialize for SecDropError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
