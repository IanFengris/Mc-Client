//! The in-game client mod: one jar per Minecraft version, shipped with the launcher.
//! The loader is told to load it from there, so the instance's `mods` folder stays untouched.

use std::path::{Path, PathBuf};

use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};

use crate::instance::LoaderKind;
use crate::paths::safe_join;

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
}
