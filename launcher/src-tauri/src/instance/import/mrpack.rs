//! Modrinth packs: `modrinth.index.json` plus `overrides/` and `client-overrides/`.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{loader_from, Archive, Plan, Remote};
use crate::error::AppError;

pub const INDEX: &str = "modrinth.index.json";
/// The hosts the mrpack format allows downloads from.
pub const ALLOWED_HOSTS: [&str; 4] = [
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "gitlab.com",
];
const MAX_FILES: usize = 10_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Index {
    format_version: u32,
    #[serde(default)]
    name: String,
    files: Vec<File>,
    dependencies: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    path: String,
    hashes: Hashes,
    downloads: Vec<String>,
    file_size: u64,
    #[serde(default)]
    env: Option<Env>,
}

#[derive(Deserialize)]
struct Hashes {
    sha1: String,
}

#[derive(Deserialize)]
struct Env {
    #[serde(default)]
    client: String,
}

/// Whether a modpack may download from this address.
pub fn allowed(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|url| {
        url.scheme() == "https"
            && url
                .host_str()
                .is_some_and(|host| ALLOWED_HOSTS.contains(&host))
    })
}

/// Redirects may also end on GitHub's file hosts.
pub fn redirect_allowed(url: &reqwest::Url) -> bool {
    let github_files = url
        .host_str()
        .is_some_and(|host| host.ends_with(".githubusercontent.com"));
    allowed(url.as_str()) || (url.scheme() == "https" && github_files)
}

fn remote(file: File) -> Result<Remote, AppError> {
    let url = file.downloads.into_iter().find(|url| allowed(url));
    let url = url.ok_or_else(|| {
        AppError::Invalid(format!(
            "{} would be downloaded from a site that modpacks may not use. The pack was not imported.",
            file.path
        ))
    })?;
    Ok(Remote {
        path: file.path,
        url,
        sha1: Some(file.hashes.sha1),
        size: Some(file.file_size),
    })
}

fn for_client(file: &File) -> bool {
    file.env.as_ref().map_or("", |env| &env.client) != "unsupported"
}

pub fn plan(archive: &mut Archive) -> Result<Plan, AppError> {
    let index: Index = serde_json::from_str(&archive.read_text(INDEX)?)?;
    if index.format_version != 1 || index.files.len() > MAX_FILES {
        return Err(AppError::Invalid(
            "This version of the mrpack format is not supported.".into(),
        ));
    }
    let mut dependencies = index.dependencies;
    let mc_version = dependencies.remove("minecraft").unwrap_or_default();
    let loader = loader_from(dependencies.into_iter().map(|(name, version)| {
        let id = match name.as_str() {
            "fabric-loader" => "fabric",
            "quilt-loader" => "quilt",
            other => other,
        };
        (id.to_string(), version)
    }))?;
    let downloads = index.files.into_iter().filter(for_client).map(remote);
    Ok(Plan {
        name: index.name,
        mc_version,
        loader,
        downloads: downloads.collect::<Result<_, _>>()?,
        restrict_hosts: true,
        folders: vec!["overrides/".into(), "client-overrides/".into()],
        ..Plan::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_and_allowed_hosts_are_downloaded() {
        assert!(allowed("https://cdn.modrinth.com/data/a.jar"));
        assert!(!allowed("http://cdn.modrinth.com/data/a.jar"));
        assert!(!allowed("https://cdn.modrinth.com.evil.org/a.jar"));
        assert!(!allowed("https://cdn.modrinth.com@evil.org/a.jar"));
        assert!(!allowed("file:///etc/passwd"));
        let redirect = |url: &str| redirect_allowed(&reqwest::Url::parse(url).unwrap());
        assert!(redirect("https://objects.githubusercontent.com/a.jar"));
        assert!(!redirect("https://evilgithubusercontent.com/a.jar"));
        assert!(!redirect("http://objects.githubusercontent.com/a.jar"));
        assert!(!redirect("https://evil.org/a.jar"));
    }
}
