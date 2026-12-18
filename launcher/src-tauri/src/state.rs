//! Data shared between commands.

use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::discord::Playing;
use crate::error::AppError;
use crate::paths::Paths;

/// A game that is being prepared or played.
pub struct Running {
    pub account_id: String,
    pub stop: Option<tokio::sync::oneshot::Sender<()>>,
    /// Set once the game itself has started.
    pub playing: Option<Playing>,
}

pub struct AppState {
    running: Mutex<HashMap<String, Running>>,
    /// Held while shared files are downloaded.
    pub install: tokio::sync::Mutex<()>,
    /// Held while Horizon is downloaded, prepared or updated.
    pub horizon: tokio::sync::Mutex<()>,
    paths: Mutex<Paths>,
    pub http: reqwest::Client,
    /// Raised to cancel a running Microsoft login.
    pub login_attempt: AtomicU64,
}

impl AppState {
    pub fn new() -> Result<Self, AppError> {
        Ok(Self {
            running: Mutex::default(),
            install: tokio::sync::Mutex::default(),
            horizon: tokio::sync::Mutex::default(),
            paths: Mutex::new(Paths::from_system()?),
            http: crate::http::client()?,
            login_attempt: AtomicU64::new(0),
        })
    }

    /// Running games by instance ID.
    pub fn running(&self) -> MutexGuard<'_, HashMap<String, Running>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holding this lock also keeps two saves from writing at once.
    pub fn paths(&self) -> MutexGuard<'_, Paths> {
        self.paths.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
