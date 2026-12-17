//! The skin library: `skins.json` plus one PNG per skin.

pub mod import;
pub mod mojang;

use std::fs;
use std::path::PathBuf;

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::paths::{safe_join, write_json, Paths};

const LIBRARY_FILE: &str = "skins.json";
pub const MAX_SKIN_BYTES: usize = 1024 * 1024;
const MAX_NAME_CHARS: usize = 64;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const DATA_URL_PREFIX: &str = "data:image/png;base64,";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Variant {
    Classic,
    Slim,
}

impl Variant {
    /// The word Mojang's upload expects.
    pub fn as_str(self) -> &'static str {
        match self {
            Variant::Classic => "classic",
            Variant::Slim => "slim",
        }
    }
}

/// One saved skin. The image is in `<id>.png`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub variant: Variant,
    pub added_at: String,
    /// Where Mojang serves this image once it was applied; tells us which skin is worn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture_url: Option<String>,
}

/// An entry together with its image, ready for the UI.
#[derive(Debug, Serialize)]
pub struct Skin {
    #[serde(flatten)]
    pub entry: Entry,
    /// `data:` URL of the PNG; empty if the file is missing.
    pub image: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Library {
    skins: Vec<Entry>,
}

/// Turns PNG bytes into a `data:` URL the UI can show.
pub fn data_url(png: &[u8]) -> String {
    format!("{DATA_URL_PREFIX}{}", STANDARD.encode(png))
}

/// The reverse of [`data_url`].
pub fn from_data_url(url: &str) -> Result<Vec<u8>, AppError> {
    url.strip_prefix(DATA_URL_PREFIX)
        .and_then(|text| STANDARD.decode(text).ok())
        .ok_or_else(|| AppError::Invalid("That is not a PNG image. Load the skin again.".into()))
}

/// Accepts only PNG files of skin size, judged by the header.
pub fn validate(png: &[u8]) -> Result<(), AppError> {
    if png.len() > MAX_SKIN_BYTES {
        return Err(AppError::Invalid(
            "That file is larger than 1 MB. Choose a Minecraft skin PNG.".into(),
        ));
    }
    let is_png = png.starts_with(PNG_SIGNATURE) && png.get(12..16) == Some(b"IHDR");
    let number = |at: usize| Some(u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?));
    match (is_png, number(16), number(20)) {
        (true, Some(64), Some(64 | 32)) => Ok(()),
        (true, Some(width), Some(height)) => Err(AppError::Invalid(format!(
            "A skin must be 64×64 or 64×32 pixels, this image is {width}×{height}."
        ))),
        _ => Err(AppError::Invalid(
            "That is not a PNG image. Choose a Minecraft skin PNG.".into(),
        )),
    }
}

fn image_file(paths: &Paths, id: &str) -> Result<PathBuf, AppError> {
    safe_join(&paths.skins_dir(), &format!("{id}.png"))
}

/// A damaged file is an error on purpose, so it is never overwritten with an empty library.
fn load(paths: &Paths) -> Result<Library, AppError> {
    match fs::read(paths.skins_dir().join(LIBRARY_FILE)) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Library::default()),
        Err(error) => Err(error.into()),
    }
}

fn save(paths: &Paths, library: &Library) -> Result<(), AppError> {
    write_json(&paths.skins_dir().join(LIBRARY_FILE), library)
}

fn clean_name(name: &str) -> Result<String, AppError> {
    let name: String = name.trim().chars().take(MAX_NAME_CHARS).collect();
    if name.is_empty() {
        return Err(AppError::Invalid("Give the skin a name.".into()));
    }
    Ok(name)
}

fn with_image(paths: &Paths, entry: Entry) -> Skin {
    // A missing file still lists the entry, so the user can delete it.
    let image = read_image(paths, &entry.id)
        .map(|png| data_url(&png))
        .unwrap_or_default();
    Skin { entry, image }
}

pub fn read_image(paths: &Paths, id: &str) -> Result<Vec<u8>, AppError> {
    Ok(fs::read(image_file(paths, id)?)?)
}

pub fn list(paths: &Paths) -> Result<Vec<Skin>, AppError> {
    let skins = load(paths)?.skins.into_iter();
    Ok(skins.map(|entry| with_image(paths, entry)).collect())
}

pub fn get(paths: &Paths, id: &str) -> Result<Entry, AppError> {
    let mut skins = load(paths)?.skins.into_iter();
    skins
        .find(|entry| entry.id == id)
        .ok_or_else(|| AppError::Invalid("That skin no longer exists.".into()))
}

pub fn add(paths: &Paths, name: &str, variant: Variant, png: &[u8]) -> Result<Skin, AppError> {
    validate(png)?;
    let entry = Entry {
        id: uuid::Uuid::new_v4().to_string(),
        name: clean_name(name)?,
        variant,
        added_at: chrono::Utc::now().to_rfc3339(),
        texture_url: None,
    };
    let mut library = load(paths)?;
    fs::create_dir_all(paths.skins_dir())?;
    fs::write(image_file(paths, &entry.id)?, png)?;
    library.skins.push(entry.clone());
    save(paths, &library)?;
    Ok(with_image(paths, entry))
}

fn change(paths: &Paths, id: &str, apply: impl FnOnce(&mut Entry)) -> Result<(), AppError> {
    let mut library = load(paths)?;
    let entry = library.skins.iter_mut().find(|entry| entry.id == id);
    apply(entry.ok_or_else(|| AppError::Invalid("That skin no longer exists.".into()))?);
    save(paths, &library)
}

pub fn update(paths: &Paths, id: &str, name: &str, variant: Variant) -> Result<(), AppError> {
    let name = clean_name(name)?;
    change(paths, id, |entry| {
        entry.name = name;
        entry.variant = variant;
    })
}

pub fn set_texture_url(paths: &Paths, id: &str, url: String) -> Result<(), AppError> {
    change(paths, id, |entry| entry.texture_url = Some(url))
}

/// The library skin that matches what the account wears, by address or else by content.
pub fn find_worn(paths: &Paths, url: &str, png: &[u8]) -> Result<Option<String>, AppError> {
    let skins = load(paths)?.skins;
    let by_url = skins.iter().find(|e| e.texture_url.as_deref() == Some(url));
    let worn = by_url.or_else(|| {
        skins
            .iter()
            .find(|e| read_image(paths, &e.id).is_ok_and(|bytes| bytes == png))
    });
    Ok(worn.map(|entry| entry.id.clone()))
}

pub fn delete(paths: &Paths, id: &str) -> Result<(), AppError> {
    let mut library = load(paths)?;
    library.skins.retain(|entry| entry.id != id);
    // The list first: a left-over PNG is harmless, an entry without its image is not.
    save(paths, &library)?;
    match fs::remove_file(image_file(paths, id)?) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the header matters to `validate`.
    pub fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = PNG_SIGNATURE.to_vec();
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes
    }

    #[test]
    fn only_skin_sized_pngs_are_accepted() {
        assert!(validate(&png(64, 64)).is_ok());
        assert!(validate(&png(64, 32)).is_ok());
        assert!(validate(&png(128, 128)).is_err());
        assert!(validate(b"GIF89a, not a PNG at all....").is_err());
        assert!(validate(b"").is_err());
        assert!(validate(&vec![0; MAX_SKIN_BYTES + 1]).is_err());
    }

    #[test]
    fn library_add_update_find_delete() {
        let dir = std::env::temp_dir().join(format!("mcclient-skins-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let paths = Paths::load(dir.clone()).unwrap();

        let skin = add(&paths, " Red ", Variant::Classic, &png(64, 64)).unwrap();
        assert_eq!(skin.entry.name, "Red");
        assert_eq!(from_data_url(&skin.image).unwrap(), png(64, 64));
        assert!(add(&paths, "  ", Variant::Classic, &png(64, 64)).is_err());
        let id = skin.entry.id;

        update(&paths, &id, "Blue", Variant::Slim).unwrap();
        let listed = list(&paths).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].entry.variant, Variant::Slim);
        assert_eq!(get(&paths, &id).unwrap().name, "Blue");

        let worn = find_worn(&paths, "https://x/unknown", &png(64, 64)).unwrap();
        assert_eq!(worn.as_deref(), Some(id.as_str()));
        set_texture_url(&paths, &id, "https://x/a".into()).unwrap();
        assert!(find_worn(&paths, "https://x/a", b"").unwrap().is_some());

        delete(&paths, &id).unwrap();
        assert!(list(&paths).unwrap().is_empty());
        assert!(!image_file(&paths, &id).unwrap().exists());
        assert!(update(&paths, &id, "x", Variant::Slim).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
