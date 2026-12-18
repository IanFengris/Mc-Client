//! The only place that builds paths inside the data folder.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::app::APP_NAME;
use crate::error::AppError;

const BOOTSTRAP_FILE: &str = "bootstrap.json";
const ACCOUNTS_FILE: &str = "accounts.json";
const SETTINGS_FILE: &str = "settings.json";

/// Remembers where the user moved the data folder.
#[derive(Default, Serialize, Deserialize)]
struct Bootstrap {
    data_dir: Option<PathBuf>,
}

#[derive(Clone)]
pub struct Paths {
    default_root: PathBuf,
    custom_root: Option<PathBuf>,
}

impl Paths {
    /// Uses the operating system's app-data folder as the default.
    pub fn from_system() -> Result<Self, AppError> {
        let dirs = directories::ProjectDirs::from("", "", APP_NAME)
            .ok_or_else(|| AppError::Invalid("No home folder found for this user.".into()))?;
        Self::load(dirs.data_dir().to_path_buf())
    }

    /// Reads `bootstrap.json` from `default_root`, if there is one.
    pub fn load(default_root: PathBuf) -> Result<Self, AppError> {
        let bootstrap: Bootstrap = match fs::read(default_root.join(BOOTSTRAP_FILE)) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Bootstrap::default(),
            Err(error) => return Err(error.into()),
        };
        Ok(Self {
            default_root,
            custom_root: bootstrap.data_dir,
        })
    }

    pub fn root(&self) -> &Path {
        self.custom_root.as_deref().unwrap_or(&self.default_root)
    }

    pub fn custom_root(&self) -> Option<&Path> {
        self.custom_root.as_deref()
    }

    pub fn settings_file(&self) -> PathBuf {
        self.root().join(SETTINGS_FILE)
    }

    pub fn instances_dir(&self) -> PathBuf {
        self.root().join("instances")
    }

    /// Downloaded version lists.
    pub fn cache_dir(&self) -> PathBuf {
        self.root().join("cache")
    }

    /// Version JSONs and client jars.
    pub fn versions_dir(&self) -> PathBuf {
        self.root().join("meta").join("versions")
    }

    pub fn libraries_dir(&self) -> PathBuf {
        self.root().join("libraries")
    }

    pub fn assets_dir(&self) -> PathBuf {
        self.root().join("assets")
    }

    pub fn java_dir(&self) -> PathBuf {
        self.root().join("java")
    }

    /// The skin library: `skins.json` and one PNG per skin.
    pub fn skins_dir(&self) -> PathBuf {
        self.root().join("skins")
    }

    /// Downloaded Horizon builds and what Rust instances prepare from them.
    pub fn horizon_dir(&self) -> PathBuf {
        self.root().join("horizon")
    }

    pub fn accounts_file(&self) -> PathBuf {
        self.root().join(ACCOUNTS_FILE)
    }

    /// Moves the data folder. `None` goes back to the default. Existing files stay where they are.
    pub fn set_custom_root(&mut self, custom_root: Option<PathBuf>) -> Result<(), AppError> {
        if let Some(dir) = &custom_root {
            if !dir.is_absolute() {
                return Err(AppError::Invalid(
                    "The data folder must be a full path.".into(),
                ));
            }
            fs::create_dir_all(dir)?;
        }
        let bootstrap = Bootstrap {
            data_dir: custom_root.clone(),
        };
        write_json(&self.default_root.join(BOOTSTRAP_FILE), &bootstrap)?;
        self.custom_root = custom_root;
        Ok(())
    }
}

/// Joins a path that came from the internet and refuses anything that leaves `base`.
pub fn safe_join(base: &Path, relative: &str) -> Result<PathBuf, AppError> {
    let path = Path::new(relative);
    let plain = path
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    if relative.is_empty() || !plain {
        return Err(AppError::Invalid(format!("Unsafe file path: {relative}")));
    }
    Ok(base.join(path))
}

/// Writes through a temporary file so a crash can't leave a half-written file behind.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(value)?)?;
    fs::rename(&temporary, path)?;
    Ok(())
}
