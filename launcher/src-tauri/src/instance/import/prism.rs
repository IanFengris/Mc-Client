//! Prism and MultiMC exports: `mmc-pack.json`, `instance.cfg` and the game folder.

use serde::Deserialize;

use super::{loader_from, Archive, Plan};
use crate::error::AppError;

pub const PACK: &str = "mmc-pack.json";
/// Components that are part of the game, not a mod loader.
const BUILT_IN: [&str; 4] = [
    "org.lwjgl",
    "org.lwjgl3",
    "net.fabricmc.intermediary",
    "org.quiltmc.hashed",
];

#[derive(Deserialize)]
struct Pack {
    components: Vec<Component>,
}

#[derive(Deserialize)]
struct Component {
    uid: String,
    #[serde(default)]
    version: String,
}

/// `root` is the folder inside the archive that holds `mmc-pack.json`, empty or ending in `/`.
pub fn plan(archive: &mut Archive, root: &str) -> Result<Plan, AppError> {
    let pack: Pack = serde_json::from_str(&archive.read_text(&format!("{root}{PACK}"))?)?;
    let mut mc_version = String::new();
    let mut loaders = Vec::new();
    for component in pack.components {
        let loader = match component.uid.as_str() {
            "net.minecraft" => {
                mc_version = component.version;
                continue;
            }
            uid if BUILT_IN.contains(&uid) => continue,
            "net.fabricmc.fabric-loader" => "fabric",
            "org.quiltmc.quilt-loader" => "quilt",
            "net.minecraftforge" => "forge",
            // Anything else is a loader or patch this launcher cannot run.
            other => other,
        };
        loaders.push((loader.to_string(), component.version));
    }
    let config = archive
        .read_text(&format!("{root}instance.cfg"))
        .unwrap_or_default();
    let name = config
        .lines()
        .find_map(|line| line.strip_prefix("name="))
        .unwrap_or_default();
    Ok(Plan {
        name: name.trim().to_string(),
        mc_version,
        loader: loader_from(loaders)?,
        folders: vec![format!("{root}.minecraft/"), format!("{root}minecraft/")],
        ..Plan::default()
    })
}
