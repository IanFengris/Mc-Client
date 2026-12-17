//! The list of accounts. Tokens are not in here, see `store.rs`.

pub mod microsoft;
pub mod offline;
pub mod session;
pub mod store;

use std::fs;

pub use session::Session;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::paths::{write_json, Paths};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    Microsoft,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Account {
    /// Minecraft profile UUID with dashes.
    pub id: String,
    pub kind: AccountKind,
    pub name: String,
    pub added_at: String,
}

impl Account {
    pub fn new(id: String, kind: AccountKind, name: String) -> Self {
        let added_at = chrono::Utc::now().to_rfc3339();
        Self {
            id,
            kind,
            name,
            added_at,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountList {
    pub accounts: Vec<Account>,
    pub selected: Option<String>,
}

/// A damaged file is an error on purpose, so it is never overwritten with an empty list.
pub fn load(paths: &Paths) -> Result<AccountList, AppError> {
    match fs::read(paths.accounts_file()) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(AccountList::default()),
        Err(error) => Err(error.into()),
    }
}

/// Adds or replaces an account and selects it.
pub fn add(paths: &Paths, account: Account) -> Result<AccountList, AppError> {
    let mut list = load(paths)?;
    list.accounts.retain(|existing| existing.id != account.id);
    list.selected = Some(account.id.clone());
    list.accounts.push(account);
    write_json(&paths.accounts_file(), &list)?;
    Ok(list)
}

pub fn select(paths: &Paths, id: &str) -> Result<AccountList, AppError> {
    let mut list = load(paths)?;
    if !list.accounts.iter().any(|account| account.id == id) {
        return Err(AppError::Invalid("That account no longer exists.".into()));
    }
    list.selected = Some(id.to_string());
    write_json(&paths.accounts_file(), &list)?;
    Ok(list)
}

/// Removes the account and its stored login.
pub fn remove(paths: &Paths, id: &str) -> Result<AccountList, AppError> {
    let mut list = load(paths)?;
    let is_microsoft = list
        .accounts
        .iter()
        .any(|account| account.id == id && account.kind == AccountKind::Microsoft);
    if is_microsoft {
        // Delete the token first: if this fails, the account stays visible and can be retried.
        store::delete(id)?;
    }
    list.accounts.retain(|account| account.id != id);
    if list.selected.as_deref() == Some(id) {
        list.selected = list.accounts.first().map(|account| account.id.clone());
    }
    write_json(&paths.accounts_file(), &list)?;
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offline(name: &str) -> Account {
        Account::new(offline::uuid(name), AccountKind::Offline, name.into())
    }

    #[test]
    fn accounts_can_be_added_switched_and_removed() {
        let dir = std::env::temp_dir().join(format!("mcclient-accounts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let paths = Paths::load(dir).unwrap();

        add(&paths, offline("Alex")).unwrap();
        add(&paths, offline("Steve")).unwrap();
        let list = add(&paths, offline("Steve")).unwrap();
        assert_eq!(list.accounts.len(), 2);
        assert_eq!(list.selected, Some(offline::uuid("Steve")));

        let list = select(&paths, &offline::uuid("Alex")).unwrap();
        assert_eq!(list.selected, Some(offline::uuid("Alex")));
        assert!(select(&paths, "nobody").is_err());

        let list = remove(&paths, &offline::uuid("Alex")).unwrap();
        assert_eq!(list.selected, Some(offline::uuid("Steve")));
        assert_eq!(load(&paths).unwrap().accounts.len(), 1);
    }
}
