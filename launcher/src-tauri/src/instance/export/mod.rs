//! Saves an instance to an archive.

mod mrpack;

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

pub use self::mrpack::{hashes, write_mrpack};
use super::import::{safe_options, target as checked_path};
use super::Instance;
use crate::error::AppError;

/// Left out unless the user ticks them. Worlds are personal and often large.
/// `.fabric` and `.mixin.out` are caches the loader builds again.
const OFF_BY_DEFAULT: [&str; 7] = [
    "logs",
    "crash-reports",
    "natives",
    "saves",
    ".launcher/cache",
    ".fabric",
    ".mixin.out",
];

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Zip,
    Mrpack,
}

/// A file or folder the user can tick. `path` is relative to the game folder, with `/`.
#[derive(Debug, Serialize)]
pub struct Entry {
    path: String,
    name: String,
    dir: bool,
    selected: bool,
    children: Vec<Entry>,
}

/// The game folder two levels deep: enough to pick single worlds or config folders.
pub fn entries(game: &Path) -> Result<Vec<Entry>, AppError> {
    list_level(game, "", 2)
}

fn list_level(folder: &Path, prefix: &str, levels: u8) -> Result<Vec<Entry>, AppError> {
    let found = match fs::read_dir(folder) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut entries = Vec::new();
    for item in found {
        let item = item?;
        let kind = item.file_type()?;
        if kind.is_symlink() {
            continue;
        }
        let name = item.file_name().to_string_lossy().into_owned();
        let path = format!("{prefix}{name}");
        let children = if kind.is_dir() && levels > 1 {
            list_level(&item.path(), &format!("{path}/"), levels - 1)?
        } else {
            Vec::new()
        };
        entries.push(Entry {
            selected: !OFF_BY_DEFAULT.contains(&path.as_str()),
            dir: kind.is_dir(),
            path,
            name,
            children,
        });
    }
    entries.sort_by_key(|entry| (!entry.dir, entry.name.to_lowercase()));
    Ok(entries)
}

/// Every file below `folder` as (relative path, full path), without excluded ones and links.
fn walk(
    folder: &Path,
    prefix: &str,
    excluded: &[String],
    into: &mut Vec<(String, PathBuf)>,
) -> Result<(), AppError> {
    for item in fs::read_dir(folder)? {
        let item = item?;
        let kind = item.file_type()?;
        let path = format!("{prefix}{}", item.file_name().to_string_lossy());
        if excluded.contains(&path) {
            continue;
        }
        if kind.is_dir() {
            walk(&item.path(), &format!("{path}/"), excluded, into)?;
        } else if kind.is_file() {
            into.push((path, item.path()));
        }
    }
    Ok(())
}

/// The files of the game folder that are to be exported.
pub fn selected_files(
    game: &Path,
    excluded: &[String],
) -> Result<Vec<(String, PathBuf)>, AppError> {
    let mut files = Vec::new();
    if game.is_dir() {
        walk(game, "", excluded, &mut files)?;
    }
    // Import refuses such names, so the export would be useless.
    let refused = |name: &String| checked_path(Path::new(""), name).is_err();
    if let Some((name, _)) = files.iter().find(|(name, _)| refused(name)) {
        return Err(AppError::Invalid(format!(
            "{name} has a name that can't be imported again. Rename it or leave its folder out."
        )));
    }
    files.sort();
    Ok(files)
}

fn add_text(zip: &mut ZipWriter<File>, name: &str, text: &[u8]) -> Result<(), AppError> {
    zip.start_file(name, SimpleFileOptions::default())?;
    zip.write_all(text)?;
    Ok(())
}

fn add_files(
    zip: &mut ZipWriter<File>,
    prefix: &str,
    files: &[(String, PathBuf)],
) -> Result<(), AppError> {
    // Worlds can pass the 4 GB limit of plain zip entries.
    let options = SimpleFileOptions::default().large_file(true);
    for (name, path) in files {
        zip.start_file(format!("{prefix}{name}"), options)?;
        io::copy(&mut File::open(path)?, zip)?;
    }
    Ok(())
}

/// Writes next to the target first, so a failed export leaves no broken archive.
fn write_archive(
    target: &Path,
    fill: impl FnOnce(&mut ZipWriter<File>) -> Result<(), AppError>,
) -> Result<(), AppError> {
    let mut partial = target.as_os_str().to_owned();
    partial.push(".part");
    let partial = PathBuf::from(partial);
    let result = File::create(&partial)
        .map_err(AppError::from)
        .and_then(|file| {
            let mut zip = ZipWriter::new(file);
            fill(&mut zip)?;
            zip.finish()?;
            Ok(fs::rename(&partial, target)?)
        });
    if result.is_err() {
        // Best effort: the half-written file is ours.
        let _ = fs::remove_file(&partial);
    }
    result
}

/// Our own format: `instance.json` and the game folder.
pub fn write_zip(
    instance: &Instance,
    files: &[(String, PathBuf)],
    target: &Path,
) -> Result<(), AppError> {
    let mut shared = instance.clone();
    shared.options = safe_options(shared.options);
    let manifest = serde_json::to_vec_pretty(&shared)?;
    write_archive(target, |zip| {
        add_text(zip, "instance.json", &manifest)?;
        add_files(zip, "minecraft/", files)
    })
}
