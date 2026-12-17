//! Microsoft device code login, then Xbox Live, XSTS and Minecraft services.

use std::time::Duration;

use reqwest::{Client, RequestBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Account, AccountKind};
use crate::error::AppError;

pub const CLIENT_ID: Option<&str> = option_env!("MS_CLIENT_ID");

const SCOPE: &str = "XboxLive.signin offline_access";
const DEVICE_CODE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBOX_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MINECRAFT_LOGIN_URL: &str =
    "https://api.minecraftservices.com/authentication/login_with_xbox";
const ENTITLEMENTS_URL: &str = "https://api.minecraftservices.com/entitlements/mcstore";
const PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

/// What the user has to type on Microsoft's website.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeviceCode {
    pub user_code: String,
    pub verification_uri: String,
    #[serde(skip_serializing)]
    pub device_code: String,
    #[serde(skip_serializing)]
    pub interval: u64,
    #[serde(skip_serializing)]
    pub expires_in: u64,
}

#[derive(Deserialize)]
struct MicrosoftToken {
    access_token: String,
    refresh_token: String,
}

pub struct Login {
    pub account: Account,
    pub refresh_token: String,
}

fn client_id() -> Result<&'static str, AppError> {
    CLIENT_ID.ok_or_else(|| {
        AppError::Invalid("This build has no Microsoft client ID (MS_CLIENT_ID).".into())
    })
}

/// Step 1: ask Microsoft for a code the user can enter in the browser.
pub async fn request_device_code(http: &Client) -> Result<DeviceCode, AppError> {
    let request = http
        .post(DEVICE_CODE_URL)
        .form(&[("client_id", client_id()?), ("scope", SCOPE)]);
    read_json(request, "Microsoft").await
}

/// Step 2: wait until the user has entered the code. Stops when `cancelled` returns true.
pub async fn wait_for_login(
    http: &Client,
    code: &DeviceCode,
    cancelled: impl Fn() -> bool,
) -> Result<Login, AppError> {
    let mut interval = Duration::from_secs(code.interval.max(1));
    let mut waited = Duration::ZERO;
    while waited < Duration::from_secs(code.expires_in) {
        tokio::time::sleep(interval).await;
        waited += interval;
        if cancelled() {
            break;
        }
        let form = [
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", client_id()?),
            ("device_code", code.device_code.as_str()),
        ];
        let body: Value = http
            .post(TOKEN_URL)
            .form(&form)
            .send()
            .await?
            .json()
            .await?;
        match body["error"].as_str() {
            Some("authorization_pending") => continue,
            Some("slow_down") => interval += Duration::from_secs(5),
            Some("authorization_declined") => {
                return Err(AppError::Invalid("The login was declined.".into()))
            }
            Some(_) => break,
            None => return finish_login(http, serde_json::from_value(body)?).await,
        }
    }
    Err(AppError::Invalid(
        "The login code expired. Start the login again.".into(),
    ))
}

/// Gets a fresh Minecraft token. Returns it with the refresh token to store for next time.
pub async fn refresh(http: &Client, refresh_token: &str) -> Result<(String, String), AppError> {
    let form = [
        ("grant_type", "refresh_token"),
        ("client_id", client_id()?),
        ("refresh_token", refresh_token),
        ("scope", SCOPE),
    ];
    let response = http.post(TOKEN_URL).form(&form).send().await?;
    if response.status().is_client_error() {
        return Err(AppError::Invalid(
            "The Microsoft login expired. Remove the account and sign in again.".into(),
        ));
    }
    let microsoft: MicrosoftToken = response.error_for_status()?.json().await?;
    let minecraft = minecraft_token(http, &microsoft.access_token).await?;
    Ok((minecraft, microsoft.refresh_token))
}

/// Steps 3 to 7: trade the Microsoft token for the Minecraft profile.
async fn finish_login(http: &Client, microsoft: MicrosoftToken) -> Result<Login, AppError> {
    let minecraft_token = minecraft_token(http, &microsoft.access_token).await?;

    let request = http.get(ENTITLEMENTS_URL).bearer_auth(&minecraft_token);
    let entitlements: Value = read_json(request, "Minecraft services").await?;
    if entitlements["items"].as_array().is_none_or(Vec::is_empty) {
        return Err(AppError::Invalid(
            "This Microsoft account does not own Minecraft: Java Edition.".into(),
        ));
    }

    let request = http.get(PROFILE_URL).bearer_auth(&minecraft_token);
    let profile: Value = read_json(request, "Minecraft profile").await?;
    let (Some(id), Some(name)) = (profile["id"].as_str(), profile["name"].as_str()) else {
        return Err(AppError::Invalid(
            "This account has no Minecraft player name yet. Create one on minecraft.net.".into(),
        ));
    };
    let id = uuid::Uuid::try_parse(id)
        .map_err(|_| AppError::Invalid("Minecraft sent an invalid profile ID.".into()))?;

    Ok(Login {
        account: Account::new(id.to_string(), AccountKind::Microsoft, name.to_string()),
        refresh_token: microsoft.refresh_token,
    })
}

async fn minecraft_token(http: &Client, microsoft_token: &str) -> Result<String, AppError> {
    let xbox_body = json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={microsoft_token}"),
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT",
    });
    let xbox: Value = read_json(http.post(XBOX_URL).json(&xbox_body), "Xbox Live").await?;
    let user_hash = text(&xbox["DisplayClaims"]["xui"][0]["uhs"], "Xbox Live")?;

    let xsts_body = json!({
        "Properties": { "SandboxId": "RETAIL", "UserTokens": [text(&xbox["Token"], "Xbox Live")?] },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT",
    });
    let response = http.post(XSTS_URL).json(&xsts_body).send().await?;
    let status = response.status();
    let xsts: Value = response.json().await?;
    if !status.is_success() {
        return Err(AppError::Invalid(xsts_message(xsts["XErr"].as_u64())));
    }
    let identity = format!("XBL3.0 x={user_hash};{}", text(&xsts["Token"], "XSTS")?);

    let request = http
        .post(MINECRAFT_LOGIN_URL)
        .json(&json!({ "identityToken": identity }));
    let response = request.send().await?;
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Err(AppError::Invalid(
            "Microsoft has not yet approved this client ID for Minecraft.".into(),
        ));
    }
    let minecraft: Value = response.error_for_status()?.json().await?;
    text(&minecraft["access_token"], "Minecraft services")
}

fn xsts_message(code: Option<u64>) -> String {
    match code {
        Some(2148916233) => "This Microsoft account has no Xbox profile. Create one on xbox.com.",
        Some(2148916238) => "Child accounts must first be added to a Microsoft family group.",
        _ => "Xbox Live refused the login.",
    }
    .to_string()
}

fn text(value: &Value, service: &str) -> Result<String, AppError> {
    value
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| AppError::Invalid(format!("{service} sent an unexpected answer.")))
}

async fn read_json<T: serde::de::DeserializeOwned>(
    request: RequestBuilder,
    service: &str,
) -> Result<T, AppError> {
    let response = request.send().await?;
    let status = response.status();
    if status.is_client_error() && status != reqwest::StatusCode::NOT_FOUND {
        return Err(AppError::Invalid(format!(
            "{service} rejected the request ({status})."
        )));
    }
    Ok(response.json().await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_xbox_errors_are_explained() {
        assert!(xsts_message(Some(2148916233)).contains("Xbox profile"));
        assert!(xsts_message(None).contains("refused"));
    }
}
