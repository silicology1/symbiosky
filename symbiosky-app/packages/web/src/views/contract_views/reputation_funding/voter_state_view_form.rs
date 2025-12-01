use crate::views::contract_views::reputation_funding::voter_state_view::VoterDetails;
use dioxus::prelude::*;

#[component]
pub fn VoterStateViewForm() -> Element {
    // User-entered values
    let mut author_pubkey = use_signal(|| "".to_string());
    let mut voter_pubkey = use_signal(|| "".to_string());
    let mut proposal_id = use_signal(|| "".to_string());

    // Submitted values (passed to child)
    let mut submitted_author = use_signal(|| None as Option<String>);
    let mut submitted_voter = use_signal(|| None as Option<String>);
    let mut submitted_prop_id = use_signal(|| None as Option<u64>);

    rsx! {
        div { class: "p-6 max-w-xl mx-auto space-y-6",

            h2 { class: "text-2xl font-semibold dark:text-white", "Lookup Voter Details" }

            form {
                class: "space-y-4",

                onsubmit: move |evt| {
                    evt.prevent_default();

                    if let Ok(valid_id) = proposal_id().parse::<u64>() {
                        submitted_author.set(Some(author_pubkey()));
                        submitted_voter.set(Some(voter_pubkey()));
                        submitted_prop_id.set(Some(valid_id));
                    }
                },

                // ---- Author Pubkey ----
                div { class: "flex flex-col space-y-1",
                    label { class: "text-gray-700 dark:text-gray-300", "Author Pubkey" }
                    input {
                        class: "px-3 py-2 border rounded-lg bg-white dark:bg-gray-900 dark:text-white",
                        value: "{author_pubkey()}",
                        oninput: move |ev| author_pubkey.set(ev.value()),
                    }
                }

                // ---- Proposal ID ----
                div { class: "flex flex-col space-y-1",
                    label { class: "text-gray-700 dark:text-gray-300", "Proposal ID" }
                    input {
                        r#type: "number",
                        class: "px-3 py-2 border rounded-lg bg-white dark:bg-gray-900 dark:text-white",
                        value: "{proposal_id()}",
                        oninput: move |ev| proposal_id.set(ev.value()),
                    }
                }

                // ---- Voter Pubkey ----
                div { class: "flex flex-col space-y-1",
                    label { class: "text-gray-700 dark:text-gray-300", "Voter Pubkey" }
                    input {
                        class: "px-3 py-2 border rounded-lg bg-white dark:bg-gray-900 dark:text-white",
                        value: "{voter_pubkey()}",
                        oninput: move |ev| voter_pubkey.set(ev.value()),
                    }
                }



                button {
                    r#type: "submit",
                    class: "px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg",
                    "Load Voter Details"
                }
            }

            // =====================================
            // Render Child Component After Submit
            // =====================================
            if let (Some(a), Some(v), Some(p)) = (
                submitted_author(),
                submitted_voter(),
                submitted_prop_id(),
            )
            {
                div { class: "mt-8",
                    VoterDetails { proposal_id: p, author_pubkey: a, voter_pubkey: v }
                }
            }
        }
    }
}
