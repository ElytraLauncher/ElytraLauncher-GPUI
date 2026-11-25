//! 第三方 Yggdrasil（authlib-injector）登录。

use crate::core::download::UA;
use crate::core::game::launch::offline_uuid;
use rust_i18n::t;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExternalAccount {
    pub api_url: String,
    pub server_name: String,
    pub username: String,
    pub uuid: String,
    #[serde(default)]
    pub access_token: String,
}

#[derive(Deserialize)]
struct AuthResponse {
    #[serde(rename = "accessToken")]
    access_token: String,
    #[serde(rename = "selectedProfile")]
    selected_profile: Option<Profile>,
}

#[derive(Deserialize)]
struct Profile {
    id: String,
    name: String,
}

/// 调用皮肤站 `authserver/authenticate`，返回账号资料。
pub fn authenticate(
    api_url: &str,
    server_name: &str,
    username: &str,
    password: &str,
) -> Result<ExternalAccount, String> {
    let base = api_url.trim_end_matches('/');
    let url = format!("{base}/authserver/authenticate");
    let client_token = offline_uuid(username);
    let body = serde_json::json!({
        "agent": {"name": "Minecraft", "version": 1},
        "username": username,
        "password": password,
        "clientToken": client_token,
        "requestUser": true,
    });
    let mut response = ureq::post(&url)
        .header("User-Agent", UA)
        .send_json(&body)
        .map_err(|error| format!("{}\n{error}", t!("errors.external.request")))?;
    let auth: AuthResponse = response
        .body_mut()
        .read_json()
        .map_err(|error| format!("{}\n{error}", t!("errors.external.response")))?;
    let profile = auth
        .selected_profile
        .ok_or_else(|| t!("errors.external.noProfile").to_string())?;
    Ok(ExternalAccount {
        api_url: base.to_string(),
        server_name: server_name.to_string(),
        username: profile.name,
        uuid: profile.id,
        access_token: auth.access_token,
    })
}
