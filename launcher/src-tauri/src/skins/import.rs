//! Fetches a skin from a file, an https address or a player name, without saving it.

use std::fs;
use std::io::Read;
use std::path::Path;

use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{Client, StatusCode};
use serde::Serialize;
use serde_json::Value;

use super::{data_url, validate, Variant, MAX_SKIN_BYTES};
use crate::error::AppError;

const NAME_URL: &str = "https://api.mojang.com/users/profiles/minecraft/";
const SESSION_URL: &str = "https://sessionserver.mojang.com/session/minecraft/profile/";
const MAX_PLAYER_NAME: usize = 16;

/// A loaded skin the user has not saved yet.
#[derive(Debug, Serialize)]
pub struct Draft {
    pub name: String,
    /// `None` when the source does not say; the UI then guesses from the pixels.
    pub variant: Option<Variant>,
    pub image: String,
}

fn draft(name: &str, variant: Option<Variant>, png: &[u8]) -> Result<Draft, AppError> {
    validate(png)?;
    Ok(Draft {
        name: name.to_string(),
        variant,
        image: data_url(png),
    })
}

/// `input` is a full file path, an https address or a player name.
pub async fn load(http: &Client, input: &str) -> Result<Draft, AppError> {
    let input = input.trim();
    if input.starts_with("https://") {
        let png = download(http, input).await?;
        return draft(&url_name(input), None, &png);
    }
    if Path::new(input).is_absolute() {
        return from_file(Path::new(input));
    }
    if is_player_name(input) {
        return from_player(http, input).await;
    }
    Err(AppError::Invalid(
        "Enter a player name, an https:// address or choose a PNG file.".into(),
    ))
}

fn is_player_name(text: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '_';
    !text.is_empty() && text.len() <= MAX_PLAYER_NAME && text.chars().all(allowed)
}

fn url_name(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let last = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    last.trim_end_matches(".png").to_string()
}

fn from_file(path: &Path) -> Result<Draft, AppError> {
    let mut png = Vec::new();
    // One byte more than allowed, so `validate` can tell that the file is too large.
    let limit = MAX_SKIN_BYTES as u64 + 1;
    fs::File::open(path)?.take(limit).read_to_end(&mut png)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    draft(&name, None, &png)
}

/// Downloads an image over https and stops as soon as it is too large to be a skin.
pub async fn download(http: &Client, url: &str) -> Result<Vec<u8>, AppError> {
    let mut response = http.get(url).send().await?.error_for_status()?;
    if response.url().scheme() != "https" {
        return Err(AppError::Invalid(
            "That address leads to an unsafe (not https) page. Use another one.".into(),
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_SKIN_BYTES {
            return Err(AppError::Invalid(
                "That file is larger than 1 MB. Choose a Minecraft skin PNG.".into(),
            ));
        }
    }
    Ok(bytes)
}

async fn mojang_json(http: &Client, url: String, name: &str) -> Result<Value, AppError> {
    let response = http.get(url).send().await?;
    match response.status() {
        StatusCode::NOT_FOUND | StatusCode::NO_CONTENT => Err(AppError::Invalid(format!(
            "There is no player called {name}. Check the spelling."
        ))),
        StatusCode::TOO_MANY_REQUESTS => Err(AppError::Invalid(
            "Mojang gets too many requests. Wait a minute and try again.".into(),
        )),
        _ => Ok(response.error_for_status()?.json().await?),
    }
}

async fn from_player(http: &Client, name: &str) -> Result<Draft, AppError> {
    let found = mojang_json(http, format!("{NAME_URL}{name}"), name).await?;
    let unexpected = || AppError::Invalid("Mojang sent an unexpected answer. Try again.".into());
    let id = found["id"].as_str().ok_or_else(unexpected)?;
    let profile = mojang_json(http, format!("{SESSION_URL}{id}"), name).await?;
    let (url, variant) = skin_of(&profile).ok_or_else(|| {
        AppError::Invalid(format!(
            "{name} uses a default skin, there is nothing to copy."
        ))
    })?;
    let png = download(http, &url).await?;
    let real_name = profile["name"].as_str().unwrap_or(name);
    draft(real_name, Some(variant), &png)
}

/// Mojang sends texture addresses as `http://`.
pub fn force_https(url: &str) -> String {
    url.replacen("http://", "https://", 1)
}

/// Reads the skin address and arm width from a session server profile.
fn skin_of(profile: &Value) -> Option<(String, Variant)> {
    let properties = profile["properties"].as_array()?;
    let textures = properties.iter().find(|p| p["name"] == "textures")?;
    let decoded = STANDARD.decode(textures["value"].as_str()?).ok()?;
    let decoded: Value = serde_json::from_slice(&decoded).ok()?;
    let skin = &decoded["textures"]["SKIN"];
    let variant = match skin["metadata"]["model"].as_str() {
        Some("slim") => Variant::Slim,
        _ => Variant::Classic,
    };
    Some((force_https(skin["url"].as_str()?), variant))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn profile_textures_are_decoded() {
        let textures = json!({ "textures": { "SKIN": {
            "url": "http://textures.minecraft.net/texture/abc",
            "metadata": { "model": "slim" },
        }}});
        let value = STANDARD.encode(textures.to_string());
        let profile = json!({ "properties": [{ "name": "textures", "value": value }] });
        let (url, variant) = skin_of(&profile).unwrap();
        assert_eq!(url, "https://textures.minecraft.net/texture/abc");
        assert_eq!(variant, Variant::Slim);
        assert!(skin_of(&json!({ "properties": [] })).is_none());
    }

    #[test]
    fn inputs_are_told_apart() {
        assert!(is_player_name("Notch_1"));
        assert!(!is_player_name("not a name"));
        assert!(!is_player_name("http://example.com/a.png"));
        assert_eq!(url_name("https://a.b/skins/Cool.png?x=1"), "Cool");
    }
}
