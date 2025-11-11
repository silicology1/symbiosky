use serde_json::json;
use serde_json::Value;
use std::sync::Arc;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

#[tauri::command(rename_all = "snake_case")]
pub async fn login(app: AppHandle, handle: String, password: String) -> Result<String, String> {
    Ok(format!("Login successful"))
}
