//! Rust instances: downloads Horizon and works out how to start it.

mod game;
pub mod release;

use std::collections::BTreeMap;

use serde::Serialize;

use self::release::{Build, Channel};
use crate::auth::{Account, AccountKind, AccountList};
use crate::error::AppError;
use crate::instance::{self, Instance};
use crate::launch::log_parser::LogLine;
use crate::launch::Prepared;
use crate::paths::Paths;
use crate::settings::Settings;

/// The only Minecraft version Horizon supports.
pub const MINECRAFT_VERSION: &str = "26.3";
const LAUNCHER_PROGRAM: &str = if cfg!(windows) {
    "horizon-launcher.exe"
} else {
    "horizon-launcher"
};

/// A Horizon process ready to be started.
pub struct Start {
    pub prepared: Prepared,
    pub env: BTreeMap<String, String>,
    /// Written to the program's standard input, so the token is never on the command line.
    pub stdin: Option<String>,
    /// Hidden from the log.
    pub secret: String,
}

/// Everything preparing a Rust instance needs.
pub struct Context<'a> {
    pub http: &'a reqwest::Client,
    pub paths: &'a Paths,
    pub settings: &'a Settings,
    pub instance: &'a Instance,
    pub accounts: &'a AccountList,
    pub account: Option<&'a Account>,
    /// Held only while the files shared with Java instances are written.
    pub install: &'a tokio::sync::Mutex<()>,
    /// Receives what is being done, and how far it is.
    pub progress: &'a (dyn Fn(&str, usize, usize) + Send + Sync),
    /// Receives the output of Horizon's preparer.
    pub on_lines: &'a (dyn Fn(Vec<LogLine>) + Send + Sync),
}

/// Horizon only lets an owner of the game start it directly. Without a Microsoft account its own
/// launcher does the sign-in.
pub fn channel_for(account: Option<&Account>) -> Channel {
    match account {
        Some(account) if account.kind == AccountKind::Microsoft => Channel::Game,
        _ => Channel::Launcher,
    }
}

/// Downloads what is missing and returns the program to start.
pub async fn prepare(context: Context<'_>) -> Result<Start, AppError> {
    let channel = channel_for(context.account);
    let build = match release::installed(context.paths, channel)? {
        Some(build) => build,
        None => release::install_latest(context.paths, channel, context.progress).await?,
    };
    let game_dir = instance::dir(context.paths, &context.instance.id)?.join("minecraft");
    std::fs::create_dir_all(&game_dir)?;
    match context.account {
        Some(account) if channel == Channel::Game => {
            game::prepare(&context, account, &build, game_dir).await
        }
        _ => launcher(&context, &build, game_dir),
    }
}

/// Horizon's launcher, kept inside our data folder and told not to replace itself.
fn launcher(
    context: &Context<'_>,
    build: &Build,
    game_dir: std::path::PathBuf,
) -> Result<Start, AppError> {
    let program = release::folder(context.paths, build)?.join(LAUNCHER_PROGRAM);
    let mut env = context.instance.options.env.clone();
    let home = context.paths.horizon_dir().join("launcher-data");
    env.insert("HORIZON_LAUNCHER_HOME".into(), home.display().to_string());
    env.insert("HORIZON_HOME".into(), game_dir.display().to_string());
    env.insert("HORIZON_LAUNCHER_NO_SELF_UPDATE".into(), "1".into());
    Ok(Start {
        prepared: Prepared {
            command: vec![program.display().to_string()],
            game_dir,
        },
        env,
        stdin: None,
        secret: String::new(),
    })
}

/// What the UI shows about the installed Horizon.
#[derive(Debug, Serialize)]
pub struct Status {
    channel: Channel,
    version: Option<String>,
}

pub fn status(paths: &Paths, account: Option<&Account>) -> Result<Status, AppError> {
    let channel = channel_for(account);
    let version = release::installed(paths, channel)?.map(|build| build.version);
    Ok(Status { channel, version })
}
