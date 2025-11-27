use crate::common::constants::SEED_CONFIG_ACCOUNT;
use crate::{CLUSTER_STORAGE, IDL_RAW_DATA};
use borsh::{BorshDeserialize, BorshSerialize};
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_sdk::pubkey::Pubkey;
use wasm_client_solana::SolanaRpcClient;

#[derive(BorshSerialize, BorshDeserialize, Clone, Copy, Debug)]
pub struct Config {
    pub authority: Pubkey,
    pub mint_account: Pubkey,

    pub reputation_score_expiration: i64,
    pub reputation_stake: u64,
    pub conviction_lock_duration: i64,
    pub conviction_vote_duration: i64,
    pub bump: u8,
    pub bump_mint_account: u8,
}

pub fn format_sysky(amount: u64, decimals: u32) -> String {
    let factor = 10u64.pow(decimals);
    let whole = amount / factor;
    let fractional = amount % factor;

    if fractional == 0 {
        format!("{whole} SYSKY")
    } else {
        format!(
            "{}.{} SYSKY",
            whole,
            format!("{:0width$}", fractional, width = decimals as usize).trim_end_matches('0')
        )
    }
}

#[component]
pub fn ConfigDetails() -> Element {
    let url = CLUSTER_STORAGE
        .read()
        .active_cluster()
        .endpoint()
        .to_string();

    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = Pubkey::from_str_const(&parsed_idl.program_id().to_string());

    let (config_pda, _) = Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &program_id);

    // 🔥 use_resource replacement for use_effect + signals
    let mut config_resource = {
        let url = url.clone();
        use_resource(move || {
            let url = url.clone();
            async move {
                let client = SolanaRpcClient::new(&url);

                let data = client
                    .get_account_data(&config_pda)
                    .await
                    .map_err(|e| e.to_string())?;

                let sliced = &data[8..];
                info!("Config: {:#?}", "hello");

                Config::try_from_slice(sliced).map_err(|e| format!("Decode failed: {e}"))
            }
        })
    };

    let config_state = config_resource.read();

    let sec_to_days = |secs: i64| secs / (60 * 60 * 24);

    rsx! {
        div { class: "p-6 max-w-2xl mx-auto space-y-4",

            div { class: "text-2xl font-semibold mb-4 dark:text-white",
                "Configuration Details"
            }

            // 🔄 Refresh button
            button {
                class: "px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg",
                onclick: move |_| {
                    config_resource.restart();   // 🔥 Force re-fetch
                },
                "Refresh"
            }

            // ⏳ Loading state
            if config_state.is_none() {
                div { class: "text-gray-600 dark:text-gray-300 animate-pulse",
                    "Loading config..."
                }
            }

            // 🔥 Loaded (Some)
            if let Some(result) = config_state.clone() {
                match result {
                    Ok(cfg) => rsx! {
                        div { class: "grid gap-4",

                            // Authority
                            div { class: "p-4 rounded-xl bg-gray-100 dark:bg-gray-800 shadow",
                                h3 { class: "font-semibold dark:text-white", "Authority" }
                                p { class: "text-gray-700 dark:text-gray-300 break-all", "{cfg.authority}" }
                            }

                            // Mint account
                            div { class: "p-4 rounded-xl bg-gray-100 dark:bg-gray-800 shadow",
                                h3 { class: "font-semibold dark:text-white", "Mint Account" }
                                p { class: "text-gray-700 dark:text-gray-300 break-all", "{cfg.mint_account}" }
                            }

                            // Reputation score expiration
                            div { class: "p-4 rounded-xl bg-gray-100 dark:bg-gray-800 shadow",
                                h3 { class: "font-semibold dark:text-white", "Reputation Score Expiration" }
                                p { class: "text-gray-700 dark:text-gray-300",
                                    "{cfg.reputation_score_expiration} sec → {sec_to_days(cfg.reputation_score_expiration)} days"
                                }
                            }

                            // Reputation stake
                            div { class: "p-4 rounded-xl bg-gray-100 dark:bg-gray-800 shadow",
                                h3 { class: "font-semibold dark:text-white", "Reputation Stake (uSYSKY)" }
                                p { class: "text-gray-700 dark:text-gray-300", "{cfg.reputation_stake}" }

                                h3 { class: "font-semibold dark:text-white", "Reputation Stake (SYSKY)" }
                                p { class: "text-gray-700 dark:text-gray-300",
                                    "{format_sysky(cfg.reputation_stake, 9)}"
                                }
                            }

                            // Conviction Lock Duration
                            div { class: "p-4 rounded-xl bg-gray-100 dark:bg-gray-800 shadow",
                                h3 { class: "font-semibold dark:text-white", "Conviction Lock Duration" }
                                p { class: "text-gray-700 dark:text-gray-300",
                                    "{cfg.conviction_lock_duration} sec → {sec_to_days(cfg.conviction_lock_duration)} days"
                                }
                            }

                            // Conviction Vote Duration
                            div { class: "p-4 rounded-xl bg-gray-100 dark:bg-gray-800 shadow",
                                h3 { class: "font-semibold dark:text-white", "Conviction Vote Duration" }
                                p { class: "text-gray-700 dark:text-gray-300",
                                    "{cfg.conviction_vote_duration} sec → {sec_to_days(cfg.conviction_vote_duration)} days"
                                }
                            }
                        }
                    },

                    // ❌ Error view
                    Err(err) => rsx! {
                        div { class: "bg-red-200 dark:bg-red-800 text-red-700 dark:text-red-200 p-4 rounded-lg",
                            "Error: {err}"
                        }
                    }
                }
            }
        }
    }
}
