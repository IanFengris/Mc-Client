//! Data shared between commands.

use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::error::AppError;
use crate::paths::Paths;

pub struct AppState {
    paths: Mutex<Paths>,
    pub http: reqwest::Client,
    /// Raised to cancel a running Microsoft login.
    pub login_attempt: AtomicU64,
}

impl AppState {
    pub fn new() -> Result<Self, AppError> {
        Ok(Self {
            paths: Mutex::new(Paths::from_system()?),
            http: crate::http::client()?,
            login_attempt: AtomicU64::new(0),
        })
    }

    /// Holding this lock also keeps two saves from writing at once.
    pub fn paths(&self) -> MutexGuard<'_, Paths> {
        self.paths.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
