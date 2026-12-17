//! Per-instance start settings.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Empty fields mean "use the default".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub min_mem_mb: Option<u32>,
    pub max_mem_mb: Option<u32>,
    pub java_path: Option<PathBuf>,
    pub jvm_args: Vec<String>,
    pub game_args: Vec<String>,
    /// Replaces the generated command: one argument per entry, placeholders allowed.
    pub command_override: Option<Vec<String>>,
    /// Program that starts Java, for example `prime-run`.
    pub wrapper: Option<String>,
    pub env: BTreeMap<String, String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fullscreen: bool,
}
