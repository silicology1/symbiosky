use crate::components::navigation::nav::Nav;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::console;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn invoke_without_args(cmd: &str) -> JsValue;
}
#[component]
pub fn HelloWorld() -> impl IntoView {
    // Reactive signal to store the result
    let (message, set_message) = signal(String::from(""));

    // Handle button click to call the Tauri command
    let on_click = move |_| {
        spawn_local(async move {
            // Call the backend Tauri command: hello()
            let result = invoke_without_args("hello").await;

            // Convert JsValue -> String
            let result_str = result.as_string().unwrap_or("Failed to get result".into());
            console::log_1(&JsValue::from_str(&format!(
                "Result from Rust: {}",
                result_str
            )));

            set_message.set(result_str);
        });
    };

    view! {
        <>
            <Nav />
            <div class="p-6 text-center bg-gray-50 text-gray-800 dark:bg-gray-900 dark:text-gray-100 min-h-screen transition-colors duration-300">
                <h1 class="text-2xl font-semibold mb-4 text-gray-900 dark:text-gray-100">
                    "Leptos ↔ Tauri Example"
                </h1>

                <button
                    class="px-4 py-2 bg-blue-500 text-white rounded-lg shadow-md hover:bg-blue-600 dark:bg-blue-600 dark:hover:bg-blue-700 transition-colors duration-200"
                    on:click=on_click
                >
                    "Call Hello from Rust"
                </button>

                <p class="mt-6 text-gray-700 dark:text-gray-300">
                    {move || {
                        if message.get().is_empty() {
                            "Click the button to invoke the Rust command.".to_string()
                        } else {
                            format!("Rust says: {}", message.get())
                        }
                    }}
                </p>
            </div>
        </>
    }
}
