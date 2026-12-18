//! The error type returned by every command.

use serde::ser::{Serialize, SerializeStruct, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("A file operation failed: {0}. Check that the data folder exists and is writable.")]
    Io(#[from] std::io::Error),
    #[error("A data file has an unexpected format: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Could not reach the server: {0}. Check your internet connection.")]
    Network(#[from] reqwest::Error),
    #[error("The system credential store failed: {0}")]
    Keyring(#[from] keyring::Error),
    #[error("A downloaded archive is damaged: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("Minecraft rejected the sign-in. Try again, or sign in again.")]
    Unauthorized,
    #[error("The server list changed in the meantime. Try again.")]
    Stale,
    #[error("{0}")]
    Invalid(String),
}

impl AppError {
    fn code(&self) -> &'static str {
        match self {
            AppError::Io(_) => "io",
            AppError::Json(_) => "json",
            AppError::Network(_) => "network",
            AppError::Keyring(_) => "keyring",
            AppError::Zip(_) => "zip",
            AppError::Unauthorized => "unauthorized",
            AppError::Stale => "stale",
            AppError::Invalid(_) => "invalid",
        }
    }
}

/// Serialized as `{ code, message }` for the UI.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}
