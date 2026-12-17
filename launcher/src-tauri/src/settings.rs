//! Loads and saves `settings.json`.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::paths::{write_json, Paths};

const MIN_MEMORY_MB: u32 = 256;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

/// User settings. Missing fields get their default, so old files keep working.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: String,
    pub theme: Theme,
    pub accent: String,
    pub background_image: Option<PathBuf>,
    /// `bootstrap.json` is the source of truth for this; the copy in `settings.json` is ignored.
    pub data_dir: Option<PathBuf>,
    pub default_min_mem_mb: u32,
    pub default_max_mem_mb: u32,
    pub selected_instance: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".into(),
            theme: Theme::Dark,
            accent: "#7c5cff".into(),
            background_image: None,
            data_dir: None,
            default_min_mem_mb: 512,
            default_max_mem_mb: 4096,
            selected_instance: None,
        }
    }
}

/// Reads the settings. A damaged file is kept as `settings.json.bak` and defaults are used.
pub fn load(paths: &Paths) -> Result<Settings, AppError> {
    let file = paths.settings_file();
    let mut settings = match fs::read(&file) {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(settings) => settings,
            Err(_) => {
                fs::rename(&file, file.with_extension("json.bak"))?;
                Settings::default()
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Settings::default(),
        Err(error) => return Err(error.into()),
    };
    settings.data_dir = paths.custom_root().map(PathBuf::from);
    Ok(settings)
}

/// Validates and writes the settings, moving the data folder first if it changed.
pub fn save(paths: &mut Paths, settings: &Settings) -> Result<(), AppError> {
    if settings.default_min_mem_mb < MIN_MEMORY_MB {
        return Err(AppError::Invalid(format!(
            "Minimum memory must be at least {MIN_MEMORY_MB} MB."
        )));
    }
    if settings.default_max_mem_mb < settings.default_min_mem_mb {
        return Err(AppError::Invalid(
            "Maximum memory must not be smaller than minimum memory.".into(),
        ));
    }
    if settings.data_dir.as_deref() != paths.custom_root() {
        paths.set_custom_root(settings.data_dir.clone())?;
    }
    write_json(&paths.settings_file(), settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh data folder per test.
    fn temp_paths(name: &str) -> Paths {
        let dir = std::env::temp_dir().join(format!("mcclient-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Paths::load(dir).unwrap()
    }

    #[test]
    fn saved_settings_are_loaded_again() {
        let mut paths = temp_paths("roundtrip");
        let settings = Settings {
            language: "de".into(),
            theme: Theme::Light,
            ..Settings::default()
        };
        save(&mut paths, &settings).unwrap();
        assert_eq!(load(&paths).unwrap(), settings);
    }

    #[test]
    fn missing_fields_use_defaults_and_damaged_files_are_kept() {
        let paths = temp_paths("damaged");
        fs::create_dir_all(paths.root()).unwrap();

        fs::write(paths.settings_file(), r#"{"language":"de"}"#).unwrap();
        assert_eq!(load(&paths).unwrap().default_max_mem_mb, 4096);

        fs::write(paths.settings_file(), "not json").unwrap();
        assert_eq!(load(&paths).unwrap(), Settings::default());
        assert!(paths.settings_file().with_extension("json.bak").exists());
    }

    #[test]
    fn invalid_memory_is_rejected() {
        let mut paths = temp_paths("memory");
        let settings = Settings {
            default_max_mem_mb: 300,
            default_min_mem_mb: 512,
            ..Settings::default()
        };
        assert!(save(&mut paths, &settings).is_err());
    }

    #[test]
    fn data_folder_can_be_moved_and_reset() {
        let mut paths = temp_paths("move");
        let default_root = paths.root().to_path_buf();
        let target = default_root.join("elsewhere");
        let mut settings = Settings {
            data_dir: Some(target.clone()),
            ..Settings::default()
        };

        save(&mut paths, &settings).unwrap();
        assert_eq!(
            Paths::load(default_root.clone()).unwrap().root(),
            target.as_path()
        );

        settings.data_dir = None;
        save(&mut paths, &settings).unwrap();
        assert_eq!(paths.root(), default_root.as_path());
    }
}
