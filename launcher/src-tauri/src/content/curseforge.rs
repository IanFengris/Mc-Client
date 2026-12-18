//! api.curseforge.com. Needs an API key at build time.

use reqwest::RequestBuilder;
use serde_json::Value;

use super::{Category, ContentKind, FileInfo, Hit};
use crate::error::AppError;
use crate::instance::{Instance, LoaderKind};

pub const API_KEY: Option<&str> = option_env!("CURSEFORGE_API_KEY");

pub const API: &str = "https://api.curseforge.com/v1";
const GAME_ID: &str = "432";
const PAGE_SIZE: u32 = 20;
/// CurseForge sorts by popularity with this value.
const SORT_POPULARITY: &str = "2";
const REQUIRED_DEPENDENCY: u64 = 3;

fn class_id(kind: ContentKind) -> &'static str {
    match kind {
        ContentKind::Mod => "6",
        ContentKind::ResourcePack => "12",
        ContentKind::Shader => "6552",
        ContentKind::DataPack => "6945",
    }
}

/// Only mods are tied to a loader.
fn loader_type(kind: ContentKind, instance: &Instance) -> Option<&'static str> {
    match (kind, instance.loader.kind) {
        (ContentKind::Mod, LoaderKind::Forge) => Some("1"),
        (ContentKind::Mod, LoaderKind::Fabric) => Some("4"),
        (ContentKind::Mod, LoaderKind::Quilt) => Some("5"),
        _ => None,
    }
}

pub async fn get(request: RequestBuilder) -> Result<Value, AppError> {
    let key = API_KEY.ok_or_else(|| {
        AppError::Invalid("This build has no CurseForge API key (CURSEFORGE_API_KEY).".into())
    })?;
    let response = request.header("x-api-key", key).send().await?;
    Ok(response.error_for_status()?.json().await?)
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn number(value: &Value) -> String {
    value.as_u64().unwrap_or_default().to_string()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn icon(found: &Value) -> Option<String> {
    found["logo"]["thumbnailUrl"].as_str().map(str::to_string)
}

pub async fn search(
    http: &reqwest::Client,
    kind: ContentKind,
    instance: &Instance,
    query: &str,
    category: Option<&str>,
    offset: u32,
) -> Result<Vec<Hit>, AppError> {
    let mut parameters = vec![
        ("gameId", GAME_ID.to_string()),
        ("classId", class_id(kind).to_string()),
        ("searchFilter", query.to_string()),
        ("gameVersion", instance.mc_version.clone()),
        ("sortField", SORT_POPULARITY.to_string()),
        ("sortOrder", "desc".to_string()),
        ("index", offset.to_string()),
        ("pageSize", PAGE_SIZE.to_string()),
    ];
    if let Some(loader) = loader_type(kind, instance) {
        parameters.push(("modLoaderType", loader.to_string()));
    }
    if let Some(category) = category {
        parameters.push(("categoryId", category.to_string()));
    }
    let request = http.get(format!("{API}/mods/search")).query(&parameters);
    let body = get(request).await?;
    let hits = list(&body["data"]).iter().map(|found| Hit {
        project_id: number(&found["id"]),
        title: text(&found["name"]),
        author: text(&found["authors"][0]["name"]),
        description: text(&found["summary"]),
        icon_url: icon(found),
        downloads: found["downloadCount"].as_f64().unwrap_or_default() as u64,
        page_url: text(&found["links"]["websiteUrl"]),
    });
    Ok(hits.collect())
}

pub async fn categories(
    http: &reqwest::Client,
    kind: ContentKind,
) -> Result<Vec<Category>, AppError> {
    let request = http
        .get(format!("{API}/categories"))
        .query(&[("gameId", GAME_ID), ("classId", class_id(kind))]);
    let body = get(request).await?;
    let categories = list(&body["data"]).iter().map(|c| Category {
        id: number(&c["id"]),
        name: text(&c["name"]),
    });
    Ok(categories.collect())
}

/// CurseForge lists loaders and Minecraft versions in one mixed array.
pub fn parse_file(file: &Value) -> FileInfo {
    let mut game_versions = Vec::new();
    let mut loaders = Vec::new();
    for entry in list(&file["gameVersions"]).iter().filter_map(Value::as_str) {
        let lower = entry.to_lowercase();
        if ["forge", "fabric", "quilt"].contains(&lower.as_str()) {
            loaders.push(lower);
        } else {
            game_versions.push(entry.to_string());
        }
    }
    let sha1 = list(&file["hashes"])
        .iter()
        .find(|hash| hash["algo"] == 1)
        .map(|hash| text(&hash["value"]));
    FileInfo {
        project_id: number(&file["modId"]),
        version_id: number(&file["id"]),
        file_name: text(&file["fileName"]),
        url: file["downloadUrl"].as_str().map(str::to_string),
        sha1,
        size: file["fileLength"].as_u64().unwrap_or_default(),
        release: file["releaseType"] == 1,
        game_versions,
        loaders,
        requires: list(&file["dependencies"])
            .iter()
            .filter(|d| d["relationType"] == REQUIRED_DEPENDENCY)
            .map(|d| number(&d["modId"]))
            .collect(),
    }
}

/// Project IDs are numbers. Checking keeps anything else out of the address.
fn numeric(project: &str) -> Result<u64, AppError> {
    project
        .parse()
        .map_err(|_| AppError::Invalid("Invalid CurseForge project ID.".into()))
}

pub async fn files(
    http: &reqwest::Client,
    kind: ContentKind,
    instance: &Instance,
    project: &str,
) -> Result<Vec<FileInfo>, AppError> {
    let mut parameters = vec![("gameVersion", instance.mc_version.clone())];
    if let Some(loader) = loader_type(kind, instance) {
        parameters.push(("modLoaderType", loader.to_string()));
    }
    let url = format!("{API}/mods/{}/files", numeric(project)?);
    let body = get(http.get(url).query(&parameters)).await?;
    let mut files: Vec<FileInfo> = list(&body["data"]).iter().map(parse_file).collect();
    // IDs grow over time, so the highest is the newest.
    files.sort_by_key(|f| std::cmp::Reverse(f.version_id.parse::<u64>().unwrap_or(0)));
    Ok(files)
}

/// Title and icon of a project.
pub async fn project(
    http: &reqwest::Client,
    project_id: &str,
) -> Result<(String, Option<String>), AppError> {
    let url = format!("{API}/mods/{}", numeric(project_id)?);
    let body = get(http.get(url)).await?;
    Ok((text(&body["data"]["name"]), icon(&body["data"])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_read_from_the_api_format() {
        let file = parse_file(&serde_json::json!({
            "id": 5, "modId": 7, "fileName": "a.jar", "releaseType": 1, "downloadUrl": null,
            "gameVersions": ["1.21.4", "Fabric", "Client"],
            "hashes": [{"algo": 2, "value": "md5"}, {"algo": 1, "value": "sha"}],
            "dependencies": [{"modId": 9, "relationType": 3}, {"modId": 10, "relationType": 2}],
        }));
        assert_eq!(file.loaders, ["fabric"]);
        assert!(file.game_versions.contains(&"1.21.4".to_string()));
        assert_eq!((file.sha1.as_deref(), file.url), (Some("sha"), None));
        assert_eq!(file.requires, ["9"]);
    }
}
