//! The signed-in player's skin and capes on Minecraft services.

use reqwest::multipart::{Form, Part};
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::Deserialize;
use serde_json::json;

use super::Variant;
use crate::error::AppError;

const PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
const SKINS_URL: &str = "https://api.minecraftservices.com/minecraft/profile/skins";
const ACTIVE_SKIN_URL: &str = "https://api.minecraftservices.com/minecraft/profile/skins/active";
const ACTIVE_CAPE_URL: &str = "https://api.minecraftservices.com/minecraft/profile/capes/active";
const ACTIVE: &str = "ACTIVE";

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub skins: Vec<ProfileSkin>,
    pub capes: Vec<ProfileCape>,
}

#[derive(Debug, Deserialize)]
pub struct ProfileSkin {
    pub state: String,
    pub url: String,
    #[serde(default)]
    pub variant: String,
}

#[derive(Debug, Deserialize)]
pub struct ProfileCape {
    pub id: String,
    pub state: String,
    pub url: String,
    #[serde(default)]
    pub alias: String,
}

impl Profile {
    /// The skin the player wears now.
    pub fn active_skin(&self) -> Option<&ProfileSkin> {
        self.skins.iter().find(|skin| skin.state == ACTIVE)
    }
}

impl ProfileSkin {
    pub fn arm_variant(&self) -> Variant {
        if self.variant.eq_ignore_ascii_case("slim") {
            Variant::Slim
        } else {
            Variant::Classic
        }
    }
}

impl ProfileCape {
    pub fn is_active(&self) -> bool {
        self.state == ACTIVE
    }
}

async fn send(request: RequestBuilder) -> Result<reqwest::Response, AppError> {
    let response = request.send().await?;
    let status = response.status();
    if status == StatusCode::TOO_MANY_REQUESTS {
        return Err(AppError::Invalid(
            "Mojang gets too many requests. Wait a minute and try again.".into(),
        ));
    }
    if status == StatusCode::UNAUTHORIZED {
        return Err(AppError::Unauthorized);
    }
    if !status.is_success() {
        return Err(AppError::Invalid(format!(
            "Minecraft services rejected the request ({status}). Try again, or sign in again."
        )));
    }
    Ok(response)
}

pub async fn profile(http: &Client, token: &str) -> Result<Profile, AppError> {
    let request = http.get(PROFILE_URL).bearer_auth(token);
    Ok(send(request).await?.json().await?)
}

fn upload_request(
    http: &Client,
    token: &str,
    variant: Variant,
    png: Vec<u8>,
) -> Result<RequestBuilder, AppError> {
    let file = Part::bytes(png)
        .file_name("skin.png")
        .mime_str("image/png")?;
    let form = Form::new()
        .text("variant", variant.as_str())
        .part("file", file);
    Ok(http.post(SKINS_URL).bearer_auth(token).multipart(form))
}

/// Uploads and wears a skin. Returns the new profile.
pub async fn upload(
    http: &Client,
    token: &str,
    variant: Variant,
    png: Vec<u8>,
) -> Result<Profile, AppError> {
    let request = upload_request(http, token, variant, png)?;
    Ok(send(request).await?.json().await?)
}

/// Goes back to the default skin.
pub async fn reset(http: &Client, token: &str) -> Result<(), AppError> {
    send(http.delete(ACTIVE_SKIN_URL).bearer_auth(token)).await?;
    Ok(())
}

fn cape_request(http: &Client, token: &str, cape_id: Option<&str>) -> RequestBuilder {
    match cape_id {
        Some(id) => http.put(ACTIVE_CAPE_URL).json(&json!({ "capeId": id })),
        None => http.delete(ACTIVE_CAPE_URL),
    }
    .bearer_auth(token)
}

/// Wears the given cape, or hides it with `None`.
pub async fn select_cape(http: &Client, token: &str, id: Option<&str>) -> Result<(), AppError> {
    send(cape_request(http, token, id)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use reqwest::Method;

    use super::*;

    #[test]
    fn upload_is_a_multipart_post_with_the_token() {
        let request = upload_request(&Client::new(), "secret", Variant::Slim, vec![1])
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(request.method(), Method::POST);
        assert_eq!(request.url().as_str(), SKINS_URL);
        assert_eq!(request.headers()["authorization"], "Bearer secret");
        let kind = request.headers()["content-type"].to_str().unwrap();
        assert!(kind.starts_with("multipart/form-data"));
    }

    #[test]
    fn capes_are_put_or_deleted() {
        let http = Client::new();
        let put = cape_request(&http, "t", Some("c1")).build().unwrap();
        assert_eq!(put.method(), Method::PUT);
        let body = put.body().and_then(|body| body.as_bytes()).unwrap();
        assert_eq!(body, br#"{"capeId":"c1"}"#);
        let delete = cape_request(&http, "t", None).build().unwrap();
        assert_eq!(delete.method(), Method::DELETE);
        assert_eq!(delete.url().as_str(), ACTIVE_CAPE_URL);
    }

    #[test]
    fn the_active_skin_is_picked_from_the_profile() {
        let profile: Profile = serde_json::from_value(json!({
            "id": "x",
            "skins": [
                { "state": "INACTIVE", "url": "a", "variant": "CLASSIC" },
                { "state": "ACTIVE", "url": "b", "variant": "SLIM" },
            ],
        }))
        .unwrap();
        let skin = profile.active_skin().unwrap();
        assert_eq!(
            (skin.url.as_str(), skin.arm_variant()),
            ("b", Variant::Slim)
        );
        assert!(profile.capes.is_empty());
    }
}
