//! Downloadable content and the rule that decides what fits an instance.

pub mod install;
pub mod local;
pub mod modrinth;

use serde::{Deserialize, Serialize};

use crate::instance::{Instance, LoaderKind};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContentKind {
    Mod,
    ResourcePack,
    Shader,
    DataPack,
}

impl ContentKind {
    /// Folder inside the game directory. Data packs go into a world instead.
    pub fn folder(self) -> &'static str {
        match self {
            ContentKind::Mod => "mods",
            ContentKind::ResourcePack => "resourcepacks",
            ContentKind::Shader => "shaderpacks",
            ContentKind::DataPack => "datapacks",
        }
    }
}

/// One search result.
#[derive(Debug, Serialize)]
pub struct Hit {
    pub project_id: String,
    pub title: String,
    pub author: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub page_url: String,
    /// Whether it can run on the instance that was searched for. Facets match whole projects, so a
    /// hit can still have no fitting file (installing refuses it anyway).
    pub compatible: bool,
}

/// How search results are ordered (Modrinth's `index`).
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

impl Sort {
    /// The value Modrinth expects.
    pub fn index(self) -> &'static str {
        match self {
            Sort::Relevance => "relevance",
            Sort::Downloads => "downloads",
            Sort::Follows => "follows",
            Sort::Newest => "newest",
            Sort::Updated => "updated",
        }
    }
}

/// What the Browse page asks for.
#[derive(Debug, Deserialize)]
pub struct Filters {
    pub query: String,
    /// Every one must apply.
    #[serde(default)]
    pub categories: Vec<String>,
    pub sort: Sort,
    /// Use the instance's version and loader; `mc_version` and `loader` are then ignored.
    pub compatible_only: bool,
    pub mc_version: Option<String>,
    pub loader: Option<String>,
    pub offset: u32,
}

#[derive(Debug, Serialize)]
pub struct Category {
    pub id: String,
    pub name: String,
}

/// One downloadable file of a project.
#[derive(Debug, Clone)]
pub struct FileInfo {
    pub project_id: String,
    pub version_id: String,
    pub file_name: String,
    /// Direct download link.
    pub url: String,
    pub sha1: Option<String>,
    pub size: u64,
    pub release: bool,
    pub game_versions: Vec<String>,
    /// Lower case loader names.
    pub loaders: Vec<String>,
    /// Project IDs that must be installed too.
    pub requires: Vec<String>,
}

/// Loader names whose mods run on this instance.
pub fn mod_loaders(instance: &Instance) -> &'static [&'static str] {
    match instance.loader.kind {
        LoaderKind::Vanilla => &[],
        LoaderKind::Fabric => &["fabric"],
        // Quilt runs Fabric mods too.
        LoaderKind::Quilt => &["quilt", "fabric"],
        LoaderKind::Forge => &["forge"],
    }
}

/// Mods must match version and loader. Everything else only the version.
pub fn is_compatible(kind: ContentKind, file: &FileInfo, instance: &Instance) -> bool {
    fits(kind, &file.game_versions, &file.loaders, instance)
}

/// The rule behind `is_compatible`, for any list of versions and loaders.
pub fn fits(
    kind: ContentKind,
    versions: &[String],
    loaders: &[String],
    instance: &Instance,
) -> bool {
    let version = versions.contains(&instance.mc_version);
    match kind {
        ContentKind::Mod => {
            let ours = mod_loaders(instance);
            version && loaders.iter().any(|l| ours.contains(&l.as_str()))
        }
        ContentKind::Shader => version || versions.is_empty(),
        ContentKind::ResourcePack | ContentKind::DataPack => version,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{options::Options, Kind, Loader};

    fn instance(loader: LoaderKind) -> Instance {
        Instance {
            id: String::new(),
            name: "test".into(),
            kind: Kind::Java,
            mc_version: "1.21.11".into(),
            loader: Loader {
                kind: loader,
                version: None,
            },
            created_at: String::new(),
            last_played: None,
            playtime_secs: 0,
            options: Options::default(),
        }
    }

    fn file(game_version: &str, loader: &str) -> FileInfo {
        FileInfo {
            project_id: "p".into(),
            version_id: "v".into(),
            file_name: "f.jar".into(),
            url: String::new(),
            sha1: None,
            size: 0,
            release: true,
            game_versions: vec![game_version.into()],
            loaders: vec![loader.into()],
            requires: Vec::new(),
        }
    }

    #[test]
    fn shaders_and_data_packs_only_need_the_version() {
        let (matching, other) = (["1.21.11".to_string()], ["1.20.1".to_string()]);
        let inst = instance(LoaderKind::Fabric);
        assert!(fits(ContentKind::Shader, &matching, &[], &inst));
        assert!(fits(ContentKind::Shader, &[], &[], &inst));
        assert!(!fits(ContentKind::Shader, &other, &[], &inst));
        assert!(fits(ContentKind::DataPack, &matching, &[], &inst));
        assert!(!fits(ContentKind::DataPack, &[], &[], &inst));
    }

    #[test]
    fn mods_must_match_version_and_loader() {
        let check = |f: FileInfo, loader| is_compatible(ContentKind::Mod, &f, &instance(loader));
        assert!(check(file("1.21.11", "fabric"), LoaderKind::Fabric));
        assert!(!check(file("26.3", "fabric"), LoaderKind::Fabric));
        assert!(!check(file("1.21.11", "forge"), LoaderKind::Fabric));
        assert!(check(file("1.21.11", "fabric"), LoaderKind::Quilt));
        assert!(!check(file("1.21.11", "fabric"), LoaderKind::Vanilla));
    }
}
