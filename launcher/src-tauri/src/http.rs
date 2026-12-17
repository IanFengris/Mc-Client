//! The one HTTP client every feature shares.

use std::time::Duration;

use crate::app::APP_NAME;
use crate::error::AppError;

const TIMEOUT: Duration = Duration::from_secs(30);

pub fn client() -> Result<reqwest::Client, AppError> {
    let user_agent = format!("{APP_NAME}/{}", env!("CARGO_PKG_VERSION"));
    Ok(reqwest::Client::builder()
        .user_agent(user_agent)
        .timeout(TIMEOUT)
        .build()?)
}
