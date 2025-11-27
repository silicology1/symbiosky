use crate::common::constants::SEED_CONFIG_ACCOUNT;
use crate::{
    fetch_parser::get_blockhash, NotificationInfo, SignTxSvg, ACTIVE_CONNECTION, CLUSTER_STORAGE,
    GLOBAL_MESSAGE, IDL_RAW_DATA, WALLET_ADAPTER,
};
use crate::{
    link_target_blank, trunk_cluster_name,
    utils::{format_address_url, format_tx_url},
};
use borsh::{BorshDeserialize, BorshSerialize};
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_sdk::{
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use spl_associated_token_account::{
    get_associated_token_address, instruction::create_associated_token_account,
};
use spl_token::instruction::transfer_checked;
use wallet_adapter::{SendOptions, Utils};
use wasm_client_solana::SolanaRpcClient;

use solana_sdk::system_program;
use spl_token::ID as TOKEN_PROGRAM_ID;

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

async fn perform_transfer_wallet(
    mint: Pubkey,
    receiver_addr: String,
    amount_val: String,
    mut status_msg: Signal<String>,
    mut signature: Signal<String>,
) {
    // ---------------------------
    // 1️⃣ Validate inputs
    // ---------------------------
    if receiver_addr.is_empty() || amount_val.is_empty() {
        status_msg.set("❌ Enter both receiver & amount".into());
        return;
    }

    let Ok(receiver_pubkey) = receiver_addr.parse::<Pubkey>() else {
        status_msg.set("❌ Invalid receiver pubkey".into());
        return;
    };

    let Ok(parsed_amount) = amount_val.parse::<f64>() else {
        status_msg.set("❌ Amount must be numeric".into());
        return;
    };

    // ---------------------------
    // 2️⃣ Get connected wallet
    // ---------------------------
    // Hold the read guard so the borrow lives long enough

    let mut public_key = [0u8; 32];

    if let Ok(wallet_account) = ACTIVE_CONNECTION.read().connected_account() {
        public_key = wallet_account.public_key();
    }

    // Now safe — wallet borrows from conn, which is still alive
    let payer = Pubkey::new_from_array(public_key);

    // ---------------------------
    // 3️⃣ Compute ATAs
    // ---------------------------
    let sender_ata = get_associated_token_address(&payer, &mint);
    let receiver_ata = get_associated_token_address(&receiver_pubkey, &mint);

    let decimals = 9u8;
    let lamports = (parsed_amount * 10f64.powi(decimals as i32)) as u64;

    let mut ix: Vec<Instruction> = vec![];

    // ---------------------------
    // 4️⃣ Create receiver ATA (optional)
    // ---------------------------
    ix.push(create_associated_token_account(
        &payer, // payer who signs
        &receiver_pubkey,
        &mint,
        &spl_token::id(),
    ));

    // ---------------------------
    // 5️⃣ Add SPL transfer ix
    // ---------------------------
    let Ok(transfer_ix) = transfer_checked(
        &spl_token::id(),
        &sender_ata,
        &mint,
        &receiver_ata,
        &payer,
        &[],
        lamports,
        decimals,
    ) else {
        status_msg.set("❌ Failed to build transfer instruction".into());
        return;
    };

    ix.push(transfer_ix);

    let authority = Pubkey::new_from_array(public_key);

    match get_blockhash().await {
        Err(error) => {
            GLOBAL_MESSAGE
                .write()
                .push_back(
                    NotificationInfo::error(
                        format!(
                            "Unable to get the blockhash. This transactions is likely to fail. Error: {error:?}!",
                        ),
                    ),
                );

            status_msg.set(format!(
            "Unable to get the blockhash. This transactions is likely to fail. Error: {error:?}!",
        ))
        }
        Ok(blockhash) => {
            let mut tx = Transaction::new_with_payer(&ix, Some(&authority));
            tx.message.recent_blockhash = blockhash;
            let tx_bytes = bincode::serialize(&tx).unwrap();
            let cluster = CLUSTER_STORAGE.read().active_cluster().cluster();
            let send_options = SendOptions::default();
            match WALLET_ADAPTER
                .read()
                .sign_and_send_transaction(&tx_bytes, cluster, send_options)
                .await
            {
                Err(error) => {
                    GLOBAL_MESSAGE
                        .write()
                        .push_back(NotificationInfo::error(format!(
                            "SIGN MESSAGE ERROR: {error:?}"
                        )));
                    status_msg.set(format!("SIGN MESSAGE ERROR: {error:?}"));
                }
                Ok(output) => {
                    let signature_string = Utils::base58_signature(output.clone());
                    signature.set(signature_string);
                    GLOBAL_MESSAGE
                        .write()
                        .push_back(NotificationInfo::new(format!(
                            "Sign Transaction Successful: {}",
                            output
                        )));

                    status_msg.set(format!("Sign Transaction Successful: {}", output));
                }
            }
        }
    }
}

#[component]
pub fn TokenTransfer() -> Element {
    let signature = use_signal(|| "".to_string());

    let tx = signature.read().clone();

    let shortened_tx = wallet_adapter::Utils::shorten_base58(&tx)
        .map(|tx| tx.to_string())
        .unwrap_or(String::from("Invalid Address"));

    let url = CLUSTER_STORAGE
        .read()
        .active_cluster()
        .endpoint()
        .to_string();

    // Load config (same as before)
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = Pubkey::from_str_const(&parsed_idl.program_id().to_string());
    let (config_pda, _) = Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &program_id);
    let config_resource = {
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
                Config::try_from_slice(sliced).map_err(|e| format!("Decode failed: {e}"))
            }
        })
    };

    let config_state = config_resource.read();
    let mut receiver = use_signal(|| String::new());
    let mut amount = use_signal(|| String::new());
    let status_msg = use_signal(|| String::new());
    let mint_opt = config_state
        .as_ref()
        .and_then(|v| v.as_ref().ok())
        .map(|c| c.mint_account);

    rsx! {
        div { class: "p-6 space-y-6 max-w-xl mx-auto",

            h2 { class: "text-2xl font-bold dark:text-white", "SYSKY SPL Token Transfer" }

            if let Some(mint) = mint_opt {

                div { class: "space-y-4 bg-gray-50 dark:bg-gray-900 p-4 rounded-xl shadow",

                    input {
                        class: "w-full p-2 rounded-lg dark:bg-gray-700 dark:text-white",
                        placeholder: "Receiver address",
                        value: "{receiver()}",
                        oninput: move |evt| receiver.set(evt.value())
                    }

                    input {
                        class: "w-full p-2 rounded-lg dark:bg-gray-700 dark:text-white",
                        placeholder: "Amount (SYSKY)",
                        value: "{amount()}",
                        oninput: move |evt| amount.set(evt.value())
                    }

                    button {
                        class: "w-full py-2 bg-green-600 hover:bg-green-700 text-white rounded-lg",
                        onclick: move |_| {
                            let recv = receiver();
                            let amt = amount();
                            let status_msg = status_msg.clone();
                            let mint = mint;

                            spawn(async move {
                                perform_transfer_wallet(
                                    mint,
                                    recv,
                                    amt,
                                    status_msg,
                                    signature,
                                ).await;
                            });
                        },
                        "Transfer"
                    }

                    if !status_msg().is_empty() {
                        div { class: "text-sm dark:text-white", "{status_msg()}" }
                    }

                    if !tx.is_empty() {
                        div { {link_target_blank(&format_tx_url(&tx), &shortened_tx)} }
                    }
                }
            }
        }
    }
}
