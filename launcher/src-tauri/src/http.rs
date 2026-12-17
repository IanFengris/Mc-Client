//! The one HTTP client every feature shares.

use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::app::APP_NAME;
use crate::error::AppError;

const TIMEOUT: Duration = Duration::from_secs(30);
const CACHE_TTL: Duration = Duration::from_secs(60 * 60);

pub fn client() -> Result<reqwest::Client, AppError> {
    let user_agent = format!("{APP_NAME}/{}", env!("CARGO_PKG_VERSION"));
    Ok(reqwest::Client::builder()
        .user_agent(user_agent)
        .timeout(TIMEOUT)
        .build()?)
}

/// Downloads text and keeps it in `cache_dir` for an hour. Offline, the old copy is used.
pub async fn get_cached(
    client: &reqwest::Client,
    cache_dir: &Path,
    url: &str,
) -> Result<String, AppError> {
    let name = url.replace(|c: char| !c.is_ascii_alphanumeric(), "_");
    let file = cache_dir.join(name);
    let age = fs::metadata(&file)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok());
    if age.is_some_and(|age| age < CACHE_TTL) {
        return Ok(fs::read_to_string(&file)?);
    }
    match download_text(client, url).await {
        Ok(text) => {
            fs::create_dir_all(cache_dir)?;
            fs::write(&file, &text)?;
            Ok(text)
        }
        Err(error) => fs::read_to_string(&file).map_err(|_| error),
    }
}

async fn download_text(client: &reqwest::Client, url: &str) -> Result<String, AppError> {
    let response = client.get(url).send().await?.error_for_status()?;
    Ok(response.text().await?)
}
