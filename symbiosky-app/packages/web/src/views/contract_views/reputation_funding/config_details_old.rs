use crate::common::constants::{SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};
use crate::{CLUSTER_STORAGE, GLOBAL_MESSAGE, IDL_RAW_DATA, WALLET_ADAPTER};
use borsh::{BorshDeserialize, BorshSerialize};
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_sdk::pubkey::Pubkey;
use wasm_client_solana::{ClientResult, SolanaRpcClient, LOCALNET};

#[derive(BorshSerialize, BorshDeserialize, Clone, Copy, Debug)]
pub struct Config {
    pub authority: Pubkey,    // authority of the this program config account
    pub mint_account: Pubkey, // the token mint address, which is a PDA

    pub reputation_score_expiration: i64, // expiration time for reputation score
    pub reputation_stake: u64,            // stake amount for reputation score
    pub conviction_lock_duration: i64,
    pub conviction_vote_duration: i64,
    pub bump: u8,              // store bump seed for this config account
    pub bump_mint_account: u8, // store bump seed for the token mint account PDA
}

// Convert raw u64 token amount to decimal SYSKY (decimals = 9)
pub fn format_sysky(amount: u64, decimals: u32) -> String {
    let factor = 10u64.pow(decimals);
    let whole = amount / factor;
    let fractional = amount % factor;

    if fractional == 0 {
        // No fractional part → show clean integer
        format!("{whole} SYSKY")
    } else {
        // Fractional part, pad left zeros
        format!(
            "{}.{} SYSKY",
            whole,
            format!("{:0width$}", fractional, width = decimals as usize).trim_end_matches('0') // remove trailing zeros
        )
    }
}

#[component]
pub fn ConfigDetails() -> Element {
    let config_state = use_signal(|| None as Option<Config>);
    let error_state = use_signal(|| None as Option<String>);
    let url = CLUSTER_STORAGE
        .read()
        .active_cluster()
        .endpoint()
        .to_owned();
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = parsed_idl.program_id().to_string();
    let program_id = Pubkey::from_str_const(&program_id);
    let (config_pda, _) = Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &program_id);

    use_effect(move || {
        let mut config_state = config_state.clone();
        let mut error_state = error_state.clone();

        let url = url.clone();
        let config_pda = config_pda;

        spawn(async move {
            let client = SolanaRpcClient::new(&url);

            match client.get_account_data(&config_pda).await {
                Ok(data) => {
                    let left_data = &data[8..]; // skip account discriminator

                    match Config::try_from_slice(left_data) {
                        Ok(cfg) => {
                            config_state.set(Some(cfg.clone()));
                            info!("Config: {:#?}", cfg.authority);
                            info!("Config: {:#?}", cfg.conviction_lock_duration);
                            info!("Config: {:#?}", cfg.conviction_vote_duration);
                            info!("Config: {:#?}", cfg.bump_mint_account);
                        }
                        Err(e) => error_state.set(Some(format!("Decode failed: {}", e))),
                    }
                }
                Err(err) => error_state.set(Some(err.to_string())),
            }
        });
    });

    let sec_to_days = |secs: i64| secs / (60 * 60 * 24);

    rsx! {
        div { class: "p-6 max-w-2xl mx-auto",

            div { class: "text-2xl font-semibold mb-4 dark:text-white", "Configuration Details" }

            // Error view
            if let Some(err) = error_state() {
                div { class: "bg-red-200 dark:bg-red-800 text-red-700 dark:text-red-200 p-4 rounded-lg",
                    "Error: {err}"
                }
            }

            // Loading view
            if config_state().is_none() && error_state().is_none() {
                div { class: "text-gray-600 dark:text-gray-300 animate-pulse", "Loading config..." }
            }

            // Config view
            if let Some(cfg) = config_state() {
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
                        h3 { class: "font-semibold dark:text-white", "Reputation Stake in uSYSKY" }
                        p { class: "text-gray-700 dark:text-gray-300", "{cfg.reputation_stake}" }
                        h3 { class: "font-semibold dark:text-white", "Reputation Stake in SYSKY" }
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
                
                // Bumps
                // div { class: "p-4 rounded-xl bg-gray-100 dark:bg-gray-800 shadow",
                //     h3 { class: "font-semibold dark:text-white", "Bump Seeds" }
                //     p { class: "text-gray-700 dark:text-gray-300", "Config bump: {cfg.bump}" }
                //     p { class: "text-gray-700 dark:text-gray-300", "Mint bump: {cfg.bump_mint_account}" }
                // }
                }
            }
        }
    }
}
