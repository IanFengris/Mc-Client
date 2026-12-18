//! What the game needs to know about the player.

use tokio::sync::{Mutex, MutexGuard};

use super::{microsoft, store, Account, AccountKind, AccountList};
use crate::error::AppError;

/// Refresh tokens rotate, so only one caller may read, use and replace one at a time.
static TOKENS: Mutex<()> = Mutex::const_new(());

/// Hold this while changing stored logins, so a running refresh cannot overwrite the change.
pub async fn lock_tokens() -> MutexGuard<'static, ()> {
    TOKENS.lock().await
}

pub struct Session {
    pub name: String,
    pub uuid: String,
    pub access_token: String,
    pub user_type: &'static str,
}

/// Offline accounts are for development. Release builds also need an account that owns the game.
fn offline_allowed(list: &AccountList) -> bool {
    cfg!(debug_assertions)
        || list
            .accounts
            .iter()
            .any(|account| account.kind == AccountKind::Microsoft)
}

pub async fn create(
    http: &reqwest::Client,
    list: &AccountList,
    account: &Account,
) -> Result<Session, AppError> {
    let name = account.name.clone();
    let uuid = account.id.clone();
    match account.kind {
        AccountKind::Offline if !offline_allowed(list) => Err(AppError::Invalid(
            "Add a Microsoft account that owns Minecraft before playing offline.".into(),
        )),
        AccountKind::Offline => Ok(Session {
            name,
            uuid,
            access_token: "0".into(),
            user_type: "legacy",
        }),
        AccountKind::Microsoft => Ok(Session {
            name,
            uuid,
            access_token: access_token(http, account).await?,
            user_type: "msa",
        }),
    }
}

/// A fresh Minecraft token for a Microsoft account. Never send it to the UI or log it.
pub async fn access_token(http: &reqwest::Client, account: &Account) -> Result<String, AppError> {
    if account.kind != AccountKind::Microsoft {
        return Err(AppError::Invalid(
            "Skins need a Microsoft account. Sign in with one in the account switcher.".into(),
        ));
    }
    let _tokens = lock_tokens().await;
    let refresh_token = store::load(&account.id)?;
    let (access_token, new_refresh) = microsoft::refresh(http, &refresh_token).await?;
    store::save(&account.id, &new_refresh)?;
    Ok(access_token)
}
