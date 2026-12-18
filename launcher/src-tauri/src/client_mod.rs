//! The in-game client mod: one jar per Minecraft version, shipped with the launcher.
//! The loader is told to load it from there, so the instance's `mods` folder stays untouched.

use std::path::{Path, PathBuf};

use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};

use crate::error::AppError;
use crate::instance::LoaderKind;
use crate::paths::{safe_join, write_json};
use crate::settings::Settings;

/// The palettes of the launcher UI, so the game menu matches it.
const PALETTES_JSON: &str = include_str!("../../src/styles/palettes.json");
/// Where the mod looks for its colours, inside the game folder.
const THEME_FILE: &str = "config/mcclient-theme.json";
/// The mod's colour names and the palette entry each one comes from (always the dark look).
const THEME_COLORS: [(&str, &str); 8] = [
    ("background", "deep"),
    ("surface", "surface"),
    ("card", "surface-2"),
    ("card-hover", "card"),
    ("text", "text"),
    ("muted", "muted"),
    ("accent", "accent"),
    ("hi", "hi"),
];

/// Where the jars are, both in an installed app and in `tauri dev`.
pub fn dir(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .resolve("resources/client-mod", BaseDirectory::Resource)
        .ok()
}

/// The jar for this Minecraft version, if one was built for it.
pub fn jar_for(dir: &Path, mc_version: &str) -> Option<PathBuf> {
    let jar = safe_join(dir, &format!("mcclient-{mc_version}.jar")).ok()?;
    jar.is_file().then_some(jar)
}

/// The Java argument that loads the mod. Only Fabric and Quilt can load it.
pub fn jvm_arg(dir: &Path, mc_version: &str, loader: LoaderKind) -> Option<String> {
    let property = match loader {
        LoaderKind::Fabric => "fabric.addMods",
        LoaderKind::Quilt => "loader.addMods",
        LoaderKind::Vanilla | LoaderKind::Forge => return None,
    };
    let jar = jar_for(dir, mc_version)?;
    Some(format!("-D{property}={}", jar.display()))
}

/// Writes the colours of the chosen palette and accent for the mod's screens.
pub fn write_theme(game_dir: &Path, settings: &Settings) -> Result<(), AppError> {
    let palettes: serde_json::Value = serde_json::from_str(PALETTES_JSON)?;
    let palette = &palettes[&settings.style];
    let mut colors: serde_json::Map<String, serde_json::Value> = THEME_COLORS
        .iter()
        .map(|(name, key)| (name.to_string(), palette[key].clone()))
        .collect();
    if let Some(accent) = &settings.accent {
        colors.insert("accent".into(), accent.clone().into());
    }
    let theme = serde_json::json!({ "style": settings.style, "colors": colors });
    write_json(&game_dir.join(THEME_FILE), &theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_the_matching_jar_on_fabric_and_quilt_only() {
        let dir = std::env::temp_dir().join(format!("mcclient-mod-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mcclient-1.21.4.jar"), b"jar").unwrap();

        let fabric = jvm_arg(&dir, "1.21.4", LoaderKind::Fabric).unwrap();
        assert!(fabric.starts_with("-Dfabric.addMods=") && fabric.ends_with("mcclient-1.21.4.jar"));
        let quilt = jvm_arg(&dir, "1.21.4", LoaderKind::Quilt).unwrap();
        assert!(quilt.starts_with("-Dloader.addMods="));
        assert_eq!(jvm_arg(&dir, "1.21.4", LoaderKind::Forge), None);
        assert_eq!(jvm_arg(&dir, "1.20.1", LoaderKind::Fabric), None);
        assert_eq!(jar_for(&dir, "../1.21.4"), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn theme_file_follows_the_palette_and_a_custom_accent() {
        let dir = std::env::temp_dir().join(format!("mcclient-theme-{}", uuid::Uuid::new_v4()));
        let mut settings = Settings {
            style: "gold".into(),
            ..Settings::default()
        };
        let accent = |dir: &Path| {
            let text = std::fs::read_to_string(dir.join(THEME_FILE)).unwrap();
            let theme: serde_json::Value = serde_json::from_str(&text).unwrap();
            theme["colors"]["accent"].as_str().unwrap().to_string()
        };
        write_theme(&dir, &settings).unwrap();
        assert_eq!(accent(&dir), "#f2b632");
        settings.accent = Some("#112233".into());
        write_theme(&dir, &settings).unwrap();
        assert_eq!(accent(&dir), "#112233");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
