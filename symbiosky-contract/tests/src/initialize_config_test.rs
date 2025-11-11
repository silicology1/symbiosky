use partial_idl_parser::AnchorIdlPartialData;
use partial_idl_parser::{get_idl, idl_custom_path};
use symbiosky_contract::{INITIAL_SUPPLY, MINT_DECIMALS, SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};

use std::env;
use std::path::PathBuf;
use std::{error::Error, path::Path, rc::Rc};

use solana_program::sysvar;
use spl_token::state::Mint;
use {
    borsh::{BorshDeserialize, BorshSerialize},
    litesvm::LiteSVM,
    solana_account::Account,
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_message::{Message, VersionedMessage},
    solana_program_option::COption,
    solana_program_pack::Pack,
    solana_pubkey::{pubkey, Pubkey},
    solana_sdk::{
        native_token::LAMPORTS_PER_SOL,
        signature::{Keypair, Signer},
        system_program,
    },
    solana_transaction::versioned::VersionedTransaction,
    spl_token::{
        state::{Account as TokenAccount, AccountState},
        ID as TOKEN_PROGRAM_ID,
    },
};

use litesvm_token::{spl_token::native_mint::DECIMALS, CreateAssociatedTokenAccount, CreateMint};
use spl_associated_token_account::get_associated_token_address;
use spl_associated_token_account::get_associated_token_address_with_program_id;

const IDL_RAW_DATA: &str = idl_custom_path!(concat!(
    env!("CARGO_WORKSPACE_DIR"),
    "/target/idl/",
    "symbiosky_contract.json"
));

/// Replace with your program id (you provided this earlier).
const PROGRAM_ID: Pubkey = pubkey!("CphAocA6rLppXJi58CpNfym9kLDcEbuke1ohGJJGTm3z");

const PROGRAM_BYTES: &[u8] = include_bytes!("../../target/deploy/symbiosky_contract.so");

// -----------------------------
// Args struct for Anchor method
// -----------------------------
#[derive(BorshSerialize)]
struct InitializeConfigArgs {}

#[test]
fn test_process_initialize_config_handle() {
    let program_id = PROGRAM_ID;
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();

    // --- 1. Spin up local LiteSVM environment ---
    let mut svm = LiteSVM::new();
    svm.add_program(program_id, PROGRAM_BYTES).unwrap();

    // --- 2. Setup authority ---
    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 10 * LAMPORTS_PER_SOL)
        .unwrap();

    // --- 3️⃣ Derive PDAs ---
    let (config_pda, _config_bump) =
        Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &PROGRAM_ID);
    let (mint_pda, _mint_bump) = Pubkey::find_program_address(&[SEED_MINT_ACCOUNT], &PROGRAM_ID);

    let admin_ata = get_associated_token_address(&authority.pubkey(), &mint_pda);

    // --- 5️⃣ Prepare instruction data ---
    let discriminant = parsed_idl
        .get_discriminant("process_initialize_config")
        .expect("missing initialize_config discriminant");
    let args = InitializeConfigArgs {};
    let mut ix_data = Vec::new();
    ix_data.extend_from_slice(&discriminant);
    args.serialize(&mut ix_data).unwrap();
    // --- 6️⃣ Build accounts list ---
    let accounts = vec![
        // 0
        AccountMeta::new(authority.pubkey(), true),
        // 1
        AccountMeta::new(config_pda, false),
        // 2
        AccountMeta::new(mint_pda, false),
        // 3 - admin ATA (will be created by associated-token CPI if needed)
        AccountMeta::new(admin_ata, false),
        // 4 - token program (SPL Token 2022)
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        // 5 - associated token program
        AccountMeta::new_readonly(spl_associated_token_account::id(), false),
        // 6 - system program
        AccountMeta::new_readonly(system_program::id(), false),
    ];

    // --- 7️⃣ Create and send transaction ---
    let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts);
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&authority.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&authority]).unwrap();

    let sim_res = svm.simulate_transaction(tx.clone()).unwrap();
    println!("Program logs:\n{:#?}", sim_res.meta.logs);
    let meta = svm.send_transaction(tx).unwrap();
    assert_eq!(sim_res.meta, meta);

    // --- 8. Verify results ---
    // 8.1 Config account should exist
    let config_acc = svm.get_account(&config_pda).unwrap();
    assert!(config_acc.data.len() > 0, "Config account not initialized");

    // 8.2 Mint account should exist and have proper decimals
    let mint_acc = svm.get_account(&mint_pda).unwrap();
    let mint_info = Mint::unpack_from_slice(&mint_acc.data).unwrap();
    assert_eq!(mint_info.decimals, 9); // assuming MINT_DECIMALS = 9

    // 8.3 Check admin ATA balance == INITIAL_SUPPLY
    let admin_ata_acc = svm.get_account(&admin_ata).unwrap();
    let ata_info = TokenAccount::unpack_from_slice(&admin_ata_acc.data).unwrap();
    assert_eq!(ata_info.amount, INITIAL_SUPPLY); // or literal e.g., 1_000_000_000_000

    // 8.4 Check event emitted
    let logs = sim_res.meta.logs.join("\n");
    assert!(
        logs.contains("ProcessInitializeConfig"),
        "Expected InitializedConfig event not found in logs"
    );

    println!(
        "✅ Config initialized successfully. Mint supply: {}, admin ATA: {}",
        ata_info.amount, admin_ata
    );
}
