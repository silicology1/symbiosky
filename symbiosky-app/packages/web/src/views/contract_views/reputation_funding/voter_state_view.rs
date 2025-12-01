use crate::common::utility_functions::format_sysky;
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

use symbiosky_contract::accounts::Voter;

#[derive(Props, PartialEq, Clone)]
pub struct ProposalProps {
    pub proposal_id: u64,
    pub author_pubkey: String,
    pub voter_pubkey: String,
}

#[component]
pub fn VoterDetails(props: ProposalProps) -> Element {
    // Input signals (user-editable)
    let input_author = props.author_pubkey.clone();
    let input_proposal_id = props.proposal_id.to_string();
    let input_voter = props.voter_pubkey.clone();

    let url = CLUSTER_STORAGE
        .read()
        .active_cluster()
        .endpoint()
        .to_string();

    // Program ID
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = Pubkey::from_str_const(&parsed_idl.program_id().to_string());

    // ================================================================
    // use_resource — runs whenever these dependencies change:
    // - input_author()
    // - input_proposal_id()
    // ================================================================
    let mut voter_resource = {
        let program_id = program_id.clone();
        let url = url.clone();

        use_resource(move || {
            let author = input_author.clone();
            let prop_id = input_proposal_id.clone();
            let voter = input_voter.clone();
            let program_id = program_id.clone();
            let url = url.clone();

            async move {
                // ---- Parse author ----
                let author_pk =
                    Pubkey::from_str(&author).map_err(|_| "Invalid author pubkey".to_string())?;

                let voter_pk =
                    Pubkey::from_str(&voter).map_err(|_| "Invalid author pubkey".to_string())?;

                // ---- Parse proposal id ----
                let proposal_id = prop_id
                    .parse::<u64>()
                    .map_err(|_| "Invalid proposal_id".to_string())?;

                // ---- PDA ----
                let (pda, _) = Pubkey::find_program_address(
                    &[
                        b"voter",
                        author_pk.as_ref(),
                        proposal_id.to_le_bytes().as_ref(),
                        voter_pk.as_ref(),
                    ],
                    &program_id,
                );

                // ---- RPC ----
                let client = SolanaRpcClient::new(&url);
                let data = client
                    .get_account_data(&pda)
                    .await
                    .map_err(|e| e.to_string())?;

                let voter_data = &data[8..]; // skip discriminator
                                             // info!("Proposal: {:#?}", data);

                let voter_state = try_from_slice_unchecked::<Voter>(voter_data)
                    .map_err(|e| format!("Decode failed: {e}"));

                voter_state
            }
        })
    };

    // Resource mirror
    let voter_state = voter_resource.read();

    rsx! {
        div { class: "p-6 max-w-3xl mx-auto space-y-6",

            div { class: "flex items-center justify-between",
                h2 { class: "text-2xl font-semibold text-gray-900 dark:text-white",
                    "Voter State"
                }

                button {
                    class: "px-3 py-1.5 bg-indigo-600 hover:bg-indigo-700
                                text-white rounded-md shadow focus:outline-none
                                focus:ring-2 focus:ring-indigo-500",
                    onclick: move |_| {
                        voter_resource.restart();
                    },
                    "Refresh"
                }
            }

            p { class: "text-sm text-gray-600 dark:text-gray-300",
                "Shows on-chain voter PDA state including locked tokens, convictions, unlock times, and vote record."
            }

            // Loading UI
            if voter_state.is_none() {
                div { class: "rounded-md p-4 bg-gray-50 dark:bg-gray-900 animate-pulse space-y-3",
                    div { class: "h-4 bg-gray-200 dark:bg-gray-800 rounded w-2/5" }
                    div { class: "h-3 bg-gray-200 dark:bg-gray-800 rounded w-4/5" }
                    div { class: "h-3 bg-gray-200 dark:bg-gray-800 rounded w-3/5" }
                }
            }

            if let Some(result) = voter_state.clone() {
                match result {
                    Ok(v) => rsx! {
                        div { class: "space-y-6",

                        // -----------------------------
                        // VOTED STATUS
                        // -----------------------------
        

                            // -----------------------------
                            // UNLOCK / LOCKED AMOUNTS LIST
                            // -----------------------------

                            // Vote Value

                            // Locked Amount

                            // Unlock Time

                            // Released?

                            // Conviction

                            div { class: "p-4 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-xl shadow-sm",
        
                                h3 { class: "text-sm font-medium text-gray-700 dark:text-gray-200", "Has Voted?" }
        
                                p { class: "mt-1 text-sm text-gray-900 dark:text-gray-100",
                                    {if v.voted { "Yes" } else { "No" }}
                                }
                            }
        
                            div { class: "space-y-4",
                                h3 { class: "text-lg font-semibold text-gray-900 dark:text-white", "Locked Token History" }
        
                                if v.unlock_time_locked_amount.is_empty() {
                                    div { class: "p-4 bg-gray-50 dark:bg-gray-800 text-gray-600 dark:text-gray-300 rounded-lg",
                                        "No locked amounts recorded."
                                    }
                                }
        
                                for entry in v.unlock_time_locked_amount.iter() {
                                    div { class: "p-4 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-xl shadow",
        
                                        div { class: "flex justify-between",
                                            span { class: "text-sm text-gray-600 dark:text-gray-300", "Vote Value" }
                                            span { class: "text-sm text-gray-900 dark:text-gray-100 font-medium",
                                                "{entry.vote}"
                                            }
                                        }
        
                                        div { class: "flex justify-between mt-2",
                                            span { class: "text-sm text-gray-600 dark:text-gray-300", "Locked Amount" }
                                            span { class: "text-sm text-gray-900 dark:text-gray-100 font-medium",
                                                "{format_sysky(entry.locked_amount)}"
                                            }
                                        }
        
                                        div { class: "flex justify-between mt-2",
                                            span { class: "text-sm text-gray-600 dark:text-gray-300", "Unlock Time" }
                                            span { class: "text-sm text-gray-900 dark:text-gray-100 font-medium",
                                                "{ ts_to_datetime(entry.unlock_time) }"
                                            }
                                        }
        
                                        div { class: "flex justify-between mt-2",
                                            span { class: "text-sm text-gray-600 dark:text-gray-300", "Released?" }
                                            span { class: "text-sm text-gray-900 dark:text-gray-100 font-medium",
                                                {if entry.lock_amount_released { "Yes" } else { "No" }}
                                            }
                                        }
        
                                        div { class: "flex justify-between mt-2",
                                            span { class: "text-sm text-gray-600 dark:text-gray-300", "Conviction" }
                                            span { class: "text-sm text-gray-900 dark:text-gray-100 font-medium",
                                                "{entry.conviction}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    Err(err) => rsx! {
                        div { class: "bg-red-50 dark:bg-red-900 border border-red-200
                                                            dark:border-red-800 text-red-700 dark:text-red-200 p-4 rounded-md",
                            strong { "Error: " }
                            span { "{err}" }
                        }
                    },
                }
            }
        }
    }
}
