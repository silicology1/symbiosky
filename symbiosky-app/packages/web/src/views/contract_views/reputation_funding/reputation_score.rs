use crate::{
    link_target_blank, trunk_cluster_name,
    utils::{format_address_url, format_tx_url},
};
use borsh::BorshSerialize;
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_sdk::{
    instruction::AccountMeta, instruction::Instruction, pubkey::Pubkey, transaction::Transaction,
};
use wallet_adapter::{SendOptions, Utils};
use wasm_client_solana::SolanaRpcClient;

use crate::common::constants::{SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};
use spl_associated_token_account::get_associated_token_address;

use crate::{
    fetch_parser::get_blockhash, NotificationInfo, SignTxSvg, ACTIVE_CONNECTION, CLUSTER_STORAGE,
    GLOBAL_MESSAGE, IDL_RAW_DATA, WALLET_ADAPTER,
};
use solana_message::{Message, VersionedMessage};
use solana_transaction::versioned::VersionedTransaction;

use solana_sdk::system_program;
use spl_token::ID as TOKEN_PROGRAM_ID;

#[derive(BorshSerialize)]
struct CalculateScoreArgs {
    proposal_id: u64,
    author: Pubkey,
}

#[derive(PartialEq, Clone, Props)]
pub struct ReputationScoreProps {
    author: Pubkey,
    proposal_id: u64,
}

#[component]
pub fn ReputationScore(props: ReputationScoreProps) -> Element {
    let mut signature = use_signal(|| "".to_string());
    let mut public_key = [0u8; 32];

    let tx = signature.read().clone();

    let shortened_tx = wallet_adapter::Utils::shorten_base58(&tx)
        .map(|tx| tx.to_string())
        .unwrap_or(String::from("Invalid Address"));

    if let Ok(wallet_account) = ACTIVE_CONNECTION.read().connected_account() {
        public_key = wallet_account.public_key();
    }

    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let discriminant = parsed_idl
        .get_discriminant("calculate_reputation")
        .unwrap_or_default();
    let program_id = parsed_idl.program_id().to_string();

    let short: String = Utils::shorten_base58(parsed_idl.program_id())
        .unwrap_or("Error: Invalid Base58 program ID".into())
        .into_owned();

    rsx! {
        div { class: "flex dark:bg-[#160231] bg-white flex-col w-[300px] p-5 rounded-lg dark:shadow-2xl shadow-sm border dark:border-none",
            div { class: "w-full flex flex-col items-center text-center text-true-blue justify-center mb-10",
                div { class: "w-[80px] flex flex-col", {SignTxSvg()} }
                div { class: "w-full text-sm", "Send Calculate Score Transaction" }
            }
            div { class: "text-lg text-center",
                " Greetings from "
                {short}
                " program!"
            }

            div { class: "flex items-center justify-center",
                button {
                    class: "text-blue-700 hover:text-white hover:bg-blue-700 dark:bg-gray-700 dark:text-gray-200 dark:hover:bg-gray-600 mt-5 text-sm  px-5 py-2 rounded-full",
                    onclick: move |_| {
                        let program_id = program_id.clone();
                        let author = props.clone().author;
                        let proposal_id = props.clone().proposal_id;
                        spawn(async move {
                            let score_finder = Pubkey::new_from_array(public_key);

                            let program_id = Pubkey::from_str_const(&program_id);

                            // 1️⃣ Derive PDAs
                            // --------------------------

                            // ATA of the authority for mint_pda

                            // --------------------------
                            // 2️⃣ Build ix data
                            // --------------------------

                            let (config_pda, _) = Pubkey::find_program_address(
                                &[SEED_CONFIG_ACCOUNT],
                                &program_id,
                            );
                            // let (mint_pda, _) = Pubkey::find_program_address(
                            //     &[SEED_MINT_ACCOUNT],
                            //     &program_id,
                            // );

                            // let author_ata = get_associated_token_address(&author, &mint_pda);

                            // let proposal_vault = get_associated_token_address(&proposal_pda, &mint_pda);

                            // --- 3️⃣ Associated token accounts ---
                            // let vault_ata = get_associated_token_address(&scores_pda, &mint_pda);

                            let (author_state_pda, _bump_state) = Pubkey::find_program_address(
                                &[b"author_state", author.as_ref()],
                                &program_id,
                            );
                            let (proposal_pda, _bump_proposal) = Pubkey::find_program_address(
                                &[b"proposal", author.as_ref(), &proposal_id.to_le_bytes()],
                                &program_id,
                            );
                            let (scores_pda, _) = Pubkey::find_program_address(
                                &[b"scores", author.as_ref(), proposal_id.to_le_bytes().as_ref()],
                                &program_id,
                            );
                            let mut ix_data = Vec::new();
                            ix_data.extend_from_slice(&discriminant);
                            let args = CalculateScoreArgs {
                                proposal_id,
                                author,
                            };
                            args.serialize(&mut ix_data).unwrap();
                            let accounts = vec![
                                AccountMeta::new(score_finder, true),
                                AccountMeta::new(config_pda, false),
                                AccountMeta::new(proposal_pda, false),
                                AccountMeta::new(author_state_pda, false),
                                AccountMeta::new(scores_pda, false),
                                AccountMeta::new_readonly(system_program::id(), false),
                            ];
                            let ix = Instruction {
                                program_id,
                                accounts,
                                data: ix_data,
                            };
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
                                }
                                Ok(blockhash) => {
                                    let mut tx = Transaction::new_with_payer(

                                        // ---------------------------------------------
                                        // 🧪 1) SIMULATE BEFORE SENDING (shows Anchor errors!)
                                        // ---------------------------------------------
                                        &[ix.clone()],

                                        // IMPORTANT: VersionedTransaction MUST have the same number of signatures as required by the message
                                        // For simulation, we add fake signatures

                                        // Construct simulation transaction

                                        // Show each log in your debug console

                                        // ❌ If simulation hit an Anchor error = DO NOT sign + DO NOT send

                                        Some(&score_finder),
                                    );
                                    tx.message.recent_blockhash = blockhash;
                                    let cluster = CLUSTER_STORAGE.read().active_cluster().cluster();
                                    let url = CLUSTER_STORAGE
                                        .read()
                                        .active_cluster()
                                        .endpoint()
                                        .to_string();
                                    let rpc = SolanaRpcClient::new(&url);
                                    let msg_sim = Message::new_with_blockhash(
                                        &[ix.clone()],
                                        Some(&score_finder),
                                        &blockhash,
                                    );
                                    let vmsg = VersionedMessage::Legacy(msg_sim);
                                    let required_signatures = 1;
                                    let fake_sigs = vec![
                                        solana_sdk::signature::Signature::default();
                                        required_signatures
                                    ];
                                    let sim_vtx = VersionedTransaction {
                                        message: vmsg,
                                        signatures: fake_sigs,
                                    };
                                    match rpc.simulate_transaction(&sim_vtx).await {
                                        Ok(sim_result) => {
                                            if let Some(logs) = sim_result.value.logs {
                                                let mut found_anchor_error = false;
                                                for log in logs {
                                                    info!("Sim Log: {}", log);
                                                    if log.contains("AnchorError")
                                                        || log.contains("custom program error")
                                                    {
                                                        found_anchor_error = true;
                                                        GLOBAL_MESSAGE
                                                            .write()
                                                            .push_back(
                                                                NotificationInfo::error(format!("Anchor Error: {}", log)),
                                                            );
                                                    }
                                                }
                                                if found_anchor_error {
                                                    return;
                                                }
                                            }
                                        }
                                        Err(sim_err) => {
                                            GLOBAL_MESSAGE
                                                .write()
                                                .push_back(
                                                    NotificationInfo::error(
                                                        format!("Simulation Error: {:?}", sim_err),
                                                    ),
                                                );
                                            return;
                                        }
                                    }
                                    let tx_bytes = bincode::serialize(&tx).unwrap();
                                    let send_options = SendOptions::default();
                                    match WALLET_ADAPTER
                                        .read()
                                        .sign_and_send_transaction(&tx_bytes, cluster, send_options)
                                        .await
                                    {
                                        Err(error) => {
                                            GLOBAL_MESSAGE
                                                .write()
                                                .push_back(
                                                    NotificationInfo::error(
                                                        format!("SIGN MESSAGE ERROR: {error:?}"),
                                                    ),
                                                );
                                            info!("SIGN MESSAGE ERROR: {error:?}");
                                        }
                                        Ok(output) => {
                                            let signature_string = Utils::base58_signature(
                                                output.clone(),
                                            );
                                            signature.set(signature_string);
                                            GLOBAL_MESSAGE
                                                .write()
                                                .push_back(
                                                    NotificationInfo::new(
                                                        format!("Sign Transaction Successful: {}", output),
                                                    ),
                                                );
                                        }
                                    }
                                }
                            }
                        });
                    },
                    "Send Calculate Score Transaction"
                }
            }

            if !tx.is_empty() {
                div { {link_target_blank(&format_tx_url(&tx), &shortened_tx)} }
            }
        }
    }
}
