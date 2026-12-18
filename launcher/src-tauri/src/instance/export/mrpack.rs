//! The Modrinth pack format.

use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sha1::{Digest, Sha1};

use super::{add_files, add_text, write_archive};
use crate::content::modrinth::Hosted;
use crate::error::AppError;
use crate::instance::import::mrpack::{allowed, INDEX};
use crate::instance::{Instance, LoaderKind};

/// Only downloadable content is looked up; configs and worlds are never on Modrinth.
const LOOKUP_FOLDERS: [&str; 3] = ["mods/", "resourcepacks/", "shaderpacks/"];

/// The SHA-1 of every file that Modrinth could know, by relative path.
pub fn hashes(files: &[(String, PathBuf)]) -> Result<HashMap<String, String>, AppError> {
    let mut hashes = HashMap::new();
    for (name, path) in files {
        if LOOKUP_FOLDERS.iter().any(|f| name.starts_with(f)) {
            let mut hash = Sha1::new();
            io::copy(&mut File::open(path)?, &mut hash)?;
            hashes.insert(name.clone(), hex::encode(hash.finalize()));
        }
    }
    Ok(hashes)
}

/// Packs name the loader build only, without the Minecraft version around it.
fn dependencies(instance: &Instance) -> Value {
    let mc = &instance.mc_version;
    let mut dependencies = json!({ "minecraft": mc });
    let version = instance.loader.version.clone().unwrap_or_default();
    let (name, version) = match instance.loader.kind {
        LoaderKind::Vanilla => return dependencies,
        LoaderKind::Fabric => ("fabric-loader", version),
        LoaderKind::Quilt => ("quilt-loader", version),
        LoaderKind::Forge => {
            let build = version.strip_prefix(&format!("{mc}-")).unwrap_or(&version);
            let build = build.strip_suffix(&format!("-{mc}")).unwrap_or(build);
            ("forge", build.to_string())
        }
    };
    dependencies[name] = json!(version);
    dependencies
}

/// Files with a known download are listed in the index, all others are packed as overrides.
pub fn write_mrpack(
    instance: &Instance,
    version_id: &str,
    files: Vec<(String, PathBuf)>,
    hashes: &HashMap<String, String>,
    hosted: &HashMap<String, Hosted>,
    target: &Path,
) -> Result<(), AppError> {
    let mut listed = Vec::new();
    let mut overrides = Vec::new();
    for (name, path) in files {
        let found = hashes
            .get(&name)
            .and_then(|sha1| Some((sha1, hosted.get(sha1)?)))
            // Never write an address that importing would refuse.
            .filter(|(_, file)| allowed(&file.url));
        match found {
            Some((sha1, file)) => listed.push(json!({
                "path": name,
                "hashes": { "sha1": sha1, "sha512": file.sha512 },
                "env": { "client": "required", "server": "optional" },
                "downloads": [file.url],
                "fileSize": file.size,
            })),
            None => overrides.push((name, path)),
        }
    }
    let index = serde_json::to_vec_pretty(&json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": version_id,
        "name": instance.name,
        "files": listed,
        "dependencies": dependencies(instance),
    }))?;
    write_archive(target, |zip| {
        add_text(zip, INDEX, &index)?;
        add_files(zip, "overrides/", &overrides)
    })
}
