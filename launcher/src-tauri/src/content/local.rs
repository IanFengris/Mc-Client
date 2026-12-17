//! What is installed in an instance.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};

use super::{curseforge, is_compatible, mod_loaders, modrinth, ContentKind, Source};
use crate::error::AppError;
use crate::instance::{self, Instance};
use crate::paths::{safe_join, write_json, Paths};

/// Loaders ignore files with this ending.
pub const DISABLED: &str = ".disabled";

/// Where an installed file came from.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub source: Source,
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub icon_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Item {
    /// Name without the disabled ending.
    pub file_name: String,
    pub enabled: bool,
    pub title: String,
    pub version: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Update {
    pub file_name: String,
    pub source: Source,
    pub project_id: String,
}

fn game_dir(paths: &Paths, id: &str) -> Result<PathBuf, AppError> {
    Ok(instance::dir(paths, id)?.join("minecraft"))
}

fn records_file(paths: &Paths, id: &str) -> Result<PathBuf, AppError> {
    Ok(game_dir(paths, id)?.join(".launcher").join("content.json"))
}

pub fn records(paths: &Paths, id: &str) -> Result<HashMap<String, Record>, AppError> {
    match fs::read(records_file(paths, id)?) {
        // A damaged file only loses titles and update checks, so start over.
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(error) => Err(error.into()),
    }
}

pub fn save_records(
    paths: &Paths,
    id: &str,
    records: &HashMap<String, Record>,
) -> Result<(), AppError> {
    write_json(&records_file(paths, id)?, records)
}

fn read_entry(jar: &mut zip::ZipArchive<fs::File>, name: &str) -> Option<String> {
    let mut text = String::new();
    jar.by_name(name).ok()?.read_to_string(&mut text).ok()?;
    Some(text)
}

/// Name and version as the mod describes itself.
fn jar_metadata(path: &Path) -> Option<(String, Option<String>)> {
    let mut jar = zip::ZipArchive::new(fs::File::open(path).ok()?).ok()?;
    let owned = |value: &Value| value.as_str().map(str::to_string);
    if let Some(text) = read_entry(&mut jar, "fabric.mod.json") {
        let json: Value = serde_json::from_str(&text).ok()?;
        return Some((owned(&json["name"])?, owned(&json["version"])));
    }
    if let Some(text) = read_entry(&mut jar, "quilt.mod.json") {
        let json: Value = serde_json::from_str(&text).ok()?;
        let loader = &json["quilt_loader"];
        let name = owned(&loader["metadata"]["name"])?;
        return Some((name, owned(&loader["version"])));
    }
    if let Some(text) = read_entry(&mut jar, "META-INF/mods.toml") {
        let name = toml_value(&text, "displayName")?;
        return Some((name, toml_value(&text, "version")));
    }
    let text = read_entry(&mut jar, "mcmod.info")?;
    let json: Value = serde_json::from_str(&text).ok()?;
    let first = if json.is_array() {
        &json[0]
    } else {
        &json["modList"][0]
    };
    Some((owned(&first["name"])?, owned(&first["version"])))
}

/// shortcut: reads the first `key="value"` line only; use a TOML parser if names get lost.
fn toml_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let rest = line.trim().strip_prefix(key)?.trim_start();
        let value = rest.strip_prefix('=')?.trim().strip_prefix('"')?;
        let value = value.split('"').next()?;
        // `${file.jarVersion}` is filled in by Forge and means nothing here.
        (!value.contains("${")).then(|| value.to_string())
    })
}

fn extension(kind: ContentKind) -> &'static str {
    if kind == ContentKind::Mod {
        "jar"
    } else {
        "zip"
    }
}

pub fn list(paths: &Paths, id: &str, kind: ContentKind) -> Result<Vec<Item>, AppError> {
    let folder = game_dir(paths, id)?.join(kind.folder());
    let records = records(paths, id)?;
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let ending = format!(".{}", extension(kind));
    let mut items = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let file_name = name.strip_suffix(DISABLED).unwrap_or(&name).to_string();
        if !file_name.ends_with(&ending) {
            continue;
        }
        let record = records.get(&file_name);
        let metadata = (kind == ContentKind::Mod)
            .then(|| jar_metadata(&entry.path()))
            .flatten();
        let (title, version) = match (metadata, record) {
            (Some(found), _) => found,
            (None, Some(record)) => (record.title.clone(), None),
            (None, None) => (file_name.clone(), None),
        };
        items.push(Item {
            enabled: !name.ends_with(DISABLED),
            title,
            version,
            icon_url: record.and_then(|r| r.icon_url.clone()),
            file_name,
        });
    }
    items.sort_by_key(|item| item.title.to_lowercase());
    Ok(items)
}

/// The file as it is on disk, enabled or disabled.
fn existing(paths: &Paths, id: &str, kind: ContentKind, name: &str) -> Result<PathBuf, AppError> {
    let folder = game_dir(paths, id)?.join(kind.folder());
    let candidates = [name.to_string(), format!("{name}{DISABLED}")];
    for candidate in candidates {
        let path = safe_join(&folder, &candidate)?;
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(AppError::Invalid(format!("{name} is not there anymore.")))
}

pub fn set_enabled(
    paths: &Paths,
    id: &str,
    kind: ContentKind,
    name: &str,
    enabled: bool,
) -> Result<(), AppError> {
    let current = existing(paths, id, kind, name)?;
    let target = if enabled {
        current.with_file_name(name)
    } else {
        current.with_file_name(format!("{name}{DISABLED}"))
    };
    Ok(fs::rename(current, target)?)
}

pub fn delete(paths: &Paths, id: &str, kind: ContentKind, name: &str) -> Result<(), AppError> {
    fs::remove_file(existing(paths, id, kind, name)?)?;
    let mut records = records(paths, id)?;
    records.remove(name);
    save_records(paths, id, &records)
}

/// After an update: removes the replaced file and keeps the user's disabled state.
pub fn replace(
    paths: &Paths,
    id: &str,
    kind: ContentKind,
    old: &str,
    new: &str,
    was_enabled: bool,
) -> Result<(), AppError> {
    // A record based cleanup may have removed the old file already.
    if old != new && existing(paths, id, kind, old).is_ok() {
        delete(paths, id, kind, old)?;
    }
    if !was_enabled {
        // With the same name this overwrites the old disabled file.
        let folder = game_dir(paths, id)?.join(kind.folder());
        fs::rename(
            safe_join(&folder, new)?,
            safe_join(&folder, &format!("{new}{DISABLED}"))?,
        )?;
    }
    Ok(())
}

/// Copies files the user picked. Other file types are rejected.
pub fn add_files(
    paths: &Paths,
    id: &str,
    kind: ContentKind,
    files: &[PathBuf],
) -> Result<(), AppError> {
    let folder = game_dir(paths, id)?.join(kind.folder());
    let expected = extension(kind);
    for file in files {
        let right_type = file
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(expected));
        let name = file.file_name().filter(|_| right_type).ok_or_else(|| {
            AppError::Invalid(format!("Only .{expected} files can be added here."))
        })?;
        fs::create_dir_all(&folder)?;
        fs::copy(file, folder.join(name))?;
    }
    Ok(())
}

/// Installed files for which a newer compatible file exists.
pub async fn updates(
    client: &reqwest::Client,
    paths: &Paths,
    instance: &Instance,
    kind: ContentKind,
) -> Result<Vec<Update>, AppError> {
    let records = records(paths, &instance.id)?;
    let mut hashes = HashMap::new();
    let mut result = Vec::new();
    for item in list(paths, &instance.id, kind)? {
        let record = records.get(&item.file_name);
        match record.filter(|r| r.source == Source::CurseForge) {
            // shortcut: CurseForge files added by hand are not recognised; needs fingerprints.
            Some(record) if curseforge::API_KEY.is_some() => {
                let project = &record.project_id;
                let files = curseforge::files(client, kind, instance, project).await?;
                let newest = files.iter().find(|f| is_compatible(kind, f, instance));
                if newest.is_some_and(|f| f.version_id != record.version_id) {
                    result.push(Update {
                        file_name: item.file_name,
                        source: Source::CurseForge,
                        project_id: project.clone(),
                    });
                }
            }
            Some(_) => {}
            None => {
                let path = existing(paths, &instance.id, kind, &item.file_name)?;
                hashes.insert(hex::encode(Sha1::digest(fs::read(path)?)), item.file_name);
            }
        }
    }
    if hashes.is_empty() {
        return Ok(result);
    }
    let loaders = if kind == ContentKind::Mod {
        mod_loaders(instance)
    } else {
        &[]
    };
    let known: Vec<String> = hashes.keys().cloned().collect();
    let latest = modrinth::latest_for_hashes(client, &known, loaders, &instance.mc_version).await?;
    for (hash, file) in latest {
        let changed = file.sha1.as_deref() != Some(hash.as_str());
        if let Some(name) = hashes.get(&hash).filter(|_| changed) {
            result.push(Update {
                file_name: name.clone(),
                source: Source::Modrinth,
                project_id: file.project_id,
            });
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{Kind, Loader, LoaderKind, Setup};

    #[test]
    fn files_can_be_disabled_enabled_and_deleted() {
        let folder = std::env::temp_dir().join(format!("mcclient-content-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = Paths::load(folder).unwrap();
        let setup = Setup {
            name: "a".into(),
            kind: Kind::Java,
            mc_version: "1.21.4".into(),
            loader: Loader {
                kind: LoaderKind::Vanilla,
                version: None,
            },
        };
        let id = instance::create(&paths, setup).unwrap().id;
        let mods = game_dir(&paths, &id).unwrap().join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join("a.jar"), "x").unwrap();

        set_enabled(&paths, &id, ContentKind::Mod, "a.jar", false).unwrap();
        assert!(mods.join("a.jar.disabled").exists());
        assert!(!list(&paths, &id, ContentKind::Mod).unwrap()[0].enabled);
        set_enabled(&paths, &id, ContentKind::Mod, "a.jar", true).unwrap();
        assert!(mods.join("a.jar").exists());

        assert!(delete(&paths, &id, ContentKind::Mod, "../instance.json").is_err());
        delete(&paths, &id, ContentKind::Mod, "a.jar").unwrap();
        assert!(list(&paths, &id, ContentKind::Mod).unwrap().is_empty());
    }

    #[test]
    fn updating_removes_the_old_file_and_keeps_it_disabled() {
        let folder = std::env::temp_dir().join(format!("mcclient-replace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let paths = Paths::load(folder).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        let mods = game_dir(&paths, &id).unwrap().join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join("old.jar.disabled"), "1").unwrap();
        fs::write(mods.join("new.jar"), "2").unwrap();

        replace(&paths, &id, ContentKind::Mod, "old.jar", "new.jar", false).unwrap();
        assert!(!mods.join("old.jar.disabled").exists());
        assert!(mods.join("new.jar.disabled").exists() && !mods.join("new.jar").exists());
    }

    #[test]
    fn forge_metadata_is_read() {
        let toml = "modId=\"x\"\nversion=\"${file.jarVersion}\"\ndisplayName = \"My Mod\" #c";
        assert_eq!(toml_value(toml, "displayName").as_deref(), Some("My Mod"));
        assert_eq!(toml_value(toml, "version"), None);
    }
}
