//! api.modrinth.com

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{json, Value};

use super::{fits, mod_loaders, Category, ContentKind, FileInfo, Filters, Hit};
use crate::error::AppError;
use crate::instance::Instance;

const API: &str = "https://api.modrinth.com/v2";
const PAGE_SIZE: u32 = 20;

const MAX_CATEGORIES: usize = 10;
const LOADERS: [&str; 3] = ["fabric", "quilt", "forge"];

/// Only what Minecraft versions are made of, so a value can't break out of its facet.
fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn valid_category(category: &str) -> bool {
    !category.is_empty()
        && category
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

fn facets(kind: ContentKind, instance: &Instance, filters: &Filters) -> Result<String, AppError> {
    if filters.categories.len() > MAX_CATEGORIES
        || !filters.categories.iter().all(|c| valid_category(c))
    {
        return Err(AppError::Invalid(format!(
            "Pick at most {MAX_CATEGORIES} categories from the list."
        )));
    }
    let mut facets = Vec::new();
    let mut loaders: Vec<String> = Vec::new();
    if filters.compatible_only {
        facets.push(vec![format!("versions:{}", instance.mc_version)]);
        loaders = mod_loaders(instance)
            .iter()
            .map(|l| l.to_string())
            .collect();
    } else {
        if let Some(version) = filters.mc_version.as_deref() {
            if !valid_version(version) {
                return Err(AppError::Invalid(
                    "The Minecraft version may only contain letters, digits and . - _. Pick one from the list.".into(),
                ));
            }
            facets.push(vec![format!("versions:{version}")]);
        }
        if let Some(loader) = filters.loader.as_deref() {
            if !LOADERS.contains(&loader) {
                return Err(AppError::Invalid(
                    "The loader must be Fabric, Quilt or Forge. Pick one from the list.".into(),
                ));
            }
            loaders.push(loader.to_string());
        }
    }
    match kind {
        ContentKind::Mod => {
            facets.push(vec!["project_type:mod".into()]);
            if !loaders.is_empty() {
                facets.push(loaders.iter().map(|l| format!("categories:{l}")).collect());
            }
        }
        ContentKind::ResourcePack => facets.push(vec!["project_type:resourcepack".into()]),
        ContentKind::Shader => facets.push(vec!["project_type:shader".into()]),
        ContentKind::DataPack => facets.push(vec!["categories:datapack".into()]),
    }
    for category in &filters.categories {
        facets.push(vec![format!("categories:{category}")]);
    }
    Ok(json!(facets).to_string())
}

/// Builds an address from path segments, so an odd ID can't change it.
fn endpoint(segments: &[&str]) -> Result<reqwest::Url, AppError> {
    let invalid = || AppError::Invalid("Invalid API address.".into());
    let mut url = reqwest::Url::parse(API).map_err(|_| invalid())?;
    url.path_segments_mut()
        .map_err(|()| invalid())?
        .extend(segments);
    Ok(url)
}

async fn get<T: serde::de::DeserializeOwned>(
    request: reqwest::RequestBuilder,
) -> Result<T, AppError> {
    Ok(request.send().await?.error_for_status()?.json().await?)
}

pub async fn search(
    http: &reqwest::Client,
    kind: ContentKind,
    instance: &Instance,
    filters: &Filters,
) -> Result<Vec<Hit>, AppError> {
    #[derive(Deserialize)]
    struct Found {
        project_id: String,
        slug: String,
        title: String,
        author: String,
        description: String,
        icon_url: Option<String>,
        downloads: u64,
        #[serde(default)]
        versions: Vec<String>,
        /// Includes the loaders.
        #[serde(default)]
        categories: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Page {
        hits: Vec<Found>,
    }
    let request = http.get(endpoint(&["search"])?).query(&[
        ("query", filters.query.as_str()),
        ("index", filters.sort.index()),
        ("offset", &filters.offset.to_string()),
        ("limit", &PAGE_SIZE.to_string()),
        ("facets", &facets(kind, instance, filters)?),
    ]);
    let page: Page = get(request).await?;
    let hits = page.hits.into_iter().map(|found| Hit {
        page_url: format!("https://modrinth.com/project/{}", found.slug),
        project_id: found.project_id,
        title: found.title,
        author: found.author,
        description: found.description,
        icon_url: found.icon_url.filter(|url| !url.is_empty()),
        downloads: found.downloads,
        compatible: fits(kind, &found.versions, &found.categories, instance),
    });
    Ok(hits.collect())
}

pub async fn categories(
    http: &reqwest::Client,
    kind: ContentKind,
) -> Result<Vec<Category>, AppError> {
    let all: Vec<Value> = get(http.get(endpoint(&["tag", "category"])?)).await?;
    // Data packs share the categories of mods.
    let project_type = match kind {
        ContentKind::Mod | ContentKind::DataPack => "mod",
        ContentKind::ResourcePack => "resourcepack",
        ContentKind::Shader => "shader",
    };
    Ok(all
        .iter()
        .filter(|c| c["project_type"] == project_type && c["header"] != "resolutions")
        .filter_map(|c| c["name"].as_str())
        .map(|name| Category {
            id: name.to_string(),
            name: name.replace('-', " "),
        })
        .collect())
}

#[derive(Deserialize)]
struct Version {
    id: String,
    project_id: String,
    version_type: String,
    game_versions: Vec<String>,
    loaders: Vec<String>,
    files: Vec<File>,
    #[serde(default)]
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct File {
    url: String,
    filename: String,
    primary: bool,
    size: u64,
    hashes: Hashes,
}

#[derive(Deserialize)]
struct Hashes {
    sha1: String,
}

#[derive(Deserialize)]
struct Dependency {
    project_id: Option<String>,
    dependency_type: String,
}

impl Version {
    fn into_file(self) -> Option<FileInfo> {
        let index = self.files.iter().position(|f| f.primary).unwrap_or(0);
        let file = self.files.into_iter().nth(index)?;
        let required = self.dependencies.into_iter();
        Some(FileInfo {
            project_id: self.project_id,
            version_id: self.id,
            file_name: file.filename,
            url: file.url,
            sha1: Some(file.hashes.sha1),
            size: file.size,
            release: self.version_type == "release",
            game_versions: self.game_versions,
            loaders: self.loaders,
            requires: required
                .filter(|d| d.dependency_type == "required")
                .filter_map(|d| d.project_id)
                .collect(),
        })
    }
}

/// Files of a project for this Minecraft version, newest first. `project` is an ID or slug.
pub async fn files(
    http: &reqwest::Client,
    instance: &Instance,
    project: &str,
) -> Result<Vec<FileInfo>, AppError> {
    let request = http
        .get(endpoint(&["project", project, "version"])?)
        .query(&[("game_versions", json!([instance.mc_version]).to_string())]);
    let versions: Vec<Version> = get(request).await?;
    Ok(versions
        .into_iter()
        .filter_map(Version::into_file)
        .collect())
}

/// Title and icon of a project.
pub async fn project(
    http: &reqwest::Client,
    project_id: &str,
) -> Result<(String, Option<String>), AppError> {
    let value: Value = get(http.get(endpoint(&["project", project_id])?)).await?;
    Ok((
        value["title"].as_str().unwrap_or(project_id).to_string(),
        value["icon_url"].as_str().map(str::to_string),
    ))
}

/// For each known file hash, the newest compatible file of the same project.
pub async fn latest_for_hashes(
    http: &reqwest::Client,
    hashes: &[String],
    loaders: &[&str],
    mc_version: &str,
) -> Result<HashMap<String, FileInfo>, AppError> {
    let mut body = json!({
        "hashes": hashes,
        "algorithm": "sha1",
        "game_versions": [mc_version],
    });
    if !loaders.is_empty() {
        body["loaders"] = json!(loaders);
    }
    let request = http
        .post(endpoint(&["version_files", "update"])?)
        .json(&body);
    let found: HashMap<String, Version> = get(request).await?;
    Ok(found
        .into_iter()
        .filter_map(|(hash, version)| Some((hash, version.into_file()?)))
        .collect())
}

/// Where Modrinth serves a file, found by its SHA-1.
#[derive(Debug, Clone)]
pub struct Hosted {
    pub url: String,
    pub sha512: String,
    pub size: u64,
}

/// The files Modrinth knows among these SHA-1 hashes.
pub async fn hosted_files(
    http: &reqwest::Client,
    hashes: &[String],
) -> Result<HashMap<String, Hosted>, AppError> {
    let body = json!({ "hashes": hashes, "algorithm": "sha1" });
    let request = http.post(endpoint(&["version_files"])?).json(&body);
    let found: HashMap<String, Value> = get(request).await?;
    Ok(found
        .into_iter()
        .filter_map(|(hash, version)| {
            let files = version["files"].as_array()?;
            let file = files
                .iter()
                .find(|f| f["hashes"]["sha1"] == hash.as_str())?;
            let hosted = Hosted {
                url: file["url"].as_str()?.to_string(),
                sha512: file["hashes"]["sha512"].as_str()?.to_string(),
                size: file["size"].as_u64()?,
            };
            Some((hash, hosted))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::super::Sort;
    use super::*;
    use crate::instance::{options::Options, Kind, Loader, LoaderKind};

    fn fabric_instance() -> Instance {
        Instance {
            id: String::new(),
            name: "test".into(),
            kind: Kind::Java,
            mc_version: "1.21.4".into(),
            loader: Loader {
                kind: LoaderKind::Fabric,
                version: None,
            },
            created_at: String::new(),
            last_played: None,
            playtime_secs: 0,
            options: Options::default(),
        }
    }

    fn filters() -> Filters {
        Filters {
            query: String::new(),
            categories: Vec::new(),
            sort: Sort::Downloads,
            compatible_only: true,
            mc_version: None,
            loader: None,
            offset: 0,
        }
    }

    fn built(kind: ContentKind, filters: &Filters) -> Result<String, AppError> {
        facets(kind, &fabric_instance(), filters)
    }

    #[test]
    fn compatible_uses_the_instance() {
        let f = Filters {
            mc_version: Some("1.20.1".into()),
            loader: Some("forge".into()),
            ..filters()
        };
        let text = built(ContentKind::Mod, &f).unwrap();
        assert_eq!(
            text,
            r#"[["versions:1.21.4"],["project_type:mod"],["categories:fabric"]]"#
        );
    }

    #[test]
    fn free_choice_and_any() {
        let f = Filters {
            compatible_only: false,
            mc_version: Some("1.20.1".into()),
            loader: Some("forge".into()),
            ..filters()
        };
        let text = built(ContentKind::Mod, &f).unwrap();
        assert_eq!(
            text,
            r#"[["versions:1.20.1"],["project_type:mod"],["categories:forge"]]"#
        );
        let any = Filters {
            compatible_only: false,
            ..filters()
        };
        assert_eq!(
            built(ContentKind::Mod, &any).unwrap(),
            r#"[["project_type:mod"]]"#
        );
    }

    #[test]
    fn every_category_is_its_own_group() {
        let f = Filters {
            categories: vec!["adventure".into(), "magic".into()],
            ..filters()
        };
        let text = built(ContentKind::Shader, &f).unwrap();
        assert!(text.ends_with(r#"["categories:adventure"],["categories:magic"]]"#));
    }

    #[test]
    fn too_many_or_odd_categories_are_rejected() {
        let many = Filters {
            categories: (0..=MAX_CATEGORIES).map(|n| format!("c{n}")).collect(),
            ..filters()
        };
        assert!(built(ContentKind::Mod, &many).is_err());
        let odd = Filters {
            categories: vec!["a\"],[\"b".into()],
            ..filters()
        };
        assert!(built(ContentKind::Mod, &odd).is_err());
    }

    #[test]
    fn sort_maps_to_modrinth_index() {
        assert_eq!(Sort::Relevance.index(), "relevance");
        assert_eq!(Sort::Downloads.index(), "downloads");
        assert_eq!(Sort::Follows.index(), "follows");
        assert_eq!(Sort::Newest.index(), "newest");
        assert_eq!(Sort::Updated.index(), "updated");
    }

    #[test]
    fn bad_loader_or_version_is_rejected() {
        let free = Filters {
            compatible_only: false,
            ..filters()
        };
        let loader = Filters {
            loader: Some("bukkit".into()),
            ..free
        };
        assert!(built(ContentKind::Mod, &loader).is_err());
        let version = Filters {
            compatible_only: false,
            mc_version: Some("1.20\"],[\"x".into()),
            ..filters()
        };
        assert!(built(ContentKind::Mod, &version).is_err());
    }
}
