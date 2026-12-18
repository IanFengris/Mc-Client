//! The one HTTP client every feature shares.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures::{FutureExt, StreamExt};
use sha1::{Digest, Sha1};

use crate::app::APP_NAME;
use crate::error::AppError;

const TIMEOUT: Duration = Duration::from_secs(30);
const CACHE_TTL: Duration = Duration::from_secs(60 * 60);
const PARALLEL_DOWNLOADS: usize = 16;
const ATTEMPTS: u32 = 3;

pub fn client() -> Result<reqwest::Client, AppError> {
    Ok(builder().build()?)
}

/// For addresses the user or a server chose: refuses plain `http`, also after redirects.
pub fn https_only_client() -> Result<reqwest::Client, AppError> {
    Ok(builder().https_only(true).build()?)
}

/// The shared settings, for features that need their own redirect rule.
pub fn builder() -> reqwest::ClientBuilder {
    let user_agent = format!("{APP_NAME}/{}", env!("CARGO_PKG_VERSION"));
    reqwest::Client::builder()
        .user_agent(user_agent)
        // No total timeout: large files on slow connections must be able to finish.
        .connect_timeout(TIMEOUT)
        .read_timeout(TIMEOUT)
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

/// One file to fetch.
#[derive(Debug, Clone)]
pub struct Download {
    pub url: String,
    pub path: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

impl Download {
    /// Finished downloads are renamed into place, so an existing file of the right size is complete.
    fn is_present(&self) -> bool {
        fs::metadata(&self.path).is_ok_and(|meta| self.size.is_none_or(|size| size == meta.len()))
    }
}

/// Fetches every missing file, several at a time. `progress` receives (done, total).
pub async fn download_all(
    client: &reqwest::Client,
    mut items: Vec<Download>,
    progress: impl Fn(usize, usize),
) -> Result<(), AppError> {
    items.sort_by(|a, b| a.path.cmp(&b.path));
    items.dedup_by(|a, b| a.path == b.path);
    items.retain(|item| !item.is_present());

    let total = items.len();
    // Each download owns its data, so the future can move between threads.
    let jobs: Vec<_> = items
        .into_iter()
        .map(|item| {
            let client = client.clone();
            async move { download(&client, &item).await }.boxed()
        })
        .collect();
    let mut downloads = futures::stream::iter(jobs).buffer_unordered(PARALLEL_DOWNLOADS);
    let mut done = 0;
    while let Some(result) = downloads.next().await {
        result?;
        done += 1;
        progress(done, total);
    }
    Ok(())
}

/// Downloads one file with retries and checks its hash before it gets its final name.
async fn download(client: &reqwest::Client, item: &Download) -> Result<(), AppError> {
    let mut delay = Duration::from_secs(1);
    let mut attempt = 1;
    loop {
        match try_download(client, item).await {
            Err(_) if attempt < ATTEMPTS => {
                tokio::time::sleep(delay).await;
                delay *= 2;
                attempt += 1;
            }
            result => return result,
        }
    }
}

async fn try_download(client: &reqwest::Client, item: &Download) -> Result<(), AppError> {
    let response = client.get(&item.url).send().await?.error_for_status()?;
    let bytes = response.bytes().await?;
    if let Some(expected) = &item.sha1 {
        let actual = hex::encode(Sha1::digest(&bytes));
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(AppError::Invalid(format!(
                "A download was damaged: {}. Try again.",
                item.url
            )));
        }
    }
    if let Some(parent) = item.path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = item.path.with_extension("part");
    fs::write(&temporary, &bytes)?;
    fs::rename(&temporary, &item.path)?;
    Ok(())
}
