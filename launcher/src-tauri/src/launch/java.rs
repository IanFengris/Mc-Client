//! Mojang's Java runtimes, the same ones the official launcher uses.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::AppError;
use crate::http::{self, Download};
use crate::paths::safe_join;

const RUNTIMES_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
const PLATFORM: &str = if cfg!(windows) {
    "windows-x64"
} else {
    "linux"
};
const EXECUTABLE: &str = if cfg!(windows) {
    "bin/javaw.exe"
} else {
    "bin/java"
};

#[derive(Deserialize)]
struct Runtime {
    manifest: Remote,
}

#[derive(Deserialize)]
struct Remote {
    url: String,
    #[serde(default)]
    sha1: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize)]
struct Manifest {
    files: HashMap<String, Entry>,
}

#[derive(Deserialize)]
// `executable` and `target` are only read on Linux.
#[cfg_attr(not(unix), allow(dead_code))]
struct Entry {
    #[serde(rename = "type")]
    kind: String,
    downloads: Option<EntryDownloads>,
    #[serde(default)]
    executable: bool,
    target: Option<String>,
}

#[derive(Deserialize)]
struct EntryDownloads {
    raw: Remote,
}

/// Downloads the runtime `component` if needed and returns its `java` executable.
pub async fn install(
    client: &reqwest::Client,
    cache_dir: &Path,
    java_dir: &Path,
    component: &str,
    progress: impl Fn(usize, usize),
) -> Result<PathBuf, AppError> {
    let text = http::get_cached(client, cache_dir, RUNTIMES_URL).await?;
    let mut all: HashMap<String, HashMap<String, Vec<Runtime>>> = serde_json::from_str(&text)?;
    let runtime = all
        .remove(PLATFORM)
        .and_then(|mut components| components.remove(component))
        .and_then(|runtimes| runtimes.into_iter().next())
        .ok_or_else(|| {
            AppError::Invalid(format!(
                "Mojang has no Java runtime \"{component}\" for this system. \
                 Set a Java path in the instance settings."
            ))
        })?;

    let manifest_url = runtime.manifest.url;
    let text = http::get_cached(client, cache_dir, &manifest_url).await?;
    let manifest: Manifest = serde_json::from_str(&text)?;

    let root = safe_join(java_dir, component)?;
    let mut downloads = Vec::new();
    for (name, entry) in &manifest.files {
        let path = safe_join(&root, name)?;
        match (entry.kind.as_str(), &entry.downloads) {
            ("directory", _) => fs::create_dir_all(&path)?,
            ("file", Some(files)) => downloads.push(Download {
                url: files.raw.url.clone(),
                path,
                sha1: Some(files.raw.sha1.clone()),
                size: Some(files.raw.size),
            }),
            _ => {}
        }
    }
    http::download_all(client, downloads, progress).await?;
    set_permissions_and_links(&root, &manifest)?;
    Ok(root.join(EXECUTABLE))
}

#[cfg(unix)]
fn set_permissions_and_links(root: &Path, manifest: &Manifest) -> Result<(), AppError> {
    use std::os::unix::fs::{symlink, PermissionsExt};

    for (name, entry) in &manifest.files {
        let path = safe_join(root, name)?;
        if entry.executable {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
        }
        if let (true, Some(target)) = (entry.kind == "link", &entry.target) {
            if path.symlink_metadata().is_err() {
                symlink(target, &path)?;
            }
        }
    }
    Ok(())
}

/// Windows needs neither executable bits nor links.
#[cfg(not(unix))]
fn set_permissions_and_links(_root: &Path, _manifest: &Manifest) -> Result<(), AppError> {
    Ok(())
}
