use partial_idl_parser::AnchorIdlPartialData;
use partial_idl_parser::{get_idl, idl_custom_path};
use symbiosky_contract::state::reputation_proposal_state::{AuthorState, Proposal};
use symbiosky_contract::{
    INITIAL_SUPPLY, MINT_DECIMALS, REPUTATION_STAKE, SEED_CONFIG_ACCOUNT, SEED_GLOBAL_COUNTER,
    SEED_MINT_ACCOUNT, SEED_PROPOSAL_REGISTRY_ENTRY,
};

use std::env;
use std::path::PathBuf;
use std::{error::Error, path::Path, rc::Rc};

use solana_program::borsh::try_from_slice_unchecked;
use solana_program::sysvar;
use solana_sdk::clock::Clock;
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

// use spl_token_2022::ID as TOKEN_2022_PROGRAM_ID;

use litesvm_token::{spl_token::native_mint::DECIMALS, CreateAssociatedTokenAccount, CreateMint};
use spl_associated_token_account::get_associated_token_address;
use spl_associated_token_account::get_associated_token_address_with_program_id;

// Replace with your deployed program ID
const PROGRAM_ID: Pubkey = pubkey!("CphAocA6rLppXJi58CpNfym9kLDcEbuke1ohGJJGTm3z");
const PROGRAM_BYTES: &[u8] = include_bytes!("../../target/deploy/symbiosky_contract.so");

const IDL_RAW_DATA: &str = idl_custom_path!(concat!(
    env!("CARGO_WORKSPACE_DIR"),
    "/target/idl/",
    "symbiosky_contract.json"
));

#[derive(BorshSerialize)]
struct InitializeConfigArgs {}

#[derive(BorshSerialize)]
struct InitializeProposalArgs {
    evidence: String,
}

#[test]
fn test_initialize_proposal_handler() {
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = PROGRAM_ID;

    let mut svm = LiteSVM::new();
    svm.add_program(program_id, PROGRAM_BYTES).unwrap();

    let mut clock = svm.get_sysvar::<Clock>();
    clock.unix_timestamp = 50;
    svm.set_sysvar::<Clock>(&clock);

    // --- 1️⃣ Setup test author ---
    let author = Keypair::new();
    svm.airdrop(&author.pubkey(), 10 * LAMPORTS_PER_SOL)
        .unwrap();

    // --- 2️⃣ Create config + mint accounts ---
    let (config_pda, _config_bump) =
        Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &PROGRAM_ID);
    let (mint_pda, _mint_bump) = Pubkey::find_program_address(&[SEED_MINT_ACCOUNT], &PROGRAM_ID);

    // Initialize config:
    // --- Setup authority ---
    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 10 * LAMPORTS_PER_SOL)
        .unwrap();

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

    //  Mint account should exist and have proper decimals
    let mint_acc = svm.get_account(&mint_pda).unwrap();
    let mint_info = Mint::unpack_from_slice(&mint_acc.data).unwrap();
    assert_eq!(mint_info.decimals, 9); // assuming MINT_DECIMALS = 9

    // 8.3 Check admin ATA balance == INITIAL_SUPPLY
    let admin_ata_acc = svm.get_account(&admin_ata).unwrap();
    let ata_info = TokenAccount::unpack_from_slice(&admin_ata_acc.data).unwrap();
    assert_eq!(ata_info.amount, INITIAL_SUPPLY); // or literal e.g., 1_000_000_000_000

    // --- Finish of initialize config ----

    // --- 3️⃣ Setup author ATA and mint some tokens ---
    let author_ata = get_associated_token_address(&author.pubkey(), &mint_pda);

    // Trasfer from spl token for authority to author:

    CreateAssociatedTokenAccount::new(&mut svm, &authority, &mint_pda)
        .owner(&author.pubkey()) // important for Token-2022 mint
        .send()
        .unwrap();

    // Perform token transfer (authority sends tokens to author)
    let transfer_amount = 500_000_000; // e.g., 0.5 token if decimals=9

    litesvm_token::Transfer::new(
        &mut svm,
        &authority,
        &mint_pda,
        &author_ata,
        transfer_amount,
    )
    .source(&admin_ata) // source token account (authority's ATA)
    .owner(&authority) // must sign as the owner
    .send()
    .unwrap();

    // --- ✅ Verify balances after transfer ---
    let authority_acc: TokenAccount = litesvm_token::get_spl_account(&svm, &admin_ata).unwrap();
    let author_acc: TokenAccount = litesvm_token::get_spl_account(&svm, &author_ata).unwrap();

    println!(
        "Authority balance: {}, Author balance: {}",
        authority_acc.amount, author_acc.amount
    );

    assert_eq!(author_acc.amount, transfer_amount);
    assert_eq!(authority_acc.amount, INITIAL_SUPPLY - transfer_amount);

    // --- 4️⃣ Derive author_state + proposal PDAs ---
    let (author_state_pda, _bump_state) =
        Pubkey::find_program_address(&[b"author_state", author.pubkey().as_ref()], &program_id);

    let (proposal_pda, _bump_proposal) = Pubkey::find_program_address(
        &[
            b"proposal",
            author.pubkey().as_ref(),
            &0u64.to_le_bytes(), // matches program's author_state.proposal_id.to_le_bytes()
        ],
        &program_id,
    );

    let (global_counter_pda, _bump_global_counter) =
        Pubkey::find_program_address(&[SEED_GLOBAL_COUNTER], &program_id);

    let (proposal_registry_entry_pda, _bump_proposal_registry_entry) = Pubkey::find_program_address(
        &[SEED_PROPOSAL_REGISTRY_ENTRY, &0u64.to_le_bytes()],
        &program_id,
    );

    let proposal_vault = get_associated_token_address(&proposal_pda, &mint_pda);

    // --- 5️⃣ Serialize args + discriminant ---
    let discriminant = parsed_idl
        .get_discriminant("initialize_proposal")
        .expect("missing initialize_proposal discriminant");
    let args = InitializeProposalArgs {
        evidence: "Evidence string sample".to_string(),
    };
    let mut ix_data = Vec::new();
    ix_data.extend_from_slice(&discriminant);
    args.serialize(&mut ix_data).unwrap();

    // --- 6️⃣ Build account metas in Anchor order ---
    let accounts = vec![
        AccountMeta::new(author.pubkey(), true),     // author signer
        AccountMeta::new(config_pda, false),         // config
        AccountMeta::new(author_ata, false),         // author_token_account
        AccountMeta::new(proposal_vault, false),     // proposal_vault
        AccountMeta::new(mint_pda, false),           // mint_account
        AccountMeta::new(author_state_pda, false),   // author_state
        AccountMeta::new(proposal_pda, false),       // proposal
        AccountMeta::new(global_counter_pda, false), // global_counter
        AccountMeta::new(proposal_registry_entry_pda, false), // proposal_registry_entry
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false), // token_program
        AccountMeta::new_readonly(system_program::id(), false), // system_program
        AccountMeta::new_readonly(spl_associated_token_account::id(), false),
    ];

    // --- 7️⃣ Create + send transaction ---
    let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts);
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&author.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&author]).unwrap();

    let sim = svm.simulate_transaction(tx.clone()).unwrap();
    println!("Program logs:\n{:#?}", sim.meta.logs);

    let meta = svm.send_transaction(tx).unwrap();
    // assert_eq!(sim_res.meta, meta);
    //
    // Verify author_state account
    let author_state_acc = svm.get_account(&author_state_pda).unwrap();
    assert!(
        !author_state_acc.data.is_empty(),
        "author_state not initialized"
    );

    // Verify proposal account
    let proposal_acc = svm.get_account(&proposal_pda).unwrap();
    assert!(!proposal_acc.data.is_empty(), "proposal not initialized");

    // Verify token transfer (stake locked)
    let author_token_acc =
        TokenAccount::unpack_from_slice(&svm.get_account(&author_ata).unwrap().data).unwrap();
    let proposal_vault_acc =
        TokenAccount::unpack_from_slice(&svm.get_account(&proposal_vault).unwrap().data).unwrap();
    assert_eq!(
        proposal_vault_acc.amount, REPUTATION_STAKE,
        "Stake not transferred to proposal vault"
    );

    assert!(
        author_token_acc.amount < 1_000_000_000_000,
        "Author balance did not reduce"
    );

    // After all votes: fetch scores account & compare counts
    let author_acc = svm.get_account(&author_state_pda).unwrap();
    assert!(
        !author_acc.data.is_empty(),
        "Author state account missing after bulk votes"
    );

    // Deserialize Scores
    let author_data = &author_acc.data[8..];
    let author_state = try_from_slice_unchecked::<AuthorState>(author_data).unwrap();

    println!(
        "Proposal ID: {:?}, proposal_submit_time {:?}, last_final_score {:?}, score_updated_at {:?}",
        author_state.proposal_id, author_state.latest_proposal_submit_time, author_state.final_score, author_state.score_updated_at
    );

    // --- Deserialize and print Proposal state ---
    let proposal_acc = svm.get_account(&proposal_pda).unwrap();
    let proposal_data = &proposal_acc.data[8..]; // skip discriminator

    let proposal_state = try_from_slice_unchecked::<Proposal>(proposal_data).unwrap();

    println!(
        "\n=== Proposal State ===\nAuthor: {}\nEvidence: {}\nSubmit Time: {}\nStake: {}\nStake Released: {}\nFinal Score: {:?}\nScore Updated At: {:?}\nReward Released: {}\nBump: {}",
        proposal_state.author,
        proposal_state.evidence,
        proposal_state.proposal_submit_time,
        proposal_state.proposal_stake,
        proposal_state.stake_released,
        proposal_state.final_score,
        proposal_state.score_updated_at,
        proposal_state.reward_released,
        proposal_state.bump,
    );

    println!("✅ Proposal initialized successfully!");
}
