use crate::views::contract_views::reputation_funding::proposal_details_view::ProposalDetails;
use dioxus::prelude::*;

#[component]
pub fn ProposalDetailsViewForm() -> Element {
    // User-entered values
    let mut author_pubkey = use_signal(|| "".to_string());
    let mut proposal_id = use_signal(|| "".to_string());

    // Values actually passed to child component
    let mut submitted_author = use_signal(|| None as Option<String>);
    let mut submitted_prop_id = use_signal(|| None as Option<u64>);

    rsx! {
        div { class: "p-6 max-w-xl mx-auto space-y-6",

            h2 { class: "text-2xl font-semibold dark:text-white",
                "Lookup Proposal"
            }

            // ===========================
            // Form
            // ===========================
            form {
                class: "space-y-4",
                onsubmit: move |evt| {
                    evt.prevent_default();

                    // Validate proposal_id
                    let parsed = proposal_id()
                        .parse::<u64>()
                        .ok();

                    if let Some(valid_id) = parsed {
                        submitted_author.set(Some(author_pubkey()));
                        submitted_prop_id.set(Some(valid_id));
                    }
                },

                // ---- Author Pubkey ----
                div { class: "flex flex-col space-y-1",
                    label { class: "text-gray-700 dark:text-gray-300", "Author Pubkey" }
                    input {
                        class: "px-3 py-2 border rounded-lg bg-white dark:bg-gray-900 dark:text-white",
                        value: "{author_pubkey}",
                        oninput: move |ev| author_pubkey.set(ev.value())
                    }
                }

                // ---- Proposal ID ----
                div { class: "flex flex-col space-y-1",
                    label { class: "text-gray-700 dark:text-gray-300", "Proposal ID" }
                    input {
                        r#type: "number",
                        class: "px-3 py-2 border rounded-lg bg-white dark:bg-gray-900 dark:text-white",
                        value: "{proposal_id}",
                        oninput: move |ev| proposal_id.set(ev.value())
                    }
                }

                button {
                    r#type: "submit",
                    class: "px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg",
                    "Load Proposal"
                }
            }

            // ===========================
            // Child Component
            // Render only after submit
            // ===========================
            if let (Some(a), Some(p)) = (submitted_author(), submitted_prop_id()) {
                div { class: "mt-8",
                    ProposalDetails {
                        proposal_id: p,
                        author_pubkey: a
                    }
                }
            }
        }
    }
}
