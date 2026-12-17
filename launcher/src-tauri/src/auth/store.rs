//! Keeps Microsoft refresh tokens in the operating system's credential store.

use keyring::Entry;

use crate::app::APP_NAME;
use crate::error::AppError;

fn entry(account_id: &str) -> Result<Entry, AppError> {
    Ok(Entry::new(APP_NAME, account_id)?)
}

/// Saved as raw bytes: Windows limits an entry to 2560 bytes, and text would use two per character.
pub fn save(account_id: &str, refresh_token: &str) -> Result<(), AppError> {
    Ok(entry(account_id)?.set_secret(refresh_token.as_bytes())?)
}

pub fn delete(account_id: &str) -> Result<(), AppError> {
    match entry(account_id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error.into()),
    }
}
