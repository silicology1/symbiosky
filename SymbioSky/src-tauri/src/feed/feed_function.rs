use crate::SessionState;
use atrium_api::types::string::Handle;
use atrium_api::types::CidLink;
use atrium_api::types::LimitedNonZeroU8;
use bsky_sdk::{moderation::decision::DecisionContext, BskyAgent};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct FeedItem {
    pub cid: String,
    pub text: String,
    pub author: String,
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_feed(state: State<'_, SessionState>) -> Result<Vec<FeedItem>, String> {
    let Some(agent) = &*state.0.lock().await else {
        return Err("No active session found".into());
    };

    // Get moderation context
    let preferences = agent
        .get_preferences(true)
        .await
        .map_err(|e| e.to_string())?;
    let moderator = agent
        .moderator(&preferences)
        .await
        .map_err(|e| e.to_string())?;

    // ✅ Fixed: `limit` expects `LimitedNonZeroU8<100>`
    let output = agent
        .api
        .app
        .bsky
        .feed
        .get_timeline(
            atrium_api::app::bsky::feed::get_timeline::ParametersData {
                algorithm: None,
                cursor: None,
                limit: None,
            }
            .into(),
        )
        .await
        .map_err(|e| e.to_string())?;

    let mut items = vec![];

    Ok(items)
}
