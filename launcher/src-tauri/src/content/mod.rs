//! Downloadable content and the rule that decides what fits an instance.

pub mod curseforge;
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

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Modrinth,
    CurseForge,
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
    /// `None` if the author blocks downloads by third-party launchers.
    pub url: Option<String>,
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
    let version = file.game_versions.contains(&instance.mc_version);
    match kind {
        ContentKind::Mod => {
            let loaders = mod_loaders(instance);
            version && file.loaders.iter().any(|l| loaders.contains(&l.as_str()))
        }
        ContentKind::Shader => version || file.game_versions.is_empty(),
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
            url: None,
            sha1: None,
            size: 0,
            release: true,
            game_versions: vec![game_version.into()],
            loaders: vec![loader.into()],
            requires: Vec::new(),
        }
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
