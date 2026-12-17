//! Mojang's list of all Minecraft versions.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::http;

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Serialize, Deserialize)]
pub struct GameVersion {
    pub id: String,
    /// `release`, `snapshot`, `old_beta` or `old_alpha`.
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    pub sha1: String,
}

#[derive(Deserialize)]
struct Manifest {
    versions: Vec<GameVersion>,
}

/// All versions, newest first.
pub async fn versions(
    client: &reqwest::Client,
    cache_dir: &Path,
) -> Result<Vec<GameVersion>, AppError> {
    let text = http::get_cached(client, cache_dir, MANIFEST_URL).await?;
    Ok(serde_json::from_str::<Manifest>(&text)?.versions)
}
