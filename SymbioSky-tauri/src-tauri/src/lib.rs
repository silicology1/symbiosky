use bsky_sdk::BskyAgent;
use serde_json::{json, Value};
use tauri::async_runtime::spawn;
use tauri::AppHandle;
use tauri::Emitter;
use tauri::{Manager, State};
use tauri_plugin_store::StoreExt;
use tokio::io::{self, AsyncWriteExt};
use tokio::sync::Mutex;
use tokio_stream::StreamExt;

pub mod types;
pub use types::*;
pub mod ai;
pub mod feed;
pub mod jsrust;
pub mod login;

pub use login::login::hello;
pub use login::login_function::{login_and_store, restore_session};

// pub use database::db_functions::{create_schema, initialize_db};
pub struct SessionState(pub Mutex<Option<BskyAgent>>);

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(SessionState(Mutex::new(None)))
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            login_and_store,
            restore_session,
            hello,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
