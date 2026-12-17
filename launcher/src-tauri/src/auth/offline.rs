//! Accounts without a Microsoft login.

use md5::{Digest, Md5};

use crate::error::AppError;

/// Minecraft's rule for player names: 3 to 16 letters, digits or underscores.
pub fn validate_name(name: &str) -> Result<(), AppError> {
    let allowed = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if (3..=16).contains(&name.len()) && allowed {
        return Ok(());
    }
    Err(AppError::Invalid(
        "A player name has 3 to 16 characters: letters, numbers or underscores.".into(),
    ))
}

/// Same result as Java's `UUID.nameUUIDFromBytes("OfflinePlayer:" + name)`, which servers use.
pub fn uuid(name: &str) -> String {
    let hash: [u8; 16] = Md5::digest(format!("OfflinePlayer:{name}")).into();
    uuid::Builder::from_md5_bytes(hash)
        .into_uuid()
        .hyphenated()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_matches_java() {
        assert_eq!(uuid("Notch"), "b50ad385-829d-3141-a216-7e7d7539ba7f");
        assert_eq!(uuid("Steve"), "5627dd98-e6be-3c21-b8a8-e92344183641");
    }

    #[test]
    fn names_are_checked() {
        assert!(validate_name("Good_Name1").is_ok());
        assert!(validate_name("ab").is_err());
        assert!(validate_name("has space").is_err());
        assert!(validate_name("seventeen_letters").is_err());
    }
}
