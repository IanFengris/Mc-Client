//! Creates a new instance from an archive.

mod archive;
mod curseforge;
mod download;
pub mod mrpack;
mod prism;

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub use self::archive::{target, Archive};
use self::download::PackFile;
use super::options::Options;
use super::{Instance, Kind, Loader, LoaderKind, Setup, MAX_NAME_LENGTH};
use crate::error::AppError;
use crate::meta::loaders;
use crate::paths::Paths;

const OWN_MANIFEST: &str = "instance.json";
const FALLBACK_NAME: &str = "Imported instance";
/// All downloads of one pack together.
const MAX_PACK_BYTES: u64 = 8 * download::MAX_FILE_BYTES;

/// A file the pack wants downloaded. `path` is relative to the game folder.
pub struct Remote {
    pub path: String,
    pub url: String,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

/// A file the user has to fetch by hand.
#[derive(Debug, Serialize)]
pub struct ManualFile {
    /// Where to put it, relative to the game folder.
    pub path: String,
    pub url: Option<String>,
}

/// What an archive asks for, whatever its format.
#[derive(Default)]
pub struct Plan {
    pub name: String,
    /// Only our own format names a kind; its loader version is already a full ID.
    pub kind: Option<Kind>,
    pub mc_version: String,
    pub loader: Option<(LoaderKind, String)>,
    pub options: Options,
    pub downloads: Vec<Remote>,
    /// Modpack rule: redirects must stay on the allowed hosts too.
    pub restrict_hosts: bool,
    /// CurseForge file IDs still to be looked up.
    pub curseforge: Vec<u64>,
    pub manual: Vec<ManualFile>,
    /// Folders inside the archive whose content goes into the game folder, later ones win.
    pub folders: Vec<String>,
}

#[derive(Serialize)]
pub struct Imported {
    pub instance: Instance,
    pub manual: Vec<ManualFile>,
}

fn unsupported() -> AppError {
    AppError::Invalid("Unsupported mod loader".into())
}

/// At most one loader, and only the ones this launcher knows.
fn loader_from(
    found: impl IntoIterator<Item = (String, String)>,
) -> Result<Option<(LoaderKind, String)>, AppError> {
    let mut found = found.into_iter();
    let Some((name, version)) = found.next() else {
        return Ok(None);
    };
    if found.next().is_some() {
        return Err(unsupported());
    }
    let kind = match name.as_str() {
        "vanilla" => return Ok(None),
        "fabric" => LoaderKind::Fabric,
        "quilt" => LoaderKind::Quilt,
        "forge" => LoaderKind::Forge,
        _ => return Err(unsupported()),
    };
    Ok(Some((kind, version)))
}

/// Drops everything that would let an archive run programs or change how Java starts.
pub fn safe_options(options: Options) -> Options {
    Options {
        min_mem_mb: options.min_mem_mb,
        max_mem_mb: options.max_mem_mb,
        width: options.width,
        height: options.height,
        fullscreen: options.fullscreen,
        client_mod: options.client_mod,
        ..Options::default()
    }
}

fn own_plan(archive: &mut Archive) -> Result<Plan, AppError> {
    #[derive(Deserialize)]
    struct Manifest {
        name: String,
        kind: Kind,
        mc_version: String,
        loader: ManifestLoader,
        #[serde(default)]
        options: Options,
    }
    /// The type stays text, so an unknown loader gets our message instead of a parse error.
    #[derive(Deserialize)]
    struct ManifestLoader {
        #[serde(rename = "type")]
        kind: String,
        version: Option<String>,
    }
    let found: Manifest = serde_json::from_str(&archive.read_text(OWN_MANIFEST)?)?;
    let version = found.loader.version.unwrap_or_default();
    Ok(Plan {
        name: found.name,
        kind: Some(found.kind),
        mc_version: found.mc_version,
        loader: loader_from([(found.loader.kind, version)])?,
        options: safe_options(found.options),
        folders: vec!["minecraft/".into()],
        ..Plan::default()
    })
}

/// Looks at the content to find the format.
fn read_plan(archive: &mut Archive) -> Result<Plan, AppError> {
    let has = |name: &str| archive.files.iter().any(|file| file == name);
    if has(OWN_MANIFEST) {
        return own_plan(archive);
    }
    if has(mrpack::INDEX) {
        return mrpack::plan(archive);
    }
    if has(curseforge::MANIFEST) {
        return curseforge::plan(archive);
    }
    // Some Prism exports wrap everything in one folder.
    let root = archive.files.iter().find_map(|file| {
        let root = file.strip_suffix(prism::PACK)?;
        (root.is_empty() || (root.ends_with('/') && root.matches('/').count() == 1))
            .then(|| root.to_string())
    });
    match root {
        Some(root) => prism::plan(archive, &root),
        None => Err(AppError::Invalid(
            "This file is not a modpack or instance export that can be imported.".into(),
        )),
    }
}

/// Versions end up in file paths and web addresses.
fn check_version(version: &str) -> Result<(), AppError> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "._-+ ".contains(c);
    if version.is_empty() || !version.chars().all(plain) || version.contains("..") {
        return Err(AppError::Invalid(format!(
            "The pack asks for an invalid version: \"{version}\"."
        )));
    }
    Ok(())
}

/// Our version list knows Forge builds by their full Maven version.
async fn forge_id(
    http: &reqwest::Client,
    paths: &Paths,
    mc_version: &str,
    build: &str,
) -> Result<String, AppError> {
    let cache = paths.cache_dir();
    let known = loaders::versions(http, &cache, LoaderKind::Forge, mc_version).await?;
    let found = known.into_iter().find(|version| version.label == build);
    found.map(|version| version.id).ok_or_else(|| {
        AppError::Invalid(format!(
            "Forge {build} for Minecraft {mc_version} was not found. The pack was not imported."
        ))
    })
}

async fn setup(http: &reqwest::Client, paths: &Paths, plan: &Plan) -> Result<Setup, AppError> {
    check_version(&plan.mc_version)?;
    let mut loader = Loader {
        kind: LoaderKind::Vanilla,
        version: None,
    };
    if let Some((kind, version)) = &plan.loader {
        check_version(version)?;
        let version = if *kind == LoaderKind::Forge && plan.kind.is_none() {
            forge_id(http, paths, &plan.mc_version, version).await?
        } else {
            version.clone()
        };
        loader = Loader {
            kind: *kind,
            version: Some(version),
        };
    }
    let name: String = plan.name.trim().chars().take(MAX_NAME_LENGTH).collect();
    Ok(Setup {
        name: if name.trim().is_empty() {
            FALLBACK_NAME.into()
        } else {
            name
        },
        kind: plan.kind.unwrap_or(Kind::Java),
        mc_version: plan.mc_version.clone(),
        loader,
    })
}

/// Checks every target path and the total size before the first download starts.
fn pack_files(game: &Path, downloads: Vec<Remote>) -> Result<Vec<PackFile>, AppError> {
    let total = downloads.iter().fold(0u64, |sum, remote| {
        sum.saturating_add(remote.size.unwrap_or(0))
    });
    if total > MAX_PACK_BYTES {
        return Err(AppError::Invalid("The pack is too large to import.".into()));
    }
    let files = downloads.into_iter().map(|remote| {
        Ok(PackFile {
            path: target(game, &remote.path)?,
            url: remote.url,
            sha1: remote.sha1,
            size: remote.size,
        })
    });
    let mut files: Vec<PackFile> = files.collect::<Result<_, AppError>>()?;
    // Two entries for one file would write over each other.
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files.dedup_by(|a, b| a.path == b.path);
    Ok(files)
}

fn unpack(mut archive: Archive, folders: &[String], game: &Path) -> Result<(), AppError> {
    folders
        .iter()
        .try_for_each(|folder| archive.extract(folder, game))
}

/// Downloads first, then unpacks, so the pack's own files win.
async fn fill(
    archive: Archive,
    downloads: Vec<Remote>,
    restrict_hosts: bool,
    folders: Vec<String>,
    game: PathBuf,
    progress: &impl Fn(&str, usize, usize),
) -> Result<(), AppError> {
    let files = pack_files(&game, downloads)?;
    download::all(files, restrict_hosts, |done, total| {
        progress("downloading", done, total)
    })
    .await?;
    progress("extracting", 0, 0);
    tauri::async_runtime::spawn_blocking(move || unpack(archive, &folders, &game))
        .await
        .map_err(|error| AppError::Invalid(format!("Unpacking stopped: {error}. Try again.")))?
}

/// Creates the instance. On any error nothing of it is left behind.
pub async fn import(
    http: &reqwest::Client,
    paths: &Paths,
    file: &Path,
    progress: impl Fn(&str, usize, usize),
) -> Result<Imported, AppError> {
    progress("reading", 0, 0);
    let mut archive = Archive::open(file)?;
    let mut plan = read_plan(&mut archive)?;
    if !plan.curseforge.is_empty() {
        curseforge::resolve(http, &mut plan).await?;
    }
    let mut instance = super::build(setup(http, paths, &plan).await?)?;
    instance.options = plan.options;
    let folder = super::dir(paths, &instance.id)?;
    let game = folder.join("minecraft");
    fs::create_dir_all(&game)?;
    // `instance.json` is written last, so a half-imported instance never shows up.
    let filled = fill(
        archive,
        plan.downloads,
        plan.restrict_hosts,
        plan.folders,
        game,
        &progress,
    );
    let result = filled.await.and_then(|()| super::save(paths, &instance));
    if let Err(error) = result {
        // Best effort: the folder is new and only holds what this import wrote.
        let _ = fs::remove_dir_all(&folder);
        return Err(error);
    }
    Ok(Imported {
        instance,
        manual: plan.manual,
    })
}

#[cfg(test)]
mod tests;
