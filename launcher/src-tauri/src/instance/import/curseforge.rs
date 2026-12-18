//! CurseForge packs: `manifest.json` lists project and file IDs, plus an overrides folder.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{json, Value};

use super::{loader_from, Archive, ManualFile, Plan, Remote};
use crate::content::curseforge;
use crate::error::AppError;

pub const MANIFEST: &str = "manifest.json";
/// CurseForge accepts this many IDs per request.
const BATCH: usize = 500;
const MAX_FILES: usize = 10_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    manifest_type: String,
    #[serde(default)]
    name: String,
    minecraft: Minecraft,
    #[serde(default)]
    files: Vec<Listed>,
    #[serde(default)]
    overrides: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Minecraft {
    version: String,
    #[serde(default)]
    mod_loaders: Vec<ModLoader>,
}

#[derive(Deserialize)]
struct ModLoader {
    id: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Deserialize)]
struct Listed {
    #[serde(rename = "fileID")]
    file_id: u64,
}

pub fn plan(archive: &mut Archive) -> Result<Plan, AppError> {
    let manifest: Manifest = serde_json::from_str(&archive.read_text(MANIFEST)?)?;
    if manifest.manifest_type != "minecraftModpack" || manifest.files.len() > MAX_FILES {
        return Err(AppError::Invalid(
            "This manifest.json is not a CurseForge modpack.".into(),
        ));
    }
    let loaders = &manifest.minecraft.mod_loaders;
    let primary = loaders.iter().find(|l| l.primary).or(loaders.first());
    // An ID looks like `forge-47.2.0`.
    let loader = loader_from(primary.map(|l| {
        let (name, version) = l.id.split_once('-').unwrap_or((&l.id, ""));
        (name.to_string(), version.to_string())
    }))?;
    let overrides = manifest.overrides.unwrap_or_else(|| "overrides".into());
    // A repeated ID is answered once, which would look like a missing file.
    let mut file_ids: Vec<u64> = manifest.files.iter().map(|f| f.file_id).collect();
    file_ids.sort_unstable();
    file_ids.dedup();
    Ok(Plan {
        name: manifest.name,
        mc_version: manifest.minecraft.version,
        loader,
        folders: vec![format!("{}/", overrides.trim_end_matches('/'))],
        curseforge: file_ids,
        ..Plan::default()
    })
}

/// Where CurseForge files of a kind belong. Mods are the default.
fn folder(class_id: u64) -> &'static str {
    match class_id {
        12 => "resourcepacks",
        6552 => "shaderpacks",
        6945 => "datapacks",
        _ => "mods",
    }
}

/// Asks for many entries by ID; `route` is `mods` or `mods/files`, `key` names the ID list.
async fn by_ids(
    http: &reqwest::Client,
    route: &str,
    key: &str,
    ids: &[u64],
) -> Result<Vec<Value>, AppError> {
    let mut all = Vec::new();
    for batch in ids.chunks(BATCH) {
        let request = http
            .post(format!("{}/{route}", curseforge::API))
            .json(&json!({ key: batch }));
        if let Value::Array(found) = curseforge::get(request).await?["data"].take() {
            all.extend(found);
        }
    }
    Ok(all)
}

/// Turns the file IDs into downloads. Files their authors block become manual links.
pub async fn resolve(http: &reqwest::Client, plan: &mut Plan) -> Result<(), AppError> {
    let files = by_ids(http, "mods/files", "fileIds", &plan.curseforge).await?;
    if files.len() < plan.curseforge.len() {
        return Err(AppError::Invalid(
            "CurseForge no longer has some files of this pack. It was not imported.".into(),
        ));
    }
    let project_ids: Vec<u64> = files.iter().filter_map(|f| f["modId"].as_u64()).collect();
    let projects: HashMap<u64, Value> = by_ids(http, "mods", "modIds", &project_ids)
        .await?
        .into_iter()
        .filter_map(|p| Some((p["id"].as_u64()?, p)))
        .collect();
    for file in &files {
        add(plan, file, &projects);
    }
    Ok(())
}

fn add(plan: &mut Plan, file: &Value, projects: &HashMap<u64, Value>) {
    let info = curseforge::parse_file(file);
    let project = file["modId"].as_u64().and_then(|id| projects.get(&id));
    let class_id = project.and_then(|p| p["classId"].as_u64()).unwrap_or(0);
    let path = format!("{}/{}", folder(class_id), info.file_name);
    match info.url {
        Some(url) => plan.downloads.push(Remote {
            path,
            url,
            sha1: info.sha1,
            size: Some(info.size),
        }),
        None => {
            let page = project.and_then(|p| p["links"]["websiteUrl"].as_str());
            plan.manual.push(ManualFile {
                path,
                url: page.map(|page| format!("{page}/files/{}", info.version_id)),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_files_get_a_manual_link_and_others_go_to_their_folder() {
        let projects = HashMap::from([(
            7,
            json!({"classId": 12, "links": {"websiteUrl": "https://example.org/p"}}),
        )]);
        let mut plan = Plan::default();
        let blocked = json!({"id": 5, "modId": 7, "fileName": "a.zip", "downloadUrl": null});
        add(&mut plan, &blocked, &projects);
        let open = json!({"id": 6, "modId": 8, "fileName": "b.jar",
            "downloadUrl": "https://edge.forgecdn.net/b.jar"});
        add(&mut plan, &open, &projects);
        assert_eq!(plan.manual[0].path, "resourcepacks/a.zip");
        let link = plan.manual[0].url.as_deref();
        assert_eq!(link, Some("https://example.org/p/files/5"));
        assert_eq!(plan.downloads[0].path, "mods/b.jar");
    }
}
