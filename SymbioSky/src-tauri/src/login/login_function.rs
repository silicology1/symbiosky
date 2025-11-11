use crate::SessionState;
use bsky_sdk::agent::config::Config;
use bsky_sdk::BskyAgent;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::AppHandle;
use tauri::Emitter;
use tauri::{Manager, State};
use tauri_plugin_store::StoreExt;

#[tauri::command(rename_all = "snake_case")]
pub async fn login_and_store(
    app: AppHandle,
    state: State<'_, SessionState>,
    email: String,
    password: String,
) -> Result<(), String> {
    let agent = BskyAgent::builder()
        .build()
        .await
        .map_err(|e| format!("Failed to build agent: {}", e))?;

    agent
        .login(&email, &password)
        .await
        .map_err(|e| format!("Login failed: {}", e))?;

    // Convert session config to JSON
    let config = agent.to_config().await;

    // Use tauri-plugin-store to save the session
    let store = app.store("bsky_session.json").map_err(|e| e.to_string())?;
    let config_json = serde_json::to_value(&config).map_err(|e| e.to_string())?;
    store.set("session", config_json);
    store.save().map_err(|e| e.to_string())?;

    *state.0.lock().await = Some(agent);

    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub async fn restore_session(
    app: AppHandle,
    state: State<'_, SessionState>,
) -> Result<bool, String> {
    let store = app.store("bsky_session.json").map_err(|e| e.to_string())?;
    let maybe_value = store.get("session");

    if maybe_value.is_none() {
        return Ok(false);
    }

    let config_value = maybe_value.unwrap();
    let config: Config =
        serde_json::from_value(config_value).map_err(|e| format!("Invalid config: {}", e))?;

    let agent = BskyAgent::builder()
        .config(config)
        .build()
        .await
        .map_err(|e| format!("Failed to build agent: {}", e))?;

    match agent.api.com.atproto.server.get_session().await {
        Ok(_) => {
            *state.0.lock().await = Some(agent);
            Ok(true)
        }
        Err(_) => Ok(false),
    }
}
