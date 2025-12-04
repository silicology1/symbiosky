use crate::views::contract_views::reputation_funding::state_view::author_state_view::AuthorStateView;
use dioxus::prelude::*;

#[component]
pub fn AuthorStateViewForm() -> Element {
    // User-entered values
    let mut author_pubkey = use_signal(|| "".to_string());

    // Values actually passed to child component
    let mut submitted_author = use_signal(|| None as Option<String>);

    rsx! {
        div { class: "p-6 max-w-xl mx-auto space-y-6",

            h2 { class: "text-2xl font-semibold dark:text-white", "Lookup Author State" }

            // ===========================
            // Form
            // ===========================
            form {
                class: "space-y-4",
                onsubmit: move |evt| {
                    evt.prevent_default();

                    submitted_author.set(Some(author_pubkey()));

                },

                // ---- Author Pubkey ----
                div { class: "flex flex-col space-y-1",
                    label { class: "text-gray-700 dark:text-gray-300", "Author Pubkey" }
                    input {
                        class: "px-3 py-2 border rounded-lg bg-white dark:bg-gray-900 dark:text-white",
                        value: "{author_pubkey}",
                        oninput: move |ev| author_pubkey.set(ev.value()),
                    }
                }



                button {
                    r#type: "submit",
                    class: "px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg",
                    "Author State View"
                }
            }

            // ===========================
            // Child Component
            // Render only after submit
            // ===========================
            if let Some(a) = submitted_author() {
                div { class: "mt-8",
                    AuthorStateView { author_pubkey: a }
                }
            }
        }
    }
}
