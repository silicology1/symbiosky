use crate::{CLUSTER_STORAGE, IDL_RAW_DATA};
use anchor_lang::declare_program;
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_program::borsh::try_from_slice_unchecked;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use wasm_client_solana::SolanaRpcClient;

declare_program!(symbiosky_contract);

use symbiosky_contract::accounts::Scores;

#[derive(Props, PartialEq, Clone)]
pub struct ScoresProps {
    pub proposal_id: u64,
    pub author_pubkey: String,
}

#[component]
pub fn ScoresDetails(props: ScoresProps) -> Element {
    let input_author = props.author_pubkey.clone();
    let input_proposal_id = props.proposal_id.to_string();

    let url = CLUSTER_STORAGE
        .read()
        .active_cluster()
        .endpoint()
        .to_string();

    // Program ID from IDL
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = Pubkey::from_str_const(&parsed_idl.program_id().to_string());

    // ===================================================================
    // Load Scores PDA using use_resource
    // ===================================================================
    let mut scores_resource = {
        let program_id = program_id.clone();
        let url = url.clone();

        use_resource(move || {
            let author = input_author.clone();
            let prop_id = input_proposal_id.clone();
            let program_id = program_id.clone();
            let url = url.clone();

            async move {
                let author_pk =
                    Pubkey::from_str(&author).map_err(|_| "Invalid author pubkey".to_string())?;

                let proposal_id = prop_id
                    .parse::<u64>()
                    .map_err(|_| "Invalid proposal_id".to_string())?;

                // PDA
                let (pda, _) = Pubkey::find_program_address(
                    &[
                        b"scores",
                        author_pk.as_ref(),
                        proposal_id.to_le_bytes().as_ref(),
                    ],
                    &program_id,
                );

                // Fetch
                let client = SolanaRpcClient::new(&url);
                let data = client
                    .get_account_data(&pda)
                    .await
                    .map_err(|e| e.to_string())?;

                let scores_data = &data[8..]; // skip discriminator

                let state =
                    try_from_slice_unchecked::<Scores>(scores_data).map_err(|e| e.to_string())?;

                Ok::<Scores, String>(state)
            }
        })
    };

    let scores_state = scores_resource.read();

    rsx! {
        div { class: "p-6 w-full space-y-4",

            h2 { class: "text-2xl font-semibold dark:text-white", "Scores" }

            button {
                class: "px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg",
                onclick: move |_| scores_resource.restart(),
                "Refresh"
            }

            // Loading
            if scores_state.is_none() {
                div { class: "text-gray-600 dark:text-gray-300 animate-pulse", "Loading scores..." }
            }

            // Loaded
            if let Some(result) = scores_state.clone() {
                match result {
                    Ok(s) => rsx! {
                        div { class: "space-y-2 p-4 bg-gray-100 dark:bg-gray-800 rounded-xl shadow",

                            h3 { class: "font-semibold dark:text-white", "Vote Counts (0–10)" }

                            // Grid for 11 values
                            div { class: "grid grid-cols-1 gap-3",
                                {(0..11).map(|i| {
                                    rsx! {
                                        div { class: "p-3 bg-white dark:bg-gray-700 rounded-lg shadow",

                                            // Score label
                                            div {
                                                class: "text-sm font-medium dark:text-white",
                                                "Score {i}"
                                            }

                                            // Big number in separate row
                                            div {
                                                class: "text-base dark:text-gray-200 font-mono break-all text-right",
                                                "{s.counts[i]}"
                                            }
                                        }
                                    }
                                })}
                            }

                            div { class: "p-2 bg-gray-200 dark:bg-gray-700 rounded-lg text-gray-700 dark:text-gray-300 text-sm",
                                "Bump: {s.bump}"
                            }
                        }
                    },
                    Err(err) => rsx! {
                        div {
                            class: "bg-red-200 dark:bg-red-800 text-red-700 dark:text-red-200 p-4 rounded-lg",
                            "Error: {err}"
                        }
                    },
                }
            }
        }
    }
}
