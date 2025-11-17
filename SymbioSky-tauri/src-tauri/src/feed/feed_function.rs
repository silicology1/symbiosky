use crate::SessionState;
use serde::Serialize;
use tauri::AppHandle;
use tauri::State;
use tauri_plugin_store::StoreExt;

#[derive(Serialize)]
pub struct FeedItem {
    pub handle: String,
    pub text: String,
}

#[derive(Serialize)]
pub struct FeedResponse {
    pub items: Vec<FeedItem>,
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_feed(
    app: AppHandle,
    state: State<'_, SessionState>,
) -> Result<FeedResponse, String> {
    let store = app.store("bsky_session.json").map_err(|e| e.to_string())?;
    let maybe_value = store.get("session");
    // Return an error if session is missing
    if maybe_value.is_none() {
        return Err("Session not found. Please login first.".to_string());
    }

    let items = vec![];

    Ok(FeedResponse { items })
}
