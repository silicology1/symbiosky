use crate::{CLUSTER_STORAGE, IDL_RAW_DATA};
use anchor_lang::declare_program;
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_program::borsh::try_from_slice_unchecked;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use wasm_client_solana::SolanaRpcClient;

declare_program!(symbiosky_contract);

use symbiosky_contract::accounts::Proposal;

#[derive(Props, PartialEq, Clone)]
pub struct ProposalProps {
    pub proposal_id: u64,
    pub author_pubkey: String,
}

#[component]
pub fn ProposalDetails(props: ProposalProps) -> Element {
    // Input signals (user-editable)
    let input_author = props.author_pubkey.clone();
    let input_proposal_id = props.proposal_id.to_string();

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
    let mut proposal_resource = {
        let program_id = program_id.clone();
        let url = url.clone();

        use_resource(move || {
            let author = input_author.clone();
            let prop_id = input_proposal_id.clone();
            let program_id = program_id.clone();
            let url = url.clone();

            async move {
                // ---- Parse author ----
                let author_pk =
                    Pubkey::from_str(&author).map_err(|_| "Invalid author pubkey".to_string())?;

                // ---- Parse proposal id ----
                let proposal_id = prop_id
                    .parse::<u64>()
                    .map_err(|_| "Invalid proposal_id".to_string())?;

                // ---- PDA ----
                let (pda, _) = Pubkey::find_program_address(
                    &[
                        b"proposal",
                        author_pk.as_ref(),
                        &proposal_id.to_le_bytes().as_ref(),
                    ],
                    &program_id,
                );

                // ---- RPC ----
                let client = SolanaRpcClient::new(&url);
                let data = client
                    .get_account_data(&pda)
                    .await
                    .map_err(|e| e.to_string())?;

                let proposal_data = &data[8..]; // skip discriminator
                                                // info!("Proposal: {:#?}", data);

                let proposal_state = try_from_slice_unchecked::<Proposal>(proposal_data)
                    .map_err(|e| format!("Decode failed: {e}"));

                proposal_state
            }
        })
    };

    // Resource mirror
    let proposal_state = proposal_resource.read();

    rsx! {
        div { class: "p-6 max-w-2xl mx-auto space-y-4",

            h2 { class: "text-2xl font-semibold dark:text-white", "Proposal Details" }

            // 🔥 Refresh Button
            button {
                class: "px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg",
                onclick: move |_| {
                    proposal_resource.restart(); // <-- 🔥 Force refresh
                },
                "Refresh"
            }

            // -----------------------------
            // Loading
            // -----------------------------
            if proposal_state.is_none() {
                div { class: "text-gray-600 dark:text-gray-300 animate-pulse", "Loading proposal..." }
            }

            // -----------------------------
            // Loaded
            // -----------------------------
            if let Some(result) = proposal_state.clone() {
                match result {
                    Ok(p) => rsx! {
                        div { class: "space-y-4",

        

        
        
                            div { class: "p-4 bg-gray-100 dark:bg-gray-800 rounded-xl shadow",
        
        
                                h3 { class: "font-semibold dark:text-white", "Author" }
                                p { class: "break-all text-gray-700 dark:text-gray-300", "{p.author}" }
                            }
                            div { class: "p-4 bg-gray-100 dark:bg-gray-800 rounded-xl shadow",
                                h3 { class: "font-semibold dark:text-white", "Evidence" }
                                p { class: "text-gray-700 dark:text-gray-300", "{p.evidence}" }
                            }
                            div { class: "p-4 bg-gray-100 dark:bg-gray-800 rounded-xl shadow",
                                h3 { class: "font-semibold dark:text-white", "Proposal Stake" }
                                p { class: "text-gray-700 dark:text-gray-300", "{p.proposal_stake}" }
                            }
                            div { class: "p-4 bg-gray-100 dark:bg-gray-800 rounded-xl shadow",
                                h3 { class: "font-semibold dark:text-white", "Final Score" }
                                p { class: "text-gray-700 dark:text-gray-300",
                                    "{p.final_score.map(|v| v.to_string()).unwrap_or(\"Not Set\".to_string())}"
                                }
                            }
                        }
                    },
                    Err(err) => rsx! {
                        div { class: "bg-red-200 dark:bg-red-800 text-red-700 dark:text-red-200 p-4 rounded-lg",
                            "Error: {err}"
                        }
                    },
                }
            }
        }
    }
}
