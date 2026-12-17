//! Builds of the supported mod loaders for one Minecraft version.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::http;
use crate::instance::LoaderKind;

const FABRIC_URL: &str = "https://meta.fabricmc.net/v2/versions/loader";
const QUILT_URL: &str = "https://meta.quiltmc.org/v3/versions/loader";
const FORGE_MAVEN_URL: &str =
    "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";
const FORGE_PROMOTIONS_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

#[derive(Debug, PartialEq, Serialize)]
pub struct LoaderVersion {
    /// The id the loader's servers use.
    pub id: String,
    /// What the user sees.
    pub label: String,
    pub recommended: bool,
}

/// Newest first. An empty list means the loader does not support this version.
pub async fn versions(
    client: &reqwest::Client,
    cache_dir: &Path,
    loader: LoaderKind,
    mc_version: &str,
) -> Result<Vec<LoaderVersion>, AppError> {
    // The version goes into a URL, so only plain version characters are accepted.
    let plain = |c: char| c.is_ascii_alphanumeric() || "._- ".contains(c);
    if !mc_version.chars().all(plain) {
        return Err(AppError::Invalid("Invalid Minecraft version.".into()));
    }
    let list = match loader {
        LoaderKind::Vanilla => Vec::new(),
        LoaderKind::Fabric | LoaderKind::Quilt => {
            let base = if loader == LoaderKind::Fabric {
                FABRIC_URL
            } else {
                QUILT_URL
            };
            // Both answer 400 or 404 for Minecraft versions they don't know.
            match http::get_cached(client, cache_dir, &format!("{base}/{mc_version}")).await {
                Ok(text) => {
                    let mut list = parse_fabric_like(&text)?;
                    // Quilt's list is in no useful order. Fabric's is already newest first.
                    if loader == LoaderKind::Quilt {
                        sort_newest_first(&mut list);
                    }
                    list
                }
                Err(AppError::Network(error)) if error.status().is_some() => Vec::new(),
                Err(error) => return Err(error),
            }
        }
        LoaderKind::Forge => {
            if !forge_supports(mc_version) {
                return Ok(Vec::new());
            }
            let maven = http::get_cached(client, cache_dir, FORGE_MAVEN_URL).await?;
            let promotions = http::get_cached(client, cache_dir, FORGE_PROMOTIONS_URL).await?;
            parse_forge(&maven, &promotions, mc_version)?
        }
    };
    Ok(list)
}

/// Where Fabric and Quilt publish the version JSON for one build.
pub fn profile_url(loader: LoaderKind, mc_version: &str, build: &str) -> Result<String, AppError> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "._-+ ".contains(c);
    if build.is_empty() || !mc_version.chars().chain(build.chars()).all(plain) {
        return Err(AppError::Invalid("Invalid loader version.".into()));
    }
    let base = if loader == LoaderKind::Fabric {
        FABRIC_URL
    } else {
        QUILT_URL
    };
    Ok(format!("{base}/{mc_version}/{build}/profile/json"))
}

fn parse_fabric_like(text: &str) -> Result<Vec<LoaderVersion>, AppError> {
    #[derive(Deserialize)]
    struct Entry {
        loader: Loader,
    }
    #[derive(Deserialize)]
    struct Loader {
        version: String,
        /// Only Fabric sends this. For Quilt, pre-releases have a `-` in the name.
        stable: Option<bool>,
    }
    let entries: Vec<Entry> = serde_json::from_str(text)?;
    Ok(entries
        .into_iter()
        .map(|entry| {
            let stable = entry
                .loader
                .stable
                .unwrap_or_else(|| !entry.loader.version.contains('-'));
            LoaderVersion {
                id: entry.loader.version.clone(),
                label: entry.loader.version,
                recommended: stable,
            }
        })
        .collect())
}

/// Orders `1.2.3` and `1.2.3-beta.4` style versions; a release beats its betas.
fn sort_newest_first(list: &mut [LoaderVersion]) {
    let numbers = |text: &str| -> Vec<u32> {
        text.split('.')
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    list.sort_by_cached_key(|version| {
        let (release, beta) = match version.id.split_once('-') {
            Some((release, beta)) => (release, Some(numbers(beta))),
            None => (version.id.as_str(), None),
        };
        std::cmp::Reverse((numbers(release), beta.is_none(), beta))
    });
}

/// The launcher supports Forge from Minecraft 1.7.10 on.
fn forge_supports(mc_version: &str) -> bool {
    let mut parts = mc_version.split('.').map(|part| part.parse().unwrap_or(0));
    let version: (u32, u32, u32) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    version >= (1, 7, 10)
}

fn parse_forge(
    maven: &str,
    promotions: &str,
    mc_version: &str,
) -> Result<Vec<LoaderVersion>, AppError> {
    let promotions: serde_json::Value = serde_json::from_str(promotions)?;
    let promoted = promotions["promos"][format!("{mc_version}-recommended")]
        .as_str()
        .or_else(|| promotions["promos"][format!("{mc_version}-latest")].as_str());
    let prefix = format!("{mc_version}-");

    let mut list: Vec<LoaderVersion> = maven
        .split("<version>")
        .skip(1)
        .filter_map(|part| part.split_once("</version>"))
        .filter_map(|(id, _)| {
            let rest = id.strip_prefix(&prefix)?;
            // Some old builds repeat the Minecraft version at the end.
            let label = rest.strip_suffix(&format!("-{mc_version}")).unwrap_or(rest);
            Some(LoaderVersion {
                id: id.to_string(),
                label: label.to_string(),
                recommended: Some(label) == promoted,
            })
        })
        .collect();
    // The file is not reliably ordered, so sort by the build numbers.
    let numbers = |label: &str| -> Vec<u32> {
        label
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    list.sort_by_key(|version| std::cmp::Reverse(numbers(&version.label)));
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forge_builds_are_filtered_sorted_and_marked() {
        let maven = "<v><version>1.7.10-10.13.4.1614-1.7.10</version>\
            <version>1.20.1-47.2.0</version><version>1.20.1-47.10.0</version>\
            <version>1.20.10-1.0.0</version></v>";
        let promotions = r#"{"promos":{"1.20.1-recommended":"47.2.0"}}"#;

        let list = parse_forge(maven, promotions, "1.20.1").unwrap();
        let labels: Vec<_> = list.iter().map(|v| v.label.as_str()).collect();
        assert_eq!(labels, ["47.10.0", "47.2.0"]);
        assert!(list[1].recommended && !list[0].recommended);

        let old = parse_forge(maven, promotions, "1.7.10").unwrap();
        assert_eq!(old[0].label, "10.13.4.1614");
        assert_eq!(old[0].id, "1.7.10-10.13.4.1614-1.7.10");
    }

    #[test]
    fn forge_starts_at_1_7_10() {
        assert!(forge_supports("1.7.10"));
        assert!(forge_supports("26.1"));
        assert!(!forge_supports("1.7.2"));
        assert!(!forge_supports("b1.7.3"));
    }

    #[test]
    fn quilt_builds_are_sorted_by_number() {
        let ids = [
            "0.20.0-beta.9",
            "0.9.0",
            "0.20.0",
            "0.29.2-beta.5",
            "0.20.0-beta.10",
        ];
        let mut list: Vec<_> = ids
            .iter()
            .map(|id| LoaderVersion {
                id: id.to_string(),
                label: id.to_string(),
                recommended: false,
            })
            .collect();
        sort_newest_first(&mut list);
        let sorted: Vec<_> = list.iter().map(|v| v.id.as_str()).collect();
        assert_eq!(
            sorted,
            [
                "0.29.2-beta.5",
                "0.20.0",
                "0.20.0-beta.10",
                "0.20.0-beta.9",
                "0.9.0"
            ]
        );
    }

    #[test]
    fn quilt_prereleases_are_not_recommended() {
        let text = r#"[{"loader":{"version":"0.29.0-beta.1"}},{"loader":{"version":"0.28.0"}}]"#;
        let list = parse_fabric_like(text).unwrap();
        assert!(!list[0].recommended && list[1].recommended);
    }
}
