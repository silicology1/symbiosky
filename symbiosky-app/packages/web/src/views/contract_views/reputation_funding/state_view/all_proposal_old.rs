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

use wasm_client_solana::rpc_config::{RpcAccountInfoConfig, RpcProgramAccountsConfig};
use wasm_client_solana::rpc_filter::{Memcmp, MemcmpEncodedBytes, RpcFilterType};

pub fn paginate<'a, T>(items: &'a [T], page: usize, per_page: usize) -> &'a [T] {
    let start = page * per_page;
    if start >= items.len() {
        return &[];
    }

    let end = (start + per_page).min(items.len());
    &items[start..end]
}

pub async fn fetch_all_proposals(
    rpc_url: String,
    program_id: Pubkey,
    proposal_discriminator: Vec<u8>,
) -> Result<Vec<(Pubkey, Proposal)>, String> {
    let client = SolanaRpcClient::new(&rpc_url);

    let config = RpcProgramAccountsConfig {
        filters: Some(vec![RpcFilterType::Memcmp(Memcmp::new_raw_bytes(
            0,
            proposal_discriminator,
        ))]),
        account_config: RpcAccountInfoConfig::default(),
        with_context: None,
    };

    let accounts = client
        .get_program_accounts_with_config(&program_id, config)
        .await
        .map_err(|e| format!("RPC error: {e}"))?;

    let mut results = Vec::new();

    for (address, account) in accounts {
        if account.data.len() < 8 {
            return Err("Account data too short".to_string());
        }

        let data = &account.data[8..];

        match try_from_slice_unchecked::<Proposal>(data) {
            Ok(proposal) => results.push((address, proposal)),
            Err(e) => return Err(format!("Decode failed for {address}: {e}")),
        }
    }

    Ok(results)
}
#[component]
pub fn AllProposals() -> Element {
    let url = CLUSTER_STORAGE
        .read()
        .active_cluster()
        .endpoint()
        .to_string();

    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = Pubkey::from_str(&parsed_idl.program_id()).unwrap();
    let proposal_discriminator = parsed_idl.get_discriminant("Proposal").unwrap();

    let mut page = use_signal(|| 0usize);
    let per_page = 10;

    let mut proposals_resource = use_resource(move || {
        let url = url.clone();
        let program_id = program_id.clone();
        let discriminator = proposal_discriminator.clone();

        async move { fetch_all_proposals(url, program_id, discriminator.to_vec()).await }
    });

    let proposals = proposals_resource.read();

    rsx! {
        div { class: "p-6",

            h2 { class: "text-xl font-semibold", "All Proposals" }

            button {
                class: "px-4 py-2 bg-blue-500 text-white rounded",
                onclick: move |_| proposals_resource.restart(),
                "Reload"
            }

            if let Some(result) = proposals.clone() {
                match result {
                    Err(e) => rsx! {
                        div { class: "text-red-600", "Error: {e}" }
                    },

                    Ok(list) => {
                        let paginated = paginate(&list, *page.read(), per_page);

                        rsx! {
                            ul {
                                for (addr, proposal) in paginated {
                                    li { class: "p-3 bg-gray-100 rounded mb-2",
                                        "PDA: {addr}"
                                        br {}
                                        "Author: {proposal.author}"
                                        br {}
                                        "Evidence: {proposal.evidence}"
                                    }
                                }
                            }

                            div { class: "flex gap-2 mt-4",
                                button {
                                    class: "px-3 py-2 bg-gray-300 rounded",
                                    disabled: *page.read() == 0,
                                    onclick: move |_| *page.write() -= 1,
                                    "Prev"
                                }
                                button {
                                    class: "px-3 py-2 bg-gray-300 rounded",
                                    disabled: ((*page.read() + 1) * per_page) >= list.len(),
                                    onclick: move |_| *page.write() += 1,
                                    "Next"
                                }
                            }
                        }
                    }
                }
            } else {
                { "Loading..." }
            }
        }
    }
}
