//! Fetches the files a pack lists. The addresses come from a stranger, so only https is used,
//! sizes are capped and hashes checked.

use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use futures::{FutureExt, StreamExt};
use sha1::{Digest, Sha1};

use super::mrpack;
use crate::error::AppError;
use crate::http;

pub const MAX_FILE_BYTES: u64 = 1024 * 1024 * 1024;
const PARALLEL: usize = 8;
const ATTEMPTS: u32 = 3;
const MAX_REDIRECTS: usize = 10;

pub struct PackFile {
    pub url: String,
    pub path: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

async fn fetch(client: &reqwest::Client, file: &PackFile) -> Result<(), AppError> {
    let limit = file.size.unwrap_or(MAX_FILE_BYTES).min(MAX_FILE_BYTES);
    let damaged = || {
        AppError::Invalid(format!(
            "A download did not match the pack: {}. Try again.",
            file.url
        ))
    };
    if let Some(parent) = file.path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut response = client.get(&file.url).send().await?.error_for_status()?;
    let mut output = File::create(&file.path)?;
    let mut hash = Sha1::new();
    let mut received: u64 = 0;
    while let Some(chunk) = response.chunk().await? {
        received += chunk.len() as u64;
        if received > limit {
            return Err(damaged());
        }
        hash.update(&chunk);
        output.write_all(&chunk)?;
    }
    let actual = hex::encode(hash.finalize());
    let wrong_hash = file
        .sha1
        .as_ref()
        .is_some_and(|sha1| !actual.eq_ignore_ascii_case(sha1));
    if wrong_hash || file.size.is_some_and(|size| size != received) {
        return Err(damaged());
    }
    Ok(())
}

async fn fetch_with_retries(client: &reqwest::Client, file: &PackFile) -> Result<(), AppError> {
    let mut attempt = 1;
    loop {
        match fetch(client, file).await {
            Err(_) if attempt < ATTEMPTS => {
                tokio::time::sleep(Duration::from_secs(1 << (attempt - 1))).await;
                attempt += 1;
            }
            result => return result,
        }
    }
}

fn client(restrict_hosts: bool) -> Result<reqwest::Client, AppError> {
    if !restrict_hosts {
        return http::https_only_client();
    }
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() < MAX_REDIRECTS && mrpack::redirect_allowed(attempt.url()) {
            attempt.follow()
        } else {
            attempt.error("redirected to a site that modpacks may not use")
        }
    });
    Ok(http::builder().https_only(true).redirect(policy).build()?)
}

/// Downloads all files, several at a time. `progress` receives (done, total).
pub async fn all(
    files: Vec<PackFile>,
    restrict_hosts: bool,
    progress: impl Fn(usize, usize),
) -> Result<(), AppError> {
    let client = client(restrict_hosts)?;
    let total = files.len();
    let jobs: Vec<_> = files
        .into_iter()
        .map(|file| {
            let client = client.clone();
            async move { fetch_with_retries(&client, &file).await }.boxed()
        })
        .collect();
    let mut downloads = futures::stream::iter(jobs).buffer_unordered(PARALLEL);
    let mut done = 0;
    while let Some(result) = downloads.next().await {
        result?;
        done += 1;
        progress(done, total);
    }
    Ok(())
}
