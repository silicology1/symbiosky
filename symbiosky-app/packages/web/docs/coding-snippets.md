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
use solana_sdk::{native_token::sol_to_lamports, pubkey, pubkey::Pubkey};
use wasm_client_solana::{ClientResult, DEVNET, SolanaRpcClient};

async fn run() -> ClientResult<()> {
    let client = SolanaRpcClient::new(DEVNET);

    // Program ID
    let program_id = pubkey!("Fj9mF4aTcdJAszLMBqfzp5NnJkEBfFSRXxQeDpYAxw7Y");

    // Example seeds
    let seed1 = b"my-seed";
    let seed2 = b"user-seed";

    // Derive PDA
    let (pda, bump) = Pubkey::find_program_address(&[seed1, seed2], &program_id);

    log::info!("PDA Address: {:?}", pda);
    log::info!("Bump: {}", bump);


    // Fetch PDA account
    let account_result = client.get_account(&pda).await;

    match account_result {
        Ok(account) => {
            log::info!("PDA Account: {:#?}", account);
        }
        Err(err) => {
            log::warn!("PDA account not found or not initialized: {}", err);
        }
    }

    Ok(())
}
```

```rust
  let (config_pda, _config_bump) =
        Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &PROGRAM_ID);
```
