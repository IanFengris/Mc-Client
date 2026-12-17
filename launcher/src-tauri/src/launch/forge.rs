//! Runs what Forge's installer would do, and returns Forge's version JSON.

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::Deserialize;
use serde_json::Value;
use zip::ZipArchive;

use super::version::{maven_path, read_json, Library, VersionJson};
use crate::error::AppError;
use crate::http::{self, Download};
use crate::paths::{safe_join, write_json, Paths};

const MAVEN_URL: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";

#[derive(Deserialize)]
struct Profile {
    #[serde(default)]
    libraries: Vec<Library>,
    #[serde(default)]
    processors: Vec<Processor>,
    #[serde(default)]
    data: HashMap<String, Sides>,
}

#[derive(Deserialize)]
struct Sides {
    client: String,
}

#[derive(Deserialize)]
struct Processor {
    sides: Option<Vec<String>>,
    jar: String,
    #[serde(default)]
    classpath: Vec<String>,
    #[serde(default)]
    args: Vec<String>,
}

pub struct Install<'a> {
    pub paths: &'a Paths,
    /// Full Maven version, such as `1.20.1-47.2.0`.
    pub forge_version: &'a str,
    pub mc_version: &'a str,
    pub client_jar: &'a Path,
    pub java: &'a Path,
}

/// Where the finished version JSON is stored. It exists only after a successful install.
pub fn version_file(paths: &Paths, forge_version: &str) -> Result<PathBuf, AppError> {
    let folder = safe_join(&paths.versions_dir(), &format!("forge-{forge_version}"))?;
    Ok(folder.join("forge.json"))
}

pub async fn install(client: &reqwest::Client, job: Install<'_>) -> Result<VersionJson, AppError> {
    let result_file = version_file(job.paths, job.forge_version)?;
    if result_file.exists() {
        return read_json(&result_file);
    }
    let work = result_file.with_file_name("installer");
    let installer = download_installer(client, job.forge_version, &work).await?;
    let mut archive = ZipArchive::new(fs::File::open(&installer)?)?;
    let raw: Value = serde_json::from_slice(&entry(&mut archive, "install_profile.json")?)?;

    let version = if raw.get("versionInfo").is_some() {
        install_old(&mut archive, &raw, job.paths)?
    } else {
        let version: Value = serde_json::from_slice(&entry(&mut archive, "version.json")?)?;
        let profile: Profile = serde_json::from_value(raw)?;
        let typed: VersionJson = serde_json::from_value(version.clone())?;
        fetch_libraries(client, &mut archive, &profile.libraries, job.paths).await?;
        fetch_libraries(client, &mut archive, &typed.libraries, job.paths).await?;
        let data = data_values(&mut archive, &profile, &job, &installer, &work)?;
        run_processors(&profile.processors, &data, &job).await?;
        version
    };

    write_json(&result_file, &version)?;
    // The installer is only needed once. Failing to remove it does no harm.
    let _ = fs::remove_dir_all(work);
    read_json(&result_file)
}

async fn download_installer(
    client: &reqwest::Client,
    version: &str,
    work: &Path,
) -> Result<PathBuf, AppError> {
    let url = format!("{MAVEN_URL}/{version}/forge-{version}-installer.jar");
    let hash = client
        .get(format!("{url}.sha1"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let path = work.join("installer.jar");
    let download = Download {
        url,
        path: path.clone(),
        sha1: Some(hash.trim().to_string()),
        size: None,
    };
    // Without a known size an existing file would be trusted, so start clean.
    let _ = fs::remove_file(&path);
    http::download_all(client, vec![download], |_, _| {}).await?;
    Ok(path)
}

fn entry<R: Read + Seek>(archive: &mut ZipArchive<R>, name: &str) -> Result<Vec<u8>, AppError> {
    let mut bytes = Vec::new();
    archive.by_name(name)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn extract<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
    target: &Path,
) -> Result<(), AppError> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(target, entry(archive, name)?)?;
    Ok(())
}

/// Forge up to about 1.12: the profile contains the version JSON and one jar.
fn install_old<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    profile: &Value,
    paths: &Paths,
) -> Result<Value, AppError> {
    let missing = || AppError::Invalid("This Forge installer has an unknown format.".into());
    let file = profile["install"]["filePath"]
        .as_str()
        .ok_or_else(missing)?;
    let name = profile["install"]["path"].as_str().ok_or_else(missing)?;
    let target = safe_join(&paths.libraries_dir(), &maven_path(name)?)?;
    extract(archive, file, &target)?;

    let mut version = profile["versionInfo"].clone();
    // The universal jar is already in place and must not be downloaded.
    if let Some(libraries) = version["libraries"].as_array_mut() {
        for library in libraries {
            if library["name"].as_str() == Some(name) {
                library["downloads"] = serde_json::json!({ "artifact": { "url": "" } });
            }
        }
    }
    Ok(version)
}

/// Libraries with a URL are downloaded, the others are inside the installer under `maven/`.
async fn fetch_libraries<R: Read + Seek>(
    client: &reqwest::Client,
    archive: &mut ZipArchive<R>,
    libraries: &[Library],
    paths: &Paths,
) -> Result<(), AppError> {
    let mut downloads = Vec::new();
    for library in libraries {
        let Some(artifact) = library.downloads.as_ref().and_then(|d| d.artifact.as_ref()) else {
            continue;
        };
        let relative = match &artifact.path {
            Some(path) => path.clone(),
            None => maven_path(&library.name)?,
        };
        let target = safe_join(&paths.libraries_dir(), &relative)?;
        if artifact.url.is_empty() {
            let inside = format!("maven/{relative}");
            // Jars the processors generate are not in the installer.
            if archive.index_for_name(&inside).is_some() {
                extract(archive, &inside, &target)?;
            }
        } else {
            downloads.push(Download {
                url: artifact.url.clone(),
                path: target,
                sha1: artifact.sha1.clone(),
                size: artifact.size,
            });
        }
    }
    http::download_all(client, downloads, |_, _| {}).await
}

fn library_path(paths: &Paths, coordinate: &str) -> Result<String, AppError> {
    let path = safe_join(&paths.libraries_dir(), &maven_path(coordinate)?)?;
    Ok(path.display().to_string())
}

/// The values that `{NAME}` placeholders in processor arguments stand for.
fn data_values<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    profile: &Profile,
    job: &Install<'_>,
    installer: &Path,
    work: &Path,
) -> Result<HashMap<String, String>, AppError> {
    let mut data = HashMap::from([
        ("SIDE".to_string(), "client".to_string()),
        ("MINECRAFT_JAR".into(), job.client_jar.display().to_string()),
        ("MINECRAFT_VERSION".into(), job.mc_version.to_string()),
        ("ROOT".into(), work.display().to_string()),
        ("INSTALLER".into(), installer.display().to_string()),
        (
            "LIBRARY_DIR".into(),
            job.paths.libraries_dir().display().to_string(),
        ),
    ]);
    for (key, sides) in &profile.data {
        let value = &sides.client;
        let resolved = if let Some(coordinate) = bracketed(value) {
            library_path(job.paths, coordinate)?
        } else if let Some(inside) = value.strip_prefix('/') {
            let target = safe_join(work, inside)?;
            extract(archive, inside, &target)?;
            target.display().to_string()
        } else {
            value.trim_matches('\'').to_string()
        };
        data.insert(key.clone(), resolved);
    }
    Ok(data)
}

fn bracketed(value: &str) -> Option<&str> {
    value.strip_prefix('[')?.strip_suffix(']')
}

fn main_class(jar: &str) -> Result<String, AppError> {
    let mut archive = ZipArchive::new(fs::File::open(jar)?)?;
    let manifest =
        String::from_utf8_lossy(&entry(&mut archive, "META-INF/MANIFEST.MF")?).replace("\r\n ", "");
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("Main-Class:"))
        .map(|class| class.trim().to_string())
        .ok_or_else(|| AppError::Invalid(format!("{jar} has no main class.")))
}

async fn run_processors(
    processors: &[Processor],
    data: &HashMap<String, String>,
    job: &Install<'_>,
) -> Result<(), AppError> {
    let separator = if cfg!(windows) { ";" } else { ":" };
    let client_side = |processor: &&Processor| {
        processor
            .sides
            .as_ref()
            .is_none_or(|sides| sides.iter().any(|side| side == "client"))
    };
    for processor in processors.iter().filter(client_side) {
        let jar = library_path(job.paths, &processor.jar)?;
        let mut classpath = vec![jar.clone()];
        for coordinate in &processor.classpath {
            classpath.push(library_path(job.paths, coordinate)?);
        }
        let mut arguments = Vec::new();
        for argument in &processor.args {
            if let Some(coordinate) = bracketed(argument) {
                arguments.push(library_path(job.paths, coordinate)?);
                continue;
            }
            let mut text = argument.clone();
            for (key, value) in data {
                text = text.replace(&format!("{{{key}}}"), value);
            }
            arguments.push(text);
        }

        let mut command = tokio::process::Command::new(job.java);
        command
            .arg("-cp")
            .arg(classpath.join(separator))
            .arg(main_class(&jar)?)
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let output = command.output().await?;
        if !output.status.success() {
            let text = String::from_utf8_lossy(&output.stderr);
            let last: Vec<&str> = text.lines().rev().take(5).collect();
            return Err(AppError::Invalid(format!(
                "The Forge installer failed: {}",
                last.into_iter().rev().collect::<Vec<_>>().join(" | ")
            )));
        }
    }
    Ok(())
}
