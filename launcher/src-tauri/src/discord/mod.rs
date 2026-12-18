//! Discord Rich Presence: shows what the launcher and the running game are doing.

use std::thread;
use std::time::Duration;

use discord_rich_presence::activity::{Activity, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use tauri::{AppHandle, Manager};

use crate::instance::{Instance, Kind, LoaderKind};
use crate::settings;
use crate::state::AppState;

/// Set at build time; without it the feature is off.
pub const APP_ID: Option<&str> = option_env!("DISCORD_APP_ID");
/// Discord accepts five updates per 20 seconds.
const UPDATE_INTERVAL: Duration = Duration::from_secs(5);
const IDLE_TEXT: &str = "In launcher";
/// Discord refuses texts outside of these lengths.
const MIN_TEXT_CHARS: usize = 2;
const MAX_TEXT_CHARS: usize = 128;

/// What Discord shows about one running game.
#[derive(Clone, Debug, PartialEq)]
pub struct Playing {
    name: String,
    version: String,
    /// Unix time in seconds.
    started: i64,
}

impl Playing {
    /// Describes a game of this instance that started at `started`.
    pub fn new(instance: &Instance, started: i64) -> Self {
        let loader = match instance.loader.kind {
            // A Rust instance has no mod loader of its own.
            _ if instance.kind == Kind::Rust => "Horizon",
            LoaderKind::Vanilla => "Vanilla",
            LoaderKind::Fabric => "Fabric",
            LoaderKind::Quilt => "Quilt",
            LoaderKind::Forge => "Forge",
        };
        Self {
            name: fit(&instance.name),
            version: format!("{} · {loader}", instance.mc_version),
            started,
        }
    }
}

/// Makes an instance name acceptable for Discord.
fn fit(name: &str) -> String {
    if name.chars().count() < MIN_TEXT_CHARS {
        return format!("Instance {name}");
    }
    name.chars().take(MAX_TEXT_CHARS).collect()
}

/// Keeps the Discord status current on a background thread. Does nothing without an app ID.
pub fn start(app: AppHandle) {
    if let Some(app_id) = APP_ID {
        thread::spawn(move || run(&app, app_id));
    }
}

fn run(app: &AppHandle, app_id: &str) {
    let mut client: Option<DiscordIpcClient> = None;
    loop {
        let state = app.state::<AppState>();
        let enabled = settings::load(&state.paths()).is_ok_and(|settings| settings.discord_rpc);
        if !enabled {
            // Closing the connection also removes the status.
            client = None;
        } else if client.is_none() {
            let mut fresh = DiscordIpcClient::new(app_id);
            // Fails while Discord is not running; the next round tries again.
            client = fresh.connect().is_ok().then_some(fresh);
        }
        if let Some(connected) = &mut client {
            // With several games, the one started last is shown.
            let playing = state
                .running()
                .values()
                .filter_map(|game| game.playing.clone())
                .max_by_key(|playing| playing.started);
            if show(connected, playing.as_ref()).is_err() {
                client = None;
            }
        }
        thread::sleep(UPDATE_INTERVAL);
    }
}

/// Sends the status again every round, which also notices that Discord was closed.
fn show(
    client: &mut DiscordIpcClient,
    playing: Option<&Playing>,
) -> Result<(), discord_rich_presence::error::Error> {
    let activity = match playing {
        Some(game) => Activity::new()
            .details(game.name.as_str())
            .state(game.version.as_str())
            .timestamps(Timestamps::new().start(game.started)),
        None => Activity::new().details(IDLE_TEXT),
    };
    client.set_activity(activity)?;
    // Discord answers every update; unread answers would pile up in the pipe.
    client.recv()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_is_described_for_discord() {
        let instance: Instance = serde_json::from_value(serde_json::json!({
            "id": "a", "name": "X", "kind": "java", "mc_version": "1.21.4",
            "loader": { "type": "fabric", "version": "0.16.0" },
            "created_at": "", "last_played": null, "playtime_secs": 0
        }))
        .unwrap();
        let playing = Playing::new(&instance, 5);
        assert_eq!(playing.name, "Instance X");
        assert_eq!(playing.version, "1.21.4 · Fabric");
        let rust = Instance {
            kind: Kind::Rust,
            ..instance
        };
        assert_eq!(Playing::new(&rust, 5).version, "1.21.4 · Horizon");
        assert_eq!(fit(&"é".repeat(200)).chars().count(), MAX_TEXT_CHARS);
    }
}
