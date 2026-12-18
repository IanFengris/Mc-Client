//! Screenshots that the game saved inside an instance.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::AppError;
use crate::instance::{self, Instance};
use crate::paths::{safe_join, Paths};

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
/// Signature, chunk length, `IHDR`, width and height.
const PNG_HEADER_LENGTH: usize = 24;

/// One picture as the UI shows it.
#[derive(Debug, Serialize)]
pub struct Screenshot {
    pub path: PathBuf,
    pub file_name: String,
    pub instance_id: String,
    pub instance_name: String,
    /// RFC 3339, so sorting the text sorts by time.
    pub created: String,
    pub width: u32,
    pub height: u32,
}

/// The screenshot folder of an instance. It only exists once a screenshot was taken.
pub fn folder(paths: &Paths, instance_id: &str) -> Result<PathBuf, AppError> {
    Ok(instance::dir(paths, instance_id)?.join("minecraft/screenshots"))
}

/// The path of an existing screenshot. Refuses names that point anywhere else.
pub fn file(paths: &Paths, instance_id: &str, file_name: &str) -> Result<PathBuf, AppError> {
    let folder = folder(paths, instance_id)?;
    let path = safe_join(&folder, file_name)?;
    if path.parent() != Some(folder.as_path()) || !is_png(&path) || !path.is_file() {
        return Err(AppError::Invalid(format!(
            "The screenshot {file_name} no longer exists. Open the page again to refresh it."
        )));
    }
    Ok(path)
}

/// Screenshots of one instance, or of all instances, newest first.
pub fn list(paths: &Paths, instance_id: Option<&str>) -> Result<Vec<Screenshot>, AppError> {
    let mut screenshots = Vec::new();
    for instance in instance::list(paths)? {
        if instance_id.is_none_or(|id| id == instance.id) {
            add_from(paths, &instance, &mut screenshots)?;
        }
    }
    screenshots.sort_by(|a, b| (&b.created, &b.file_name).cmp(&(&a.created, &a.file_name)));
    Ok(screenshots)
}

fn add_from(
    paths: &Paths,
    instance: &Instance,
    screenshots: &mut Vec<Screenshot>,
) -> Result<(), AppError> {
    let entries = match fs::read_dir(folder(paths, &instance.id)?) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    // Damaged or half-written files are left out instead of breaking the whole page.
    screenshots.extend(entries.filter_map(Result::ok).filter_map(|entry| {
        let path = entry.path();
        if !is_png(&path) {
            return None;
        }
        let modified = entry.metadata().ok()?.modified().ok()?;
        let (width, height) = png_size(&path)?;
        Some(Screenshot {
            file_name: entry.file_name().into_string().ok()?,
            instance_id: instance.id.clone(),
            instance_name: instance.name.clone(),
            created: chrono::DateTime::<chrono::Utc>::from(modified).to_rfc3339(),
            width,
            height,
            path,
        })
    }));
    Ok(())
}

fn is_png(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

/// Width and height from the IHDR chunk, without decoding the picture.
fn png_size(path: &Path) -> Option<(u32, u32)> {
    let mut header = [0; PNG_HEADER_LENGTH];
    File::open(path).ok()?.read_exact(&mut header).ok()?;
    if !header.starts_with(PNG_SIGNATURE) || &header[12..16] != b"IHDR" {
        return None;
    }
    let number = |at: usize| header[at..at + 4].try_into().ok().map(u32::from_be_bytes);
    Some((number(16)?, number(20)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "00000000-0000-4000-8000-000000000001";

    fn header(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = PNG_SIGNATURE.to_vec();
        bytes.extend([0, 0, 0, 13]);
        bytes.extend(b"IHDR");
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes
    }

    #[test]
    fn reads_sizes_and_refuses_paths_outside_the_folder() {
        let root = std::env::temp_dir().join(format!("mcclient-shots-{}", uuid::Uuid::new_v4()));
        let paths = Paths::load(root.clone()).unwrap();
        let folder = folder(&paths, ID).unwrap();
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.png"), header(1920, 1080)).unwrap();
        fs::write(folder.join("broken.png"), b"not a picture").unwrap();
        fs::write(folder.join("notes.txt"), b"x").unwrap();
        let instance = serde_json::json!({
            "id": ID, "name": "Test", "kind": "java", "mc_version": "1.21.1",
            "loader": { "type": "vanilla", "version": null }, "created_at": ""
        });
        let file_in_instance = folder.join("../../instance.json");
        fs::write(file_in_instance, instance.to_string()).unwrap();

        let found = list(&paths, None).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].width, found[0].height), (1920, 1080));
        assert!(list(&paths, Some("other")).unwrap().is_empty());
        assert!(file(&paths, ID, "a.png").is_ok());
        for name in ["../a.png", "sub/a.png", "notes.txt", "gone.png", ""] {
            assert!(file(&paths, ID, name).is_err(), "{name}");
        }
        assert!(file(&paths, "..", "a.png").is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
