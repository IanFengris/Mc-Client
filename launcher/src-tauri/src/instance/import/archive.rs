//! Reading an archive that may be hostile: bad names, links and oversized content are refused.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::error::AppError;
use crate::paths::safe_join;

const MAX_ENTRIES: usize = 100_000;
/// Everything unpacked from one archive together. Worlds can be large.
const MAX_UNPACKED_BYTES: u64 = 16 * 1024 * 1024 * 1024;
/// Manifest files are read into memory.
const MAX_TEXT_BYTES: u64 = 8 * 1024 * 1024;
/// File type bits of a Unix mode that mark a symbolic link.
const MODE_TYPE: u32 = 0o170_000;
const MODE_LINK: u32 = 0o120_000;
const RESERVED_NAMES: [&str; 30] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9", "conin$",
    "conout$", "com¹", "com²", "com³", "lpt¹", "lpt²", "lpt³",
];

/// Joins an untrusted `/`-separated path below `base`. Stricter than `safe_join`, because Windows
/// reads `:`, trailing dots and device names in surprising ways.
pub fn target(base: &Path, relative: &str) -> Result<PathBuf, AppError> {
    let safe_part = |part: &str| {
        // Windows also reads `nul .txt` as the device.
        let stem = part.split('.').next().unwrap_or(part).trim_end();
        let stem = stem.to_ascii_lowercase();
        !part.is_empty()
            && !part.ends_with(['.', ' '])
            && !part.contains(|c: char| c == ':' || c == '\\' || c.is_control())
            && !RESERVED_NAMES.contains(&stem.as_str())
    };
    if !relative.split('/').all(safe_part) {
        return Err(AppError::Invalid(format!(
            "Unsafe file path: {relative}. The archive was not imported."
        )));
    }
    safe_join(base, relative)
}

pub struct Archive {
    zip: zip::ZipArchive<File>,
    /// Names of all files (not folders).
    pub files: Vec<String>,
    /// Bytes this import may still unpack.
    budget: u64,
}

impl Archive {
    /// Opens the archive and checks every entry before anything is written.
    pub fn open(path: &Path) -> Result<Self, AppError> {
        let mut zip = zip::ZipArchive::new(File::open(path)?)?;
        if zip.len() > MAX_ENTRIES {
            return Err(AppError::Invalid(
                "The archive has too many files to import.".into(),
            ));
        }
        let mut files = Vec::new();
        let mut declared: u64 = 0;
        for index in 0..zip.len() {
            let entry = zip.by_index_raw(index)?;
            let name = entry.name();
            target(Path::new(""), name.strip_suffix('/').unwrap_or(name))?;
            if entry
                .unix_mode()
                .is_some_and(|m| m & MODE_TYPE == MODE_LINK)
            {
                return Err(AppError::Invalid(format!(
                    "The archive contains a link ({name}). It was not imported."
                )));
            }
            declared = declared.saturating_add(entry.size());
            if !entry.is_dir() {
                files.push(name.to_string());
            }
        }
        if declared > MAX_UNPACKED_BYTES {
            return Err(too_large());
        }
        Ok(Self {
            zip,
            files,
            budget: MAX_UNPACKED_BYTES,
        })
    }

    pub fn read_text(&mut self, name: &str) -> Result<String, AppError> {
        let mut text = String::new();
        let entry = self.zip.by_name(name)?;
        entry
            .take(MAX_TEXT_BYTES + 1)
            .read_to_string(&mut text)
            .map_err(|_| AppError::Invalid(format!("{name} in the archive can't be read.")))?;
        if text.len() as u64 > MAX_TEXT_BYTES {
            return Err(too_large());
        }
        Ok(text)
    }

    /// Unpacks every file below `prefix` into `into`. The limit counts the bytes really written,
    /// not the sizes the archive claims.
    pub fn extract(&mut self, prefix: &str, into: &Path) -> Result<(), AppError> {
        for name in &self.files {
            let Some(relative) = name.strip_prefix(prefix) else {
                continue;
            };
            let path = target(into, relative)?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut entry = self.zip.by_name(name)?.take(self.budget + 1);
            let written = io::copy(&mut entry, &mut File::create(&path)?)?;
            self.budget = self.budget.checked_sub(written).ok_or_else(too_large)?;
        }
        Ok(())
    }
}

fn too_large() -> AppError {
    AppError::Invalid("The archive unpacks to more data than allowed. It was not imported.".into())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::write::SimpleFileOptions;

    use super::*;

    fn archive(name: &str, entry: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("mcclient-{name}-{}", std::process::id()));
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        zip.start_file(entry, SimpleFileOptions::default()).unwrap();
        zip.write_all(b"x").unwrap();
        zip.finish().unwrap();
        path
    }

    #[test]
    fn zip_slip_and_odd_names_are_rejected() {
        let bad = [
            "overrides/../../evil",
            "../evil",
            "/etc/passwd",
            "C:/Windows/evil",
            "overrides\\..\\evil",
            "overrides/a:stream",
            "overrides/.. /evil",
            "overrides/nul.txt",
            "overrides/nul .txt",
            "overrides/CONIN$",
            "overrides/conout$.log",
            "overrides/COM¹",
            "overrides/lpt³.txt",
        ];
        for (index, entry) in bad.iter().enumerate() {
            let path = archive(&format!("slip-{index}"), entry);
            assert!(Archive::open(&path).is_err(), "{entry} was accepted");
        }
        assert!(Archive::open(&archive("fine", "overrides/config/a.txt")).is_ok());
    }

    #[test]
    fn the_size_limit_covers_all_folders_together() {
        let path = std::env::temp_dir().join(format!("mcclient-budget-{}", std::process::id()));
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        for name in ["a/file", "b/file"] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(b"xx").unwrap();
        }
        zip.finish().unwrap();
        let mut archive = Archive::open(&path).unwrap();
        archive.budget = 3;
        let into = path.with_extension("out");
        assert!(archive.extract("a/", &into).is_ok());
        assert!(archive.extract("b/", &into).is_err());
    }

    #[test]
    fn links_are_rejected() {
        let path = std::env::temp_dir().join(format!("mcclient-link-{}", std::process::id()));
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        zip.add_symlink("overrides/link", "/etc", SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap();
        assert!(Archive::open(&path).is_err());
    }
}
