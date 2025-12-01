use crate::common::utility_functions::ts_to_datetime;
use crate::{CLUSTER_STORAGE, IDL_RAW_DATA};
use anchor_lang::declare_program;
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_program::borsh::try_from_slice_unchecked;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use wasm_client_solana::SolanaRpcClient;

declare_program!(symbiosky_contract);

use symbiosky_contract::accounts::AuthorState;

#[derive(Props, PartialEq, Clone)]
pub struct AuthorStateProps {
    pub author_pubkey: String,
}

#[component]
pub fn AuthorStateView(props: AuthorStateProps) -> Element {
    let input_author = props.author_pubkey.clone();

    let url = CLUSTER_STORAGE
        .read()
        .active_cluster()
        .endpoint()
        .to_string();
    // Program ID
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = Pubkey::from_str_const(&parsed_idl.program_id().to_string());

    let mut proposal_resource = {
        let program_id = program_id.clone();
        let url = url.clone();

        use_resource(move || {
            let author = input_author.clone();
            let program_id = program_id.clone();
            let url = url.clone();

            async move {
                // ---- Parse author ----
                let author_pk =
                    Pubkey::from_str(&author).map_err(|_| "Invalid author pubkey".to_string())?;

                // ---- PDA ----
                let (pda, _) = Pubkey::find_program_address(
                    &[b"author_state", author_pk.as_ref()],
                    &program_id,
                );

                // ---- RPC ----
                let client = SolanaRpcClient::new(&url);
                let data = client
                    .get_account_data(&pda)
                    .await
                    .map_err(|e| e.to_string())?;

                let author_state_data = &data[8..]; // skip discriminator
                                                    // info!("Author_state: {:#?}", author_state_data);

                let author_state = try_from_slice_unchecked::<AuthorState>(author_state_data)
                    .map_err(|e| format!("Decode failed: {e}"));

                author_state
            }
        })
    };

    // Resource mirror
    let proposal_state = proposal_resource.read();
    rsx! {
        div { class: "p-6 max-w-2xl mx-auto space-y-4",

            // Header
            div { class: "flex items-center justify-between",
                h2 { class: "text-2xl font-semibold text-gray-900 dark:text-white",
                    "Author State"
                }

                // Refresh button
                button {
                    class: "ml-4 px-3 py-1.5 bg-indigo-600 hover:bg-indigo-700 text-white rounded-md shadow-sm focus:outline-none focus:ring-2 focus:ring-indigo-500",
                    onclick: move |_| {
                        proposal_resource.restart();
                    },
                    "Refresh"
                }
            }

            // Short description
            p { class: "text-sm text-gray-600 dark:text-gray-300",
                "Displays cached on-chain AuthorState for the given author (PDA: `author_state`)."
            }

            // Loading state
            if proposal_state.is_none() {
                div { class: "rounded-md p-4 bg-gray-50 dark:bg-gray-900 animate-pulse",
                    div { class: "h-4 bg-gray-200 dark:bg-gray-800 rounded w-3/5 mb-3" }
                    div { class: "h-3 bg-gray-200 dark:bg-gray-800 rounded w-4/5 mb-2" }
                    div { class: "h-3 bg-gray-200 dark:bg-gray-800 rounded w-2/5" }
                }
            }

            // If loaded
            if let Some(result) = proposal_state.clone() {
                match result {
                    Ok(a) => rsx! {
                        div { class: "grid grid-cols-1 gap-4",

                        // Author pubkey card
        

                            // Proposal id card
                            div { class: "p-4 bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-700 rounded-xl shadow-sm",

                                // Latest proposal submit time
                                // Final score

                                // Score updated at

                                h3 { class: "text-sm font-medium text-gray-700 dark:text-gray-200", "Author" }
                                p { class: "mt-1 text-sm break-all text-gray-900 dark:text-gray-100", "{a.author}" }
                            }
        
                            div { class: "p-4 bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-700 rounded-xl shadow-sm",
                                h3 { class: "text-sm font-medium text-gray-700 dark:text-gray-200", "Proposal ID" }
                                p { class: "mt-1 text-sm text-gray-900 dark:text-gray-100", "{a.proposal_id}" }
                            }
        
                            div { class: "p-4 bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-700 rounded-xl shadow-sm",
                                h3 { class: "text-sm font-medium text-gray-700 dark:text-gray-200",
                                    "Latest Proposal Submit Time"
                                }
                                p { class: "mt-1 text-sm text-gray-900 dark:text-gray-100",
                                    "{ a.latest_proposal_submit_time
                                                                .map(ts_to_datetime)
                                                                .unwrap_or_else(|| \"Not Set\".to_string()) }"
                                }
                            }
                            div { class: "p-4 bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-700 rounded-xl shadow-sm",
                                h3 { class: "text-sm font-medium text-gray-700 dark:text-gray-200", "Final Score" }
                                p { class: "mt-1 text-sm text-gray-900 dark:text-gray-100",
                                    "{ a.final_score.map(|v| v.to_string()).unwrap_or_else(|| \"Not Set\".to_string()) }"
                                }
                            }
        
                            div { class: "p-4 bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-700 rounded-xl shadow-sm",
                                h3 { class: "text-sm font-medium text-gray-700 dark:text-gray-200", "Score Updated At" }
                                p { class: "mt-1 text-sm text-gray-900 dark:text-gray-100",
                                    "{ a.score_updated_at.map(|t| t.to_string()).unwrap_or_else(|| \"Not Set\".to_string()) }"
                                }
                            }
        
        
                        }
                    },
                    Err(err) => rsx! {
                        div { class: "bg-red-50 dark:bg-red-900 border border-red-100 dark:border-red-800 text-red-700 dark:text-red-200 p-4 rounded-md",
                            strong { "Error: " }
                            span { "{err}" }
                        }
                    },
                }
            }
        }
    }
}
