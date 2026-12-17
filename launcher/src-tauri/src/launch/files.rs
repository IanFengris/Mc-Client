//! Libraries, assets, the client jar and natives.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::rules::{allowed, OS_NAME};
use super::version::{maven_path, read_json, Artifact, Library, VersionJson};
use crate::error::AppError;
use crate::http::Download;
use crate::paths::safe_join;

const DEFAULT_REPOSITORY: &str = "https://libraries.minecraft.net/";
const RESOURCES_URL: &str = "https://resources.download.minecraft.net";

/// What the libraries of one version need.
#[derive(Default)]
pub struct Libraries {
    pub downloads: Vec<Download>,
    pub classpath: Vec<PathBuf>,
    /// Jars whose `.dll` / `.so` files must be unpacked.
    pub natives: Vec<PathBuf>,
}

fn download_of(artifact: &Artifact, path: PathBuf) -> Download {
    Download {
        url: artifact.url.clone(),
        path,
        sha1: artifact.sha1.clone(),
        size: artifact.size,
    }
}

/// The classpath lists each `group:artifact:classifier` once.
fn dedup_key(name: &str) -> String {
    let mut parts: Vec<&str> = name.split(':').collect();
    if parts.len() > 2 {
        parts.remove(2);
    }
    parts.join(":")
}

pub fn libraries(version: &VersionJson, dir: &Path) -> Result<Libraries, AppError> {
    let mut result = Libraries::default();
    let mut seen = HashSet::new();
    let wanted = |library: &&Library| allowed(&library.rules) && library.clientreq != Some(false);

    for library in version.libraries.iter().filter(wanted) {
        // Old natives: a separate classifier jar per operating system.
        if let Some(classifier) = library.natives.as_ref().and_then(|map| map.get(OS_NAME)) {
            let classifier = classifier.replace("${arch}", "64");
            let artifact = library
                .downloads
                .as_ref()
                .and_then(|downloads| downloads.classifiers.get(&classifier));
            if let Some(artifact) = artifact {
                let fallback = maven_path(&format!("{}:{classifier}", library.name))?;
                let path = safe_join(dir, artifact.path.as_deref().unwrap_or(&fallback))?;
                result.downloads.push(download_of(artifact, path.clone()));
                result.natives.push(path);
            }
        }

        let (path, download) = match &library.downloads {
            Some(downloads) => {
                let Some(artifact) = &downloads.artifact else {
                    continue;
                };
                let fallback = maven_path(&library.name)?;
                let path = safe_join(dir, artifact.path.as_deref().unwrap_or(&fallback))?;
                (path.clone(), download_of(artifact, path))
            }
            None => {
                let relative = maven_path(&library.name)?;
                let repository = library.url.as_deref().unwrap_or(DEFAULT_REPOSITORY);
                // Old Forge files still point at the retired address.
                let repository = repository.replace(
                    "http://files.minecraftforge.net/maven/",
                    "https://maven.minecraftforge.net/",
                );
                let path = safe_join(dir, &relative)?;
                let url = format!("{}/{relative}", repository.trim_end_matches('/'));
                let download = Download {
                    url,
                    path: path.clone(),
                    sha1: None,
                    size: None,
                };
                (path, download)
            }
        };
        // Files without a URL are created or unpacked by the Forge installer.
        if library.downloads.is_none() || !download.url.is_empty() {
            result.downloads.push(download);
        }
        if library.name.ends_with(&format!(":natives-{OS_NAME}")) {
            result.natives.push(path.clone());
        }
        if seen.insert(dedup_key(&library.name)) {
            result.classpath.push(path);
        }
    }
    Ok(result)
}

#[derive(Deserialize)]
struct AssetList {
    objects: std::collections::HashMap<String, Asset>,
    #[serde(default, rename = "virtual")]
    is_virtual: bool,
    #[serde(default)]
    map_to_resources: bool,
}

#[derive(Deserialize)]
struct Asset {
    hash: String,
    size: u64,
}

/// Reads a downloaded asset index and lists every object it needs.
pub fn assets(index_file: &Path, assets_dir: &Path) -> Result<Vec<Download>, AppError> {
    let list: AssetList = read_json(index_file)?;
    list.objects
        .values()
        .map(|asset| {
            let prefix = asset.hash.get(..2).unwrap_or_default();
            let relative = format!("{prefix}/{}", asset.hash);
            Ok(Download {
                url: format!("{RESOURCES_URL}/{relative}"),
                path: safe_join(&assets_dir.join("objects"), &relative)?,
                sha1: Some(asset.hash.clone()),
                size: Some(asset.size),
            })
        })
        .collect()
}

/// Very old versions read assets by name instead of by hash.
/// Returns the folder the game must be given as `${game_assets}`.
pub fn copy_legacy_assets(
    index_file: &Path,
    assets_dir: &Path,
    game_dir: &Path,
) -> Result<PathBuf, AppError> {
    let list: AssetList = read_json(index_file)?;
    let target = if list.map_to_resources {
        game_dir.join("resources")
    } else if list.is_virtual {
        assets_dir.join("virtual").join("legacy")
    } else {
        return Ok(assets_dir.to_path_buf());
    };
    for (name, asset) in &list.objects {
        let prefix = asset.hash.get(..2).unwrap_or_default();
        let source = assets_dir.join("objects").join(prefix).join(&asset.hash);
        let destination = safe_join(&target, name)?;
        if !destination.exists() {
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(source, destination)?;
        }
    }
    Ok(target)
}

/// Empties `target` and unpacks the native libraries into it.
pub fn extract_natives(jars: &[PathBuf], target: &Path) -> Result<(), AppError> {
    if target.exists() {
        fs::remove_dir_all(target)?;
    }
    fs::create_dir_all(target)?;
    for jar in jars {
        let mut archive = zip::ZipArchive::new(fs::File::open(jar)?)?;
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;
            let name = entry.name().to_string();
            let is_native = name.ends_with(".dll") || name.ends_with(".so");
            // Only the file name is used, so an entry can never leave the folder.
            let file_name = name.rsplit('/').next().unwrap_or_default();
            if is_native && !file_name.contains('\\') {
                std::io::copy(&mut entry, &mut fs::File::create(target.join(file_name))?)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraries_are_listed_once_and_server_only_ones_are_skipped() {
        let version: VersionJson = serde_json::from_str(
            r#"{"libraries":[
                {"name":"a:lib:2","url":"https://example.org/maven/"},
                {"name":"a:lib:1"},
                {"name":"a:server:1","clientreq":false}]}"#,
        )
        .unwrap();
        let result = libraries(&version, Path::new("libs")).unwrap();
        assert_eq!(result.classpath.len(), 1);
        assert!(result.classpath[0].ends_with("lib-2.jar"));
        assert_eq!(
            result.downloads[0].url,
            "https://example.org/maven/a/lib/2/lib-2.jar"
        );
    }
}
