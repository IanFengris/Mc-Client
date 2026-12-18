//! Commands for the skins page.

use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::State;
use tokio::sync::Mutex;

use crate::auth::{self, session};
use crate::error::AppError;
use crate::skins::import::{self, Draft};
use crate::skins::mojang::{self, Profile};
use crate::skins::{self, Skin, Variant};
use crate::state::AppState;

/// Getting a token takes several calls to Microsoft, so it is reused for a while.
const TOKEN_LIFETIME: Duration = Duration::from_secs(60 * 60);

/// Account ID, token and when it was fetched. Also keeps two refreshes from running at once.
static TOKEN: Mutex<Option<(String, String, Instant)>> = Mutex::const_new(None);

/// What the account wears.
#[derive(Serialize)]
pub struct CurrentSkin {
    image: String,
    variant: Variant,
    /// The same skin in the library, if it is there.
    skin_id: Option<String>,
}

#[derive(Serialize)]
pub struct Cape {
    id: String,
    name: String,
    image: String,
    active: bool,
}

async fn token(state: &AppState, account_id: &str) -> Result<String, AppError> {
    let list = auth::load(&state.paths())?;
    let account = list
        .accounts
        .iter()
        .find(|account| account.id == account_id)
        .ok_or_else(|| AppError::Invalid("That account no longer exists.".into()))?;
    let mut cached = TOKEN.lock().await;
    if let Some((id, token, since)) = cached.as_ref() {
        if id == account_id && since.elapsed() < TOKEN_LIFETIME {
            return Ok(token.clone());
        }
    }
    let token = session::access_token(&state.http, account).await?;
    *cached = Some((account_id.to_string(), token.clone(), Instant::now()));
    Ok(token)
}

/// Drops the cached token, after account changes or when Mojang no longer accepts it.
pub async fn forget_token() {
    *TOKEN.lock().await = None;
}

async fn checked<T>(result: Result<T, AppError>) -> Result<T, AppError> {
    if matches!(result, Err(AppError::Unauthorized)) {
        forget_token().await;
    }
    result
}

async fn profile(state: &AppState, account_id: &str) -> Result<Profile, AppError> {
    let token = token(state, account_id).await?;
    checked(mojang::profile(&state.http, &token).await).await
}

#[tauri::command]
pub fn skins_list(state: State<'_, AppState>) -> Result<Vec<Skin>, AppError> {
    skins::list(&state.paths())
}

/// Fetches a skin from a file path, https address or player name for the preview.
#[tauri::command]
pub async fn skin_load(state: State<'_, AppState>, input: String) -> Result<Draft, AppError> {
    import::load(&state.http, &input).await
}

/// Saves a previewed skin in the library.
#[tauri::command]
pub fn skin_add(
    state: State<'_, AppState>,
    name: String,
    variant: Variant,
    image: String,
) -> Result<Skin, AppError> {
    skins::add(
        &state.paths(),
        &name,
        variant,
        &skins::from_data_url(&image)?,
    )
}

#[tauri::command]
pub fn skin_update(
    state: State<'_, AppState>,
    id: String,
    name: String,
    variant: Variant,
) -> Result<(), AppError> {
    skins::update(&state.paths(), &id, &name, variant)
}

#[tauri::command]
pub fn skin_delete(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    skins::delete(&state.paths(), &id)
}

#[tauri::command]
pub async fn skin_current(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<Option<CurrentSkin>, AppError> {
    let profile = profile(&state, &account_id).await?;
    let Some(skin) = profile.active_skin() else {
        return Ok(None);
    };
    let url = import::force_https(&skin.url);
    let png = import::download(&url).await?;
    let skin_id = skins::find_worn(&state.paths(), &url, &png)?;
    Ok(Some(CurrentSkin {
        image: skins::data_url(&png),
        variant: skin.arm_variant(),
        skin_id,
    }))
}

/// Uploads a library skin to the account.
#[tauri::command]
pub async fn skin_apply(
    state: State<'_, AppState>,
    account_id: String,
    skin_id: String,
) -> Result<(), AppError> {
    let (entry, png) = {
        let paths = state.paths();
        let entry = skins::get(&paths, &skin_id)?;
        (entry, skins::read_image(&paths, &skin_id)?)
    };
    let token = token(&state, &account_id).await?;
    let upload = mojang::upload(&state.http, &token, entry.variant, png).await;
    let profile = checked(upload).await?;
    if let Some(skin) = profile.active_skin() {
        let url = import::force_https(&skin.url);
        skins::set_texture_url(&state.paths(), &skin_id, url)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn skin_reset(state: State<'_, AppState>, account_id: String) -> Result<(), AppError> {
    let token = token(&state, &account_id).await?;
    checked(mojang::reset(&state.http, &token).await).await
}

#[tauri::command]
pub async fn capes_list(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<Vec<Cape>, AppError> {
    let mut capes = Vec::new();
    for cape in profile(&state, &account_id).await?.capes {
        let url = import::force_https(&cape.url);
        let png = import::download(&url).await?;
        capes.push(Cape {
            active: cape.is_active(),
            image: skins::data_url(&png),
            name: cape.alias,
            id: cape.id,
        });
    }
    Ok(capes)
}

#[tauri::command]
pub async fn cape_select(
    state: State<'_, AppState>,
    account_id: String,
    cape_id: Option<String>,
) -> Result<(), AppError> {
    let token = token(&state, &account_id).await?;
    checked(mojang::select_cape(&state.http, &token, cape_id.as_deref()).await).await
}
