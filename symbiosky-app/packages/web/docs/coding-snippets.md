Active endpoint:
```rust
 let url = CLUSTER_STORAGE
            .read()
            .active_cluster()
            .endpoint()
            .to_owned();
```

```rust
use solana_sdk::native_token::sol_to_lamports;
use solana_sdk::pubkey;
use wasm_client_solana::ClientResult;
use wasm_client_solana::DEVNET;
use wasm_client_solana::SolanaRpcClient;

async fn run() -> ClientResult<()> {
	let client = SolanaRpcClient::new(DEVNET);
	let address = pubkey!("99P8ZgtJYe1buSK8JXkvpLh8xPsCFuLYhz9hQFNw93WJ");

	client
		.request_airdrop(&address, sol_to_lamports(1.0))
		.await?;
	let account = client.get_account(&address).await?;

	log::info!("account: {account:#?}");

	Ok(())
}
```

Pda

```rust
use crate::common::constants::{SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};
use crate::{CLUSTER_STORAGE, GLOBAL_MESSAGE, IDL_RAW_DATA, WALLET_ADAPTER};
use borsh::{BorshDeserialize, BorshSerialize};
use dioxus::prelude::*;
use partial_idl_parser::AnchorIdlPartialData;
use solana_sdk::pubkey::Pubkey;
use wasm_client_solana::{ClientResult, SolanaRpcClient, LOCALNET};

#[derive(BorshSerialize, BorshDeserialize)]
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

#[component]
pub fn ConfigDetails() -> Element {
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
        let url_local = LOCALNET;
        let url = url.clone();
        let config_pda = config_pda;
        spawn(async move {
            let client = SolanaRpcClient::new(&url);
            let account_data_result = client.get_account_data(&config_pda).await;
            match account_data_result {
                Ok(data) => {
                    let left_data = &data[8..];

                    let config = Config::try_from_slice(left_data)
                        .map_err(|e| format!("Failed to decode: {}", e))
                        .unwrap();
                    info!("PDA Account: {:#?}", data);
                    info!("Url by wallet: {}", url);
                    info!("Url by wasm client: {}", url_local);
                    info!("Config: {:#?}", config.authority);
                    info!("Config: {:#?}", config.conviction_lock_duration);
                    info!("Config: {:#?}", config.conviction_vote_duration);
                    info!("Config: {:#?}", config.bump_mint_account);
                }
                Err(err) => {
                    info!("PDA account not found or not initialized: {}", err);
                }
            }
        });
    });

    rsx! {
        div {
        }
    }
}

```

```rust
  let (config_pda, _config_bump) =
        Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &PROGRAM_ID);
```

# Default cluster 

It set on dioxus_adapter.rs
```rust
impl Default for AdapterCluster {
    fn default() -> Self {
        Self::localnet()
    }
}
``
