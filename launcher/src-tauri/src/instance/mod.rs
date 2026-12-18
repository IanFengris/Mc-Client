//! Instances: independent Minecraft installations.

pub mod export;
pub mod import;
pub mod options;

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use self::options::Options;
use crate::error::AppError;
use crate::paths::{write_json, Paths};

const FILE: &str = "instance.json";
const MAX_NAME_LENGTH: usize = 64;
/// Horizon, the Rust rewrite, only supports this version.
const RUST_VERSION: &str = "26.3";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Java,
    Rust,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoaderKind {
    Vanilla,
    Fabric,
    Quilt,
    Forge,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Loader {
    #[serde(rename = "type")]
    pub kind: LoaderKind,
    /// `None` only for vanilla.
    pub version: Option<String>,
}

/// What the user chooses when creating or editing an instance.
#[derive(Debug, Clone, Deserialize)]
pub struct Setup {
    pub name: String,
    pub kind: Kind,
    pub mc_version: String,
    pub loader: Loader,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub mc_version: String,
    pub loader: Loader,
    pub created_at: String,
    #[serde(default)]
    pub last_played: Option<String>,
    #[serde(default)]
    pub playtime_secs: u64,
    #[serde(default)]
    pub options: Options,
}

impl Instance {
    fn apply(&mut self, setup: Setup) -> Result<(), AppError> {
        let name = setup.name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
            return Err(AppError::Invalid(format!(
                "The name must have 1 to {MAX_NAME_LENGTH} characters."
            )));
        }
        self.name = name.to_string();
        if self.kind == Kind::Rust {
            self.mc_version = RUST_VERSION.into();
            self.loader = Loader {
                kind: LoaderKind::Vanilla,
                version: None,
            };
            return Ok(());
        }
        if setup.mc_version.is_empty() {
            return Err(AppError::Invalid("Choose a Minecraft version.".into()));
        }
        let mut loader = setup.loader;
        if loader.kind == LoaderKind::Vanilla {
            loader.version = None;
        } else if loader.version.as_deref().unwrap_or("").is_empty() {
            return Err(AppError::Invalid("Choose a loader version.".into()));
        }
        self.mc_version = setup.mc_version;
        self.loader = loader;
        Ok(())
    }
}

/// The id comes from the UI and becomes a folder name, so it must be a UUID.
pub fn dir(paths: &Paths, id: &str) -> Result<PathBuf, AppError> {
    uuid::Uuid::try_parse(id).map_err(|_| AppError::Invalid("Invalid instance ID.".into()))?;
    Ok(paths.instances_dir().join(id))
}

pub fn get(paths: &Paths, id: &str) -> Result<Instance, AppError> {
    let bytes = fs::read(dir(paths, id)?.join(FILE))?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// Sorted by name. Folders with a missing or damaged `instance.json` are skipped, not deleted.
pub fn list(paths: &Paths) -> Result<Vec<Instance>, AppError> {
    let entries = match fs::read_dir(paths.instances_dir()) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut instances: Vec<Instance> = entries
        .filter_map(|entry| fs::read(entry.ok()?.path().join(FILE)).ok())
        .filter_map(|bytes| serde_json::from_slice(&bytes).ok())
        .collect();
    instances.sort_by_key(|instance| instance.name.to_lowercase());
    Ok(instances)
}

pub fn save(paths: &Paths, instance: &Instance) -> Result<(), AppError> {
    write_json(&dir(paths, &instance.id)?.join(FILE), instance)
}

/// A new instance that exists only in memory until it is saved.
fn build(setup: Setup) -> Result<Instance, AppError> {
    let mut instance = Instance {
        id: uuid::Uuid::new_v4().to_string(),
        name: String::new(),
        kind: setup.kind,
        mc_version: String::new(),
        loader: setup.loader.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        last_played: None,
        playtime_secs: 0,
        options: Options::default(),
    };
    instance.apply(setup)?;
    Ok(instance)
}

pub fn create(paths: &Paths, setup: Setup) -> Result<Instance, AppError> {
    let instance = build(setup)?;
    fs::create_dir_all(dir(paths, &instance.id)?.join("minecraft"))?;
    save(paths, &instance)?;
    Ok(instance)
}

/// Changes name, version and loader. The kind of an instance never changes.
pub fn update(paths: &Paths, id: &str, setup: Setup) -> Result<Instance, AppError> {
    let mut instance = get(paths, id)?;
    instance.apply(setup)?;
    save(paths, &instance)?;
    Ok(instance)
}

pub fn duplicate(paths: &Paths, id: &str, name: String) -> Result<Instance, AppError> {
    let mut instance = get(paths, id)?;
    instance.apply(Setup {
        name,
        kind: instance.kind,
        mc_version: instance.mc_version.clone(),
        loader: instance.loader.clone(),
    })?;
    let source = dir(paths, id)?;
    instance.id = uuid::Uuid::new_v4().to_string();
    instance.created_at = chrono::Utc::now().to_rfc3339();
    instance.last_played = None;
    instance.playtime_secs = 0;
    copy_dir(&source, &dir(paths, &instance.id)?)?;
    save(paths, &instance)?;
    Ok(instance)
}

pub fn delete(paths: &Paths, id: &str) -> Result<(), AppError> {
    let folder = dir(paths, id)?;
    trash::delete(&folder).map_err(|error| {
        AppError::Invalid(format!("Could not move the instance to the trash: {error}"))
    })
}

/// Links are skipped, so a copy can never follow one out of the instance.
fn copy_dir(from: &Path, to: &Path) -> Result<(), AppError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(name: &str, loader: LoaderKind, version: Option<&str>) -> Setup {
        Setup {
            name: name.into(),
            kind: Kind::Java,
            mc_version: "1.21.4".into(),
            loader: Loader {
                kind: loader,
                version: version.map(str::to_string),
            },
        }
    }

    fn temp_paths(name: &str) -> Paths {
        let folder = std::env::temp_dir().join(format!("mcclient-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        Paths::load(folder).unwrap()
    }

    #[test]
    fn instances_can_be_created_changed_and_copied() {
        let paths = temp_paths("instances");
        let first = create(&paths, setup("Beta", LoaderKind::Vanilla, Some("x"))).unwrap();
        assert_eq!(first.loader.version, None);

        let world = dir(&paths, &first.id).unwrap().join("minecraft/world.dat");
        fs::write(&world, "data").unwrap();
        let copy = duplicate(&paths, &first.id, "Alpha".into()).unwrap();
        assert!(dir(&paths, &copy.id)
            .unwrap()
            .join("minecraft/world.dat")
            .exists());

        let changed = setup("Gamma", LoaderKind::Fabric, Some("0.16.10"));
        update(&paths, &first.id, changed).unwrap();
        let names: Vec<_> = list(&paths).unwrap().into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["Alpha", "Gamma"]);
    }

    #[test]
    fn bad_input_is_rejected() {
        let paths = temp_paths("bad-instances");
        assert!(create(&paths, setup("  ", LoaderKind::Vanilla, None)).is_err());
        assert!(create(&paths, setup("No build", LoaderKind::Forge, None)).is_err());
        assert!(dir(&paths, "../..").is_err());
    }

    #[test]
    fn rust_instances_are_pinned_to_horizons_version() {
        let paths = temp_paths("rust-instance");
        let mut wanted = setup("Rust", LoaderKind::Fabric, Some("1"));
        wanted.kind = Kind::Rust;
        let instance = create(&paths, wanted).unwrap();
        assert_eq!(instance.mc_version, RUST_VERSION);
        assert_eq!(instance.loader.kind, LoaderKind::Vanilla);
    }
}
