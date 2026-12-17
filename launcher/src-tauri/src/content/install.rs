//! Installs a project together with everything it requires.

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::PathBuf;

use super::local::{self, Record};
use super::{curseforge, is_compatible, modrinth, ContentKind, FileInfo, Source};
use crate::error::AppError;
use crate::http::{self, Download};
use crate::instance::{self, Instance, Kind};
use crate::paths::{safe_join, Paths};

pub struct Request<'a> {
    pub source: Source,
    pub kind: ContentKind,
    pub project_id: &'a str,
    /// Only for data packs: the world they belong to.
    pub world: Option<&'a str>,
}

/// The newest compatible file, preferring releases over betas.
async fn newest(
    client: &reqwest::Client,
    source: Source,
    kind: ContentKind,
    instance: &Instance,
    project: &str,
) -> Result<Option<FileInfo>, AppError> {
    let files = match source {
        Source::Modrinth => modrinth::files(client, instance, project).await?,
        Source::CurseForge => curseforge::files(client, kind, instance, project).await?,
    };
    // This check is what guarantees compatibility, whatever the server filtered.
    let mut fitting = files
        .into_iter()
        .filter(|file| is_compatible(kind, file, instance) && fits_kind(kind, file));
    let first = fitting.next();
    Ok(match first {
        Some(file) if !file.release => fitting.find(|f| f.release).or(Some(file)),
        other => other,
    })
}

/// A Modrinth project can offer both a mod and a data pack. Take the right one.
fn fits_kind(kind: ContentKind, file: &FileInfo) -> bool {
    kind != ContentKind::DataPack
        || file.file_name.ends_with(".zip")
        || file.loaders.iter().any(|loader| loader == "datapack")
}

fn target_dir(
    paths: &Paths,
    instance: &Instance,
    kind: ContentKind,
    world: Option<&str>,
) -> Result<PathBuf, AppError> {
    let game = instance::dir(paths, &instance.id)?.join("minecraft");
    if kind != ContentKind::DataPack {
        return Ok(game.join(kind.folder()));
    }
    let world = world.ok_or_else(|| AppError::Invalid("Choose a world.".into()))?;
    Ok(safe_join(&game.join("saves"), world)?.join(kind.folder()))
}

/// Returns the file names that were added. Dependencies already installed are left alone.
pub async fn install(
    client: &reqwest::Client,
    paths: &Paths,
    instance: &Instance,
    request: Request<'_>,
) -> Result<Vec<String>, AppError> {
    if instance.kind == Kind::Rust {
        return Err(AppError::Invalid(
            "Java content does not work in Rust instances.".into(),
        ));
    }
    let installed: HashSet<String> = local::records(paths, &instance.id)?
        .into_values()
        .map(|record| record.project_id)
        .collect();

    // Find every file first, so a missing dependency installs nothing at all.
    let mut queue = VecDeque::from([(request.project_id.to_string(), request.kind)]);
    let mut seen = HashSet::new();
    let mut wanted = Vec::new();
    while let Some((project, kind)) = queue.pop_front() {
        let is_dependency = project != request.project_id;
        if !seen.insert(project.clone()) || (is_dependency && installed.contains(&project)) {
            continue;
        }
        let file = newest(client, request.source, kind, instance, &project).await?;
        let file = file.ok_or_else(|| {
            AppError::Invalid(format!(
                "Project {project} has no file for Minecraft {} with this mod loader.",
                instance.mc_version
            ))
        })?;
        // Dependencies are mods, whatever requires them (a shader can require Iris).
        let required = file.requires.iter();
        queue.extend(required.map(|id| (id.clone(), ContentKind::Mod)));
        wanted.push((kind, file));
    }

    let mut downloads = Vec::new();
    for (kind, file) in &wanted {
        let folder = target_dir(paths, instance, *kind, request.world)?;
        let url = file.url.clone().ok_or_else(|| {
            AppError::Invalid(format!(
                "The author of {} only allows manual downloads from the website.",
                file.file_name
            ))
        })?;
        downloads.push(Download {
            url,
            path: safe_join(&folder, &file.file_name)?,
            sha1: file.sha1.clone(),
            size: Some(file.size),
        });
    }
    http::download_all(client, downloads, |_, _| {}).await?;
    remember(client, paths, instance, &request, wanted).await
}

/// Writes down where the files came from and removes older files of the same projects.
async fn remember(
    client: &reqwest::Client,
    paths: &Paths,
    instance: &Instance,
    request: &Request<'_>,
    files: Vec<(ContentKind, FileInfo)>,
) -> Result<Vec<String>, AppError> {
    let mut records = local::records(paths, &instance.id)?;
    let mut added = Vec::new();
    for (kind, file) in files {
        let (title, icon_url) = match request.source {
            Source::Modrinth => modrinth::project(client, &file.project_id).await?,
            Source::CurseForge => curseforge::project(client, &file.project_id).await?,
        };
        let old: Vec<String> = records
            .iter()
            .filter(|(name, r)| r.project_id == file.project_id && **name != file.file_name)
            .map(|(name, _)| name.clone())
            .collect();
        for name in old {
            let folder = target_dir(paths, instance, kind, request.world)?;
            for candidate in [name.clone(), format!("{name}{}", local::DISABLED)] {
                let path = safe_join(&folder, &candidate)?;
                if path.is_file() {
                    fs::remove_file(path)?;
                }
            }
            records.remove(&name);
        }
        records.insert(
            file.file_name.clone(),
            Record {
                source: request.source,
                project_id: file.project_id,
                version_id: file.version_id,
                title,
                icon_url,
            },
        );
        added.push(file.file_name);
    }
    local::save_records(paths, &instance.id, &records)?;
    Ok(added)
}
