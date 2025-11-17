use crate::jsrust::namespace_fn::{call_js_function, call_js_function_with_args};
use boa_engine::{js_string, JsValue};
use serde_json::json;
use serde_json::Value;
use std::sync::Arc;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

#[tauri::command(rename_all = "snake_case")]
pub async fn hello() -> Result<String, String> {
    let result = call_js_function("helloWorld")?;

    Ok(result.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_feed_from_session(
    app: AppHandle,
    session_json: String,
    limit: Option<u32>,
    cursor: Option<String>,
) -> Result<String, String> {
    let args = vec![
        // Convert Rust String → Boa String
        JsValue::new(js_string!(session_json)),
        JsValue::new(limit.unwrap_or(30) as f64),
        match cursor {
            Some(c) => JsValue::new(js_string!(c)),
            None => JsValue::null(), // ✅ correct null
        },
    ];

    let result = call_js_function_with_args("getFeedFromSession", args)?;
    Ok(result.display().to_string())
}
