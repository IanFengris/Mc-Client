//! Downloads Horizon's official GitHub releases and checks them before unpacking.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::AppError;
use crate::paths::{safe_join, write_json, Paths};

const RELEASES_URL: &str =
    "https://api.github.com/repos/horizon-rust/horizon/releases?per_page=100";
const GAME_RELEASE_URL: &str =
    "https://api.github.com/repos/horizon-rust/horizon/releases/tags/nightly";
const DOWNLOAD_URL: &str = "https://github.com/horizon-rust/horizon/releases/download";
const LAUNCHER_TAG: &str = "launcher@";
const CHECKSUMS: &str = "SHA256SUMS";
const INSTALLED_FILE: &str = "installed.json";
const LAUNCHER_ASSET: &str = if cfg!(windows) {
    "horizon-launcher-windows-x64.zip"
} else {
    "horizon-launcher-linux-x86_64.tar.gz"
};
const GAME_ASSET: &str = if cfg!(windows) {
    "horizon-windows-x64.zip"
} else {
    "horizon-linux-x86_64.tar.gz"
};
const MEGABYTE: u64 = 1024 * 1024;

/// Which of Horizon's two downloads is meant.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    /// Horizon's own launcher, for players who sign in there.
    Launcher,
    /// The game itself. Horizon publishes it only as Nightly builds.
    Game,
}

/// One downloaded and unpacked release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Build {
    /// Folder name below `DATA/horizon/`.
    folder: String,
    /// Shown to the player.
    pub version: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Installed {
    launcher: Option<Build>,
    game: Option<Build>,
}

impl Installed {
    fn slot(&mut self, channel: Channel) -> &mut Option<Build> {
        match channel {
            Channel::Launcher => &mut self.launcher,
            Channel::Game => &mut self.game,
        }
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    name: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

pub fn folder(paths: &Paths, build: &Build) -> Result<PathBuf, AppError> {
    safe_join(&paths.horizon_dir(), &build.folder)
}

fn read_installed(paths: &Paths) -> Result<Installed, AppError> {
    match fs::read(paths.horizon_dir().join(INSTALLED_FILE)) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Installed::default()),
        Err(error) => Err(error.into()),
    }
}

/// The downloaded build of this channel, if its folder is still there.
pub fn installed(paths: &Paths, channel: Channel) -> Result<Option<Build>, AppError> {
    let build = read_installed(paths)?.slot(channel).take();
    Ok(build.filter(|build| folder(paths, build).is_ok_and(|dir| dir.is_dir())))
}

async fn get(http: &reqwest::Client, url: &str) -> Result<reqwest::Response, AppError> {
    Ok(http.get(url).send().await?.error_for_status()?)
}

async fn latest(http: &reqwest::Client, channel: Channel) -> Result<Release, AppError> {
    if channel == Channel::Game {
        return Ok(get(http, GAME_RELEASE_URL).await?.json().await?);
    }
    let releases: Vec<Release> = get(http, RELEASES_URL).await?.json().await?;
    releases
        .into_iter()
        .find(|release| {
            !release.draft && !release.prerelease && release.tag_name.starts_with(LAUNCHER_TAG)
        })
        .ok_or_else(|| {
            AppError::Invalid("Horizon has no launcher release right now. Try again later.".into())
        })
}

/// The hash that `SHA256SUMS` lists for `asset`.
fn listed_hash<'a>(checksums: &'a str, asset: &str) -> Option<&'a str> {
    checksums.lines().find_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        let is_sha256 = hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit());
        (name.trim_start_matches([' ', '*']) == asset && is_sha256).then_some(hash)
    })
}

/// The newest release of one channel and where to get it.
struct Source {
    build: Build,
    asset: &'static str,
    url: String,
    sha256: String,
}

async fn find_latest(http: &reqwest::Client, channel: Channel) -> Result<Source, AppError> {
    let release = latest(http, channel).await?;
    let asset = match channel {
        Channel::Launcher => LAUNCHER_ASSET,
        Channel::Game => GAME_ASSET,
    };
    let base = format!("{DOWNLOAD_URL}/{}", release.tag_name);
    let checksums = get(http, &format!("{base}/{CHECKSUMS}")).await?;
    let checksums = checksums.text().await?;
    let sha256 = listed_hash(&checksums, asset).ok_or_else(|| {
        AppError::Invalid(format!(
            "Horizon's checksum list has no entry for {asset}. Try again later."
        ))
    })?;
    // The game's tag never changes, so its content names the folder.
    let build = match channel {
        Channel::Launcher => Build {
            folder: release.tag_name.clone(),
            version: release.tag_name.clone(),
        },
        Channel::Game => Build {
            folder: format!("nightly-{}", &sha256[..12]),
            version: release.name.unwrap_or_else(|| release.tag_name.clone()),
        },
    };
    Ok(Source {
        build,
        asset,
        url: format!("{base}/{asset}"),
        sha256: sha256.to_string(),
    })
}

async fn download(
    http: &reqwest::Client,
    url: &str,
    progress: &(dyn Fn(&str, usize, usize) + Send + Sync),
) -> Result<Vec<u8>, AppError> {
    let mut response = get(http, url).await?;
    let total = response.content_length().unwrap_or_default() / MEGABYTE;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        bytes.extend_from_slice(&chunk);
        let done = bytes.len() as u64 / MEGABYTE;
        progress("horizon-download", done as usize, total as usize);
    }
    Ok(bytes)
}

/// Hashing and unpacking take a while, so call this on a blocking thread.
fn verify_and_unpack(bytes: &[u8], source: &Source, target: &Path) -> Result<(), AppError> {
    // A cancelled start leaves its thread running; the next one must wait for it.
    static UNPACKING: Mutex<()> = Mutex::new(());
    let _unpacking = UNPACKING.lock().unwrap_or_else(PoisonError::into_inner);
    if target.is_dir() {
        return Ok(());
    }
    if !hex::encode(Sha256::digest(bytes)).eq_ignore_ascii_case(&source.sha256) {
        return Err(AppError::Invalid(format!(
            "The download of {} does not match Horizon's checksum. Try again.",
            source.asset
        )));
    }
    unpack_into(bytes, target)
}

/// Downloads the newest release of `channel`, verifies and unpacks it, and removes older ones.
///
/// shortcut: checks SHA256SUMS over HTTPS but not its Ed25519 signature; verify that too if
/// Horizon ever serves downloads from somewhere other than its GitHub releases.
pub async fn install_latest(
    paths: &Paths,
    channel: Channel,
    progress: &(dyn Fn(&str, usize, usize) + Send + Sync),
) -> Result<Build, AppError> {
    let http = crate::http::https_only_client()?;
    progress("horizon-download", 0, 0);
    let source = find_latest(&http, channel).await?;
    let build = source.build.clone();
    let target = folder(paths, &build)?;
    if !target.is_dir() {
        let bytes = download(&http, &source.url, progress).await?;
        progress("horizon-unpack", 0, 0);
        tauri::async_runtime::spawn_blocking(move || verify_and_unpack(&bytes, &source, &target))
            .await
            .map_err(|error| {
                AppError::Invalid(format!("Unpacking Horizon failed: {error}. Try again."))
            })??;
    }
    remember(paths, channel, &build)?;
    Ok(build)
}

/// `name` plus a suffix. `with_extension` would cut `launcher@0.2.110` at its last dot.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Unpacks into a temporary folder first, so a half-unpacked build is never used.
fn unpack_into(archive: &[u8], target: &Path) -> Result<(), AppError> {
    let temporary = sibling(target, ".part");
    if temporary.exists() {
        fs::remove_dir_all(&temporary)?;
    }
    fs::create_dir_all(&temporary)?;
    unpack(archive, &temporary)?;
    fs::rename(&temporary, target)?;
    Ok(())
}

/// Refuses the whole archive if one entry would leave `target`.
#[cfg(windows)]
fn unpack(archive: &[u8], target: &Path) -> Result<(), AppError> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive))?;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let path = safe_join(target, entry.name())?;
        if entry.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        std::io::copy(&mut entry, &mut fs::File::create(path)?)?;
    }
    Ok(())
}

/// The system's `tar` keeps the executable bits and refuses paths that leave `target`.
#[cfg(not(windows))]
fn unpack(archive: &[u8], target: &Path) -> Result<(), AppError> {
    use std::io::Write;

    let mut tar = std::process::Command::new("tar")
        .arg("-xzf")
        .arg("-")
        .arg("-C")
        .arg(target)
        .stdin(std::process::Stdio::piped())
        .spawn()?;
    if let Some(mut input) = tar.stdin.take() {
        std::io::copy(&mut Cursor::new(archive), &mut input)?;
        input.flush()?;
    }
    if !tar.wait()?.success() {
        return Err(AppError::Invalid(
            "Could not unpack Horizon. Check that `tar` is installed.".into(),
        ));
    }
    Ok(())
}

/// Saves the build as the one in use. Older folders go once no file in them is needed.
fn remember(paths: &Paths, channel: Channel, build: &Build) -> Result<(), AppError> {
    let mut installed = read_installed(paths)?;
    let old = installed.slot(channel).replace(build.clone());
    write_json(&paths.horizon_dir().join(INSTALLED_FILE), &installed)?;
    if let Some(old) = old.filter(|old| old.folder != build.folder) {
        remove_unused(&folder(paths, &old)?);
    }
    Ok(())
}

/// Renaming fails while a program in the folder runs (Windows), so nothing is half deleted.
/// Only disk space is lost then.
fn remove_unused(old: &Path) {
    let doomed = sibling(old, ".old");
    if fs::rename(old, &doomed).is_ok() {
        let _ = fs::remove_dir_all(doomed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checksum_of_the_exact_asset_is_used() {
        let hash = "a".repeat(64);
        let list = format!("{}  a.zip.old\n{hash} *a.zip\n", "b".repeat(64));
        assert_eq!(listed_hash(&list, "a.zip"), Some(hash.as_str()));
        assert_eq!(listed_hash(&list, "b.zip"), None);
        assert_eq!(
            listed_hash(&format!("{} *a.zip", "x".repeat(64)), "a.zip"),
            None
        );
        let part = sibling(Path::new("launcher@0.2.110"), ".part");
        assert_eq!(part, Path::new("launcher@0.2.110.part"));
    }

    #[cfg(windows)]
    #[test]
    fn a_zip_entry_outside_the_folder_is_refused() {
        use std::io::Write;

        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("../evil.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"x").unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let root = std::env::temp_dir().join(format!("mcclient-zipslip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        assert!(unpack_into(&bytes, &root.join("build")).is_err());
        assert!(!root.join("evil.txt").exists());
        assert!(!root.join("build").exists());
    }
}
