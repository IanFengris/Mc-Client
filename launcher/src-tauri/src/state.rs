//! Data shared between commands.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::error::AppError;
use crate::paths::Paths;

pub struct AppState {
    paths: Mutex<Paths>,
}

impl AppState {
    pub fn new() -> Result<Self, AppError> {
        Ok(Self {
            paths: Mutex::new(Paths::from_system()?),
        })
    }

    /// Holding this lock also keeps two saves from writing at once.
    pub fn paths(&self) -> MutexGuard<'_, Paths> {
        self.paths.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
