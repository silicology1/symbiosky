use crate::components::navigation::nav::Nav;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn invoke_without_args(cmd: &str) -> JsValue;
}

#[derive(Serialize, Deserialize)]
struct LoginArgs {
    email: String,
    password: String,
}

#[component]
pub fn LoginForm() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (status, set_status) = signal(String::new());
    let (is_loading, set_is_loading) = signal(false);

    // Submit handler
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let email_val = email.get();
        let password_val = password.get();

        if email_val.is_empty() || password_val.is_empty() {
            set_status.set("⚠️ Please enter both email and password.".into());
            return;
        }

        set_is_loading.set(true);
        set_status.set("🔄 Logging in...".into());

        spawn_local(async move {
            let args = serde_wasm_bindgen::to_value(&LoginArgs {
                email: email_val,
                password: password_val,
            })
            .unwrap();

            let result = invoke("login_and_store", args).await;

            if let Some(err) = result.as_string() {
                set_status.set(format!("❌ Login failed: {}", err));
            } else {
                set_status.set("✅ Logged in successfully!".into());
            }

            set_is_loading.set(false);
        });
    };

    // Auto-restore session on mount
    leptos::task::spawn_local(async move {
        let result = invoke_without_args("restore_session").await;
        if let Some(val) = result.as_bool() {
            if val {
                web_sys::console::log_1(&"Session restored successfully".into());
                set_status.set("Session restored successfully".into());
            }
        }
    });

    view! {
        <main>
            <Nav />
            <div class="min-h-screen flex items-center justify-center
                 bg-gray-100 dark:bg-gray-900
                 text-gray-900 dark:text-gray-100
                 transition-colors duration-300">

                <form
                    class="bg-white dark:bg-gray-800 p-8 rounded-2xl shadow-xl
                         w-full max-w-md border border-gray-200 dark:border-gray-700
                         transition-colors duration-300"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        set_is_loading.set(true);
                        leptos::logging::log!("Login clicked");
                        on_submit(ev);
                        set_is_loading.set(false);
                    }
                >
                    <h2 class="text-2xl font-bold mb-6 text-center text-indigo-600 dark:text-indigo-400">
                        "Welcome Back"
                    </h2>

                    <div class="space-y-4">
                        // --- Email Input ---
                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                                "Bluesky Id"
                            </label>
                            <input
                                placeholder="you.bsky.social"
                                class="w-full appearance-none px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600
                                     bg-gray-50 dark:bg-gray-700 text-gray-900 dark:text-gray-100
                                     focus:ring-2 focus:ring-indigo-500 outline-none"
                                // 👇 FIX: Use move || email.get() instead of email directly
                                prop:value=move || email.get()
                                on:input=move |ev| set_email.set(event_target_value(&ev))
                            />
                        </div>

                        // --- Password Input ---
                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                                "Password"
                            </label>
                            <input
                                type="password"
                                placeholder="••••••••"
                                class="w-full appearance-none px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600
                                     bg-gray-50 dark:bg-gray-700 text-gray-900 dark:text-gray-100
                                     focus:ring-2 focus:ring-indigo-500 outline-none"
                                prop:value=move || password.get()
                                on:input=move |ev| set_password.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <button
                        type="submit"
                        class="mt-6 w-full bg-indigo-600 hover:bg-indigo-700 dark:bg-indigo-500 dark:hover:bg-indigo-600
                         text-white font-semibold py-2 px-4 rounded-lg transition-colors duration-300 disabled:opacity-50"
                        disabled=move || is_loading.get()
                    >
                        {move || if is_loading.get() { "Loading..." } else { "Login" }}
                    </button>

                    <p class="mt-4 text-center text-sm text-gray-600 dark:text-gray-400">
                        {move || status.get()}
                    </p>
                </form>
            </div>
        </main>
    }
}
