//! The version JSON that describes how to run one version.

use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use super::rules::Rule;
use crate::error::AppError;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct VersionJson {
    pub id: String,
    pub inherits_from: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub main_class: Option<String>,
    pub arguments: Option<Arguments>,
    /// Used before Minecraft 1.13 instead of `arguments`.
    pub minecraft_arguments: Option<String>,
    pub libraries: Vec<Library>,
    pub downloads: Option<Downloads>,
    pub asset_index: Option<AssetIndex>,
    pub java_version: Option<JavaVersion>,
    pub logging: Option<Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Arguments {
    /// Strings, or objects with `rules` and `value`.
    pub game: Vec<Value>,
    pub jvm: Vec<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Library {
    pub name: String,
    /// Maven repository, used when there is no `downloads` block.
    pub url: Option<String>,
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// Old natives: operating system to classifier name.
    pub natives: Option<std::collections::HashMap<String, String>>,
    /// Old Forge: `false` marks server-only libraries.
    pub clientreq: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub classifiers: std::collections::HashMap<String, Artifact>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Artifact {
    pub path: Option<String>,
    pub url: String,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Downloads {
    pub client: Artifact,
    pub server: Option<Artifact>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetIndex {
    pub id: String,
    pub url: String,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JavaVersion {
    pub component: String,
}

impl VersionJson {
    /// Fills this loader version with everything it inherits from the Minecraft version.
    pub fn merge_onto(mut self, parent: VersionJson) -> VersionJson {
        // The loader's libraries come first, so they win when both list the same one.
        self.libraries.extend(parent.libraries);
        let arguments = match (parent.arguments, self.arguments.take()) {
            (Some(mut base), Some(extra)) => {
                base.game.extend(extra.game);
                base.jvm.extend(extra.jvm);
                Some(base)
            }
            (base, extra) => extra.or(base),
        };
        VersionJson {
            id: self.id,
            inherits_from: None,
            kind: self.kind.or(parent.kind),
            main_class: self.main_class.or(parent.main_class),
            arguments,
            minecraft_arguments: self.minecraft_arguments.or(parent.minecraft_arguments),
            libraries: self.libraries,
            downloads: self.downloads.or(parent.downloads),
            asset_index: self.asset_index.or(parent.asset_index),
            java_version: self.java_version.or(parent.java_version),
            logging: self.logging.or(parent.logging),
        }
    }
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, AppError> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

/// `group:artifact:version[:classifier][@extension]` as a path inside a Maven repository.
pub fn maven_path(name: &str) -> Result<String, AppError> {
    let (name, extension) = name.split_once('@').unwrap_or((name, "jar"));
    let parts: Vec<&str> = name.split(':').collect();
    let [group, artifact, version, classifier @ ..] = parts.as_slice() else {
        return Err(AppError::Invalid(format!("Invalid library name: {name}")));
    };
    let classifier: String = classifier.iter().map(|part| format!("-{part}")).collect();
    Ok(format!(
        "{}/{artifact}/{version}/{artifact}-{version}{classifier}.{extension}",
        group.replace('.', "/")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maven_names_become_paths() {
        assert_eq!(
            maven_path("net.fabricmc:intermediary:1.21.4").unwrap(),
            "net/fabricmc/intermediary/1.21.4/intermediary-1.21.4.jar"
        );
        assert_eq!(
            maven_path("de.oceanlabs.mcp:mcp_config:1.20.1:mappings@txt").unwrap(),
            "de/oceanlabs/mcp/mcp_config/1.20.1/mcp_config-1.20.1-mappings.txt"
        );
        assert!(maven_path("broken").is_err());
    }

    #[test]
    fn a_loader_version_extends_its_parent() {
        let parent: VersionJson = serde_json::from_str(
            r#"{"id":"1.21.4","type":"release","mainClass":"Vanilla",
                "arguments":{"game":["--a"],"jvm":["-x"]},"libraries":[{"name":"a:b:1"}]}"#,
        )
        .unwrap();
        let child: VersionJson = serde_json::from_str(
            r#"{"id":"fabric","inheritsFrom":"1.21.4","mainClass":"Knot",
                "arguments":{"jvm":["-y"]},"libraries":[{"name":"c:d:1"}]}"#,
        )
        .unwrap();
        let merged = child.merge_onto(parent);
        assert_eq!(merged.main_class.as_deref(), Some("Knot"));
        assert_eq!(merged.kind.as_deref(), Some("release"));
        assert_eq!(merged.libraries[0].name, "c:d:1");
        let arguments = merged.arguments.unwrap();
        assert_eq!((arguments.game.len(), arguments.jvm.len()), (1, 2));
    }
}
