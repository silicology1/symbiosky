use crate::views::contract_views::reputation_funding::reputation_score::ReputationScore;
use dioxus::prelude::*;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[component]
pub fn ReputationScoreForm() -> Element {
    let mut author = use_signal(|| "".to_string());
    let mut proposal_id = use_signal(|| 0u64);
    let mut parsed_pubkey = use_signal(|| None as Option<Pubkey>);

    let mut submitted = use_signal(|| false);
    let mut author_error = use_signal(|| "".to_string());

    rsx! {
        div {
            class: "
                max-w-xl mx-auto mt-10 p-8 rounded-2xl shadow-xl border
                bg-white/70 backdrop-blur-sm
                dark:bg-gray-900/60 dark:border-gray-700
            ",

            h2 { class: "text-2xl font-bold mb-6 dark:text-white",
                "Reputation Score"
            }

            // -------- Author --------
            div { class: "space-y-1 mb-4",
                label { class: "font-medium dark:text-gray-300 text-gray-700",
                    "Author Pubkey"
                }
                input {
                    r#type: "text",
                    value: author(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        *author.write() = ev.value();
                        *author_error.write() = "".to_string();
                        *parsed_pubkey.write() = None;
                    },
                }

                // Error message
                if !author_error().is_empty() {
                    div {
                        class: "
                            mt-2 p-3 rounded-xl border border-red-600
                            bg-red-600/10 text-red-700 dark:text-red-400
                            dark:border-red-500 dark:bg-red-900/30
                        ",
                        "{author_error()}"
                    }
                }
            }

            // -------- Proposal ID --------
            div { class: "space-y-1 mb-6",
                label { class: "font-medium dark:text-gray-300 text-gray-700",
                    "Proposal ID"
                }
                input {
                    r#type: "number",
                    value: proposal_id(),
                    class: "
                        w-full p-3 rounded-xl border
                        bg-gray-50 dark:bg-gray-800
                        text-gray-900 dark:text-gray-100
                        border-gray-300 dark:border-gray-700
                        focus:ring-2 focus:ring-blue-500/50
                        outline-none transition
                    ",
                    oninput: move |ev| {
                        if let Ok(num) = ev.value().parse::<u64>() {
                            *proposal_id.write() = num;
                        }
                    },
                }
            }

            // ----- Submit button -----
            button {
                class: "
                    w-full py-3 rounded-xl font-semibold
                    bg-blue-600 hover:bg-blue-700
                    text-white dark:bg-blue-500 dark:hover:bg-blue-600
                    transition
                ",
                onclick: move |_| {
                    // Try parsing Pubkey
                    match Pubkey::from_str(&author()) {
                        Ok(pk) => {
                            *parsed_pubkey.write() = Some(pk);
                            *submitted.write() = true;
                        }
                        Err(_) => {
                            *author_error.write() =
                                "❌ Invalid Pubkey format".to_string();
                            *submitted.write() = false;
                            *parsed_pubkey.write() = None;
                        }
                    }
                },
                "Check Reputation"
            }

            // ---------- Render reputation score section ----------
            if submitted() {
                if let Some(pubkey) = parsed_pubkey() {
                    div { class: "mt-8",
                        ReputationScore {
                            author: pubkey,
                            proposal_id: proposal_id(),
                        }
                    }
                }
            }
        }
    }
}
