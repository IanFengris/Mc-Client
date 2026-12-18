//! The multiplayer server list of an instance: Minecraft's `servers.dat` (uncompressed NBT).
//! Entries stay raw NBT values, so fields this launcher doesn't know survive every edit.

mod address;
pub mod ping;

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use fastnbt::Value;
use serde::Serialize;

pub use self::address::{parse as parse_address, Address};
use crate::error::AppError;

const FILE: &str = "servers.dat";
const TEMPORARY_FILE: &str = "servers.dat.tmp";
const LIST: &str = "servers";
const MAX_NAME_LENGTH: usize = 128;

type Compound = HashMap<String, Value>;

/// One server as the UI shows it.
#[derive(Debug, PartialEq, Serialize)]
pub struct Server {
    /// Position in the file, which also counts the hidden entries.
    pub index: usize,
    pub name: String,
    pub address: String,
    /// Base64 PNG the game saved after contacting the server.
    pub icon: Option<String>,
}

fn damaged() -> AppError {
    AppError::Invalid(
        "The server list (servers.dat) is damaged. Fix or delete it in the instance folder.".into(),
    )
}

fn changed() -> AppError {
    AppError::Invalid("The server list changed in the meantime. Try again.".into())
}

/// The whole file. A missing file is an empty one; a damaged one is never overwritten.
fn read(game_dir: &Path) -> Result<Compound, AppError> {
    let bytes = match fs::read(game_dir.join(FILE)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Compound::new()),
        Err(error) => return Err(error.into()),
    };
    fastnbt::from_bytes(&bytes).map_err(|_| damaged())
}

/// Writes through a temporary file so a crash can't leave a half-written list behind.
fn write(game_dir: &Path, root: &Compound) -> Result<(), AppError> {
    let bytes = fastnbt::to_bytes(root)
        .map_err(|error| AppError::Invalid(format!("Could not save the server list: {error}")))?;
    fs::create_dir_all(game_dir)?;
    let temporary = game_dir.join(TEMPORARY_FILE);
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, game_dir.join(FILE))?;
    Ok(())
}

fn entries(root: &mut Compound) -> Result<&mut Vec<Value>, AppError> {
    let list = root
        .entry(LIST.into())
        .or_insert_with(|| Value::List(Vec::new()));
    match list {
        Value::List(list) => Ok(list),
        _ => Err(damaged()),
    }
}

fn text(entry: &Compound, key: &str) -> String {
    match entry.get(key) {
        Some(Value::String(text)) => text.clone(),
        _ => String::new(),
    }
}

/// Hidden entries are the game's memory of "Direct Connection"; it doesn't list them either.
fn is_hidden(value: &Value) -> bool {
    matches!(value, Value::Compound(entry) if matches!(entry.get("hidden"), Some(Value::Byte(1))))
}

/// The entry the UI means. `expected` guards against the file having changed since it was listed.
fn entry_at<'a>(
    list: &'a mut [Value],
    index: usize,
    expected: &str,
) -> Result<&'a mut Compound, AppError> {
    match list.get_mut(index) {
        Some(Value::Compound(entry)) if text(entry, "ip") == expected => Ok(entry),
        _ => Err(changed()),
    }
}

fn set(entry: &mut Compound, name: &str, address: &str) -> Result<(), AppError> {
    let name = name.trim();
    let address = address.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err(AppError::Invalid(format!(
            "The server name must have 1 to {MAX_NAME_LENGTH} characters."
        )));
    }
    parse_address(address)?;
    // The saved icon belongs to the old server.
    if text(entry, "ip") != address {
        entry.remove("icon");
    }
    entry.insert("name".into(), Value::String(name.into()));
    entry.insert("ip".into(), Value::String(address.into()));
    Ok(())
}

/// The visible servers in the order the game shows them.
pub fn list(game_dir: &Path) -> Result<Vec<Server>, AppError> {
    let mut root = read(game_dir)?;
    let servers = entries(&mut root)?.iter().enumerate();
    Ok(servers
        .filter(|(_, value)| !is_hidden(value))
        .filter_map(|(index, value)| match value {
            Value::Compound(entry) => Some(Server {
                index,
                name: text(entry, "name"),
                address: text(entry, "ip"),
                icon: Some(text(entry, "icon")).filter(|icon| !icon.is_empty()),
            }),
            _ => None,
        })
        .collect())
}

/// Appends a server to the end of the list.
pub fn add(game_dir: &Path, name: &str, address: &str) -> Result<(), AppError> {
    let mut root = read(game_dir)?;
    let mut entry = Compound::new();
    set(&mut entry, name, address)?;
    entries(&mut root)?.push(Value::Compound(entry));
    write(game_dir, &root)
}

/// Changes name and address of the server at `index`.
pub fn edit(
    game_dir: &Path,
    index: usize,
    expected: &str,
    name: &str,
    address: &str,
) -> Result<(), AppError> {
    let mut root = read(game_dir)?;
    let entry = entry_at(entries(&mut root)?, index, expected)?;
    set(entry, name, address)?;
    write(game_dir, &root)
}

/// Removes the server at `index`.
pub fn delete(game_dir: &Path, index: usize, expected: &str) -> Result<(), AppError> {
    let mut root = read(game_dir)?;
    let list = entries(&mut root)?;
    entry_at(list, index, expected)?;
    list.remove(index);
    write(game_dir, &root)
}

/// Swaps the server with the visible one above or below it. Does nothing at either end.
pub fn move_by(game_dir: &Path, index: usize, expected: &str, up: bool) -> Result<(), AppError> {
    let mut root = read(game_dir)?;
    let list = entries(&mut root)?;
    entry_at(list, index, expected)?;
    let visible = |other: &usize| !is_hidden(&list[*other]);
    let neighbour = if up {
        (0..index).rev().find(visible)
    } else {
        (index + 1..list.len()).find(visible)
    };
    let Some(neighbour) = neighbour else {
        return Ok(());
    };
    list.swap(index, neighbour);
    write(game_dir, &root)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] = include_bytes!("fixtures/servers.dat");

    fn game_dir(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("mcclient-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(FILE), FIXTURE).unwrap();
        folder
    }

    fn names(folder: &Path) -> Vec<String> {
        list(folder).unwrap().into_iter().map(|s| s.name).collect()
    }

    #[test]
    fn reading_and_writing_keeps_everything() {
        let folder = game_dir("servers-roundtrip");
        let before = read(&folder).unwrap();
        write(&folder, &before).unwrap();
        let after = read(&folder).unwrap();
        assert_eq!(before, after);
        assert_eq!(after["extraRoot"], Value::String("kept".into()));
        let Value::List(servers) = &after[LIST] else {
            panic!("no list");
        };
        let Value::Compound(first) = &servers[0] else {
            panic!("no compound");
        };
        assert_eq!(first["customUnknown"], Value::Int(42));
        assert_eq!(first["acceptTextures"], Value::Byte(1));
    }

    #[test]
    fn servers_can_be_added_changed_moved_and_removed() {
        let folder = game_dir("servers-edit");
        assert_eq!(names(&folder), ["Survival", "Creative"]);
        add(&folder, "Local", "127.0.0.1").unwrap();

        // Moving skips the hidden entry between the first two.
        move_by(&folder, 2, "creative.example.com:25566", true).unwrap();
        assert_eq!(names(&folder), ["Creative", "Survival", "Local"]);
        move_by(&folder, 0, "creative.example.com:25566", true).unwrap();

        edit(
            &folder,
            2,
            "play.example.com",
            "Renamed",
            "play.example.com",
        )
        .unwrap();
        delete(&folder, 0, "creative.example.com:25566").unwrap();
        assert_eq!(names(&folder), ["Renamed", "Local"]);
        let mut root = read(&folder).unwrap();
        assert_eq!(entries(&mut root).unwrap().len(), 3);
    }

    #[test]
    fn stale_and_bad_input_changes_nothing() {
        let folder = game_dir("servers-bad");
        assert!(delete(&folder, 0, "other.example.com").is_err());
        assert!(add(&folder, " ", "host").is_err());
        assert!(add(&folder, "Name", "--demo").is_err());
        assert_eq!(fs::read(folder.join(FILE)).unwrap(), FIXTURE);
        fs::write(folder.join(FILE), "not nbt").unwrap();
        assert!(add(&folder, "Name", "host").is_err());
        assert_eq!(fs::read(folder.join(FILE)).unwrap(), b"not nbt");
    }
}
