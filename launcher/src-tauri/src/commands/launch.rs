//! Commands for starting and stopping instances.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::auth::{self, session};
use crate::client_mod;
use crate::discord::Playing;
use crate::error::AppError;
use crate::horizon;
use crate::instance::{self, options::Options, Instance, Kind};
use crate::launch::{log_parser::LogLine, process, Job};
use crate::settings;
use crate::state::{AppState, Running};

#[derive(Clone, Serialize)]
struct Status<'a> {
    id: &'a str,
    /// `preparing`, `running` or `stopped`.
    state: &'a str,
    stage: &'a str,
    done: usize,
    total: usize,
    error: Option<String>,
    exit_code: Option<i32>,
}

#[derive(Clone, Serialize)]
struct Lines<'a> {
    id: &'a str,
    lines: Vec<LogLine>,
}

#[derive(Serialize)]
pub struct Started {
    /// Another running game already uses this account.
    shared_account: bool,
}

fn status(app: &AppHandle, status: Status<'_>) {
    // The window may already be closed; then there is nobody to tell.
    let _ = app.emit("game://status", status);
}

fn progress(app: &AppHandle, id: &str, state: &str, stage: &str, done: usize, total: usize) {
    status(
        app,
        Status {
            id,
            state,
            stage,
            done,
            total,
            error: None,
            exit_code: None,
        },
    );
}

#[tauri::command]
pub async fn instance_launch(
    app: AppHandle,
    id: String,
    join_server: Option<String>,
) -> Result<Started, AppError> {
    let state = app.state::<AppState>();
    let (instance, accounts) = {
        let paths = state.paths();
        (instance::get(&paths, &id)?, auth::load(&paths)?)
    };
    let account = accounts
        .accounts
        .iter()
        .find(|account| Some(&account.id) == accounts.selected.as_ref())
        .cloned();
    // Without one, a Rust instance opens Horizon's launcher, which has its own sign-in.
    if account.is_none() && instance.kind == Kind::Java {
        return Err(AppError::Invalid("Add an account before playing.".into()));
    }

    let (stop, stopped) = tokio::sync::oneshot::channel();
    let shared_account = {
        let mut running = state.running();
        if running.contains_key(&id) {
            return Err(AppError::Invalid(
                "This instance is already running.".into(),
            ));
        }
        let account_id = account.as_ref().map_or_else(String::new, |a| a.id.clone());
        let shared =
            !account_id.is_empty() && running.values().any(|game| game.account_id == account_id);
        running.insert(
            id.clone(),
            Running {
                account_id,
                stop: Some(stop),
                playing: None,
            },
        );
        shared
    };

    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = play(&handle, instance, accounts, account, join_server, stopped).await;
        handle.state::<AppState>().running().remove(&id);
        let (error, exit_code) = match result {
            Ok(code) => (None, code),
            Err(error) => (Some(error.to_string()), None),
        };
        status(
            &handle,
            Status {
                id: &id,
                state: "stopped",
                stage: "",
                done: 0,
                total: 0,
                error,
                exit_code,
            },
        );
    });
    Ok(Started { shared_account })
}

/// Downloads what is missing and returns the program to start.
async fn prepare(
    app: &AppHandle,
    instance: &Instance,
    accounts: &auth::AccountList,
    account: Option<&auth::Account>,
    join_server: Option<&str>,
) -> Result<horizon::Start, AppError> {
    let state = app.state::<AppState>();
    let id = instance.id.as_str();
    let paths = state.paths().clone();
    let settings = settings::load(&paths)?;
    progress(app, id, "preparing", "account", 0, 0);
    let report = |stage: &str, done, total| progress(app, id, "preparing", stage, done, total);

    if instance.kind == Kind::Rust {
        let _horizon = state.horizon.lock().await;
        return horizon::prepare(horizon::Context {
            http: &state.http,
            paths: &paths,
            settings: &settings,
            instance,
            accounts,
            account,
            install: &state.install,
            progress: &report,
            on_lines: &|lines| send_lines(app, id, lines),
        })
        .await;
    }
    let account =
        account.ok_or_else(|| AppError::Invalid("Add an account before playing.".into()))?;
    let session = session::create(&state.http, accounts, account).await?;
    let client_mod_dir = client_mod::dir(app);
    let job = Job {
        http: &state.http,
        paths: &paths,
        instance,
        client_mod_dir: client_mod_dir.as_deref(),
        join_server,
        progress: &report,
    };
    // Two launches must not write the same shared files at once.
    let _installing = state.install.lock().await;
    let prepared = job.prepare(&settings, &session).await?;
    Ok(horizon::Start {
        prepared,
        env: instance.options.env.clone(),
        stdin: None,
        secret: session.access_token,
    })
}

fn send_lines(app: &AppHandle, id: &str, lines: Vec<LogLine>) {
    // The window may already be closed; then there is nobody to tell.
    let _ = app.emit("game://log", Lines { id, lines });
}

/// Prepares and runs one game. Returns `None` if it was stopped while preparing.
async fn play(
    app: &AppHandle,
    instance: Instance,
    accounts: auth::AccountList,
    account: Option<auth::Account>,
    join_server: Option<String>,
    mut stopped: tokio::sync::oneshot::Receiver<()>,
) -> Result<Option<i32>, AppError> {
    let id = instance.id.clone();
    let start = tokio::select! {
        result = prepare(app, &instance, &accounts, account.as_ref(), join_server.as_deref()) => result?,
        _ = &mut stopped => return Ok(None),
    };

    progress(app, &id, "running", "", 0, 0);
    if let Some(game) = app.state::<AppState>().running().get_mut(&id) {
        game.playing = Some(Playing::new(&instance, chrono::Utc::now().timestamp()));
    }
    let started = std::time::Instant::now();
    let extras = process::Extras {
        wrapper: instance.options.wrapper.as_deref(),
        env: &start.env,
        secret: &start.secret,
        stdin: start.stdin.as_deref(),
        log_name: process::GAME_LOG,
        kill_on_drop: false,
    };
    let on_lines = |lines| send_lines(app, &id, lines);
    let code = process::run(start.prepared, extras, &mut stopped, on_lines).await?;
    record_playtime(app, &id, started.elapsed())?;
    Ok(Some(code))
}

fn record_playtime(app: &AppHandle, id: &str, played: std::time::Duration) -> Result<(), AppError> {
    let state = app.state::<AppState>();
    let paths = state.paths();
    // Read again: the user may have edited the instance while playing.
    let mut instance = instance::get(&paths, id)?;
    instance.playtime_secs += played.as_secs();
    instance.last_played = Some(chrono::Utc::now().to_rfc3339());
    instance::save(&paths, &instance)
}

/// Whether the in-game features exist for this Minecraft version.
#[tauri::command]
pub fn client_mod_available(app: AppHandle, mc_version: String) -> bool {
    client_mod::dir(&app).is_some_and(|dir| client_mod::jar_for(&dir, &mc_version).is_some())
}

#[tauri::command]
pub fn instance_stop(state: State<'_, AppState>, id: String) {
    if let Some(stop) = state
        .running()
        .get_mut(&id)
        .and_then(|game| game.stop.take())
    {
        // Fails only if the game has just exited on its own.
        let _ = stop.send(());
    }
}

#[tauri::command]
pub async fn launch_command_preview(app: AppHandle, id: String) -> Result<Vec<String>, AppError> {
    let state = app.state::<AppState>();
    let paths = state.paths().clone();
    let instance = instance::get(&paths, &id)?;
    let job = Job {
        http: &state.http,
        paths: &paths,
        instance: &instance,
        client_mod_dir: None,
        join_server: None,
        progress: &|_, _, _| {},
    };
    job.preview().await
}

#[tauri::command]
pub fn instance_set_options(
    state: State<'_, AppState>,
    id: String,
    options: Options,
) -> Result<Instance, AppError> {
    let memory = (options.min_mem_mb, options.max_mem_mb);
    if let (Some(min), Some(max)) = memory {
        if min > max {
            return Err(AppError::Invalid(
                "Maximum memory must not be smaller than minimum memory.".into(),
            ));
        }
    }
    let paths = state.paths();
    let mut instance = instance::get(&paths, &id)?;
    instance.options = options;
    instance::save(&paths, &instance)?;
    Ok(instance)
}
