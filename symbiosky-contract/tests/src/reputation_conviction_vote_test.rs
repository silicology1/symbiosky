use partial_idl_parser::AnchorIdlPartialData;
use partial_idl_parser::{get_idl, idl_custom_path};
use std::env;
use std::path::PathBuf;
use symbiosky_contract::{
    INITIAL_SUPPLY, MINT_DECIMALS, REPUTATION_STAKE, SEED_CONFIG_ACCOUNT, SEED_GLOBAL_COUNTER,
    SEED_MINT_ACCOUNT, SEED_PROPOSAL_REGISTRY_ENTRY,
};

use borsh::{BorshDeserialize, BorshSerialize};
use litesvm::LiteSVM;
use solana_account::Account;
use solana_instruction::{account_meta::AccountMeta, Instruction};
use solana_message::{Message, VersionedMessage};
use solana_program::sysvar;
use solana_program_pack::Pack;
use solana_pubkey::{pubkey, Pubkey};
use solana_sdk::{
    native_token::LAMPORTS_PER_SOL,
    signature::{Keypair, Signer},
    system_program,
};

use litesvm_token::{spl_token::native_mint::DECIMALS, CreateAssociatedTokenAccount, CreateMint};
use solana_transaction::versioned::VersionedTransaction;
use spl_associated_token_account::get_associated_token_address;
use spl_token::state::Account as TokenAccount;
use spl_token::state::Mint;
use spl_token::ID as TOKEN_PROGRAM_ID;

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

#[derive(BorshSerialize)]
struct ConvictionVoteArgs {
    proposal_id: u64,
    author: Pubkey,
    score: u8,
    conviction: u8,
    stake_amount: u64,
}

#[test]
fn test_conviction_vote_handler() {
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = PROGRAM_ID;
    let mut svm = LiteSVM::new();
    svm.add_program(program_id, PROGRAM_BYTES).unwrap();

    // --- 1️⃣ Setup voter ---
    let voter = Keypair::new();
    svm.airdrop(&voter.pubkey(), 10 * LAMPORTS_PER_SOL).unwrap();

    // --- 2️⃣ Setup author and config/mint PDAs (same as earlier tests) ---
    let author = Keypair::new();
    svm.airdrop(&author.pubkey(), 10 * LAMPORTS_PER_SOL)
        .unwrap();

    let (config_pda, _) = Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &PROGRAM_ID);
    let (mint_pda, _) = Pubkey::find_program_address(&[SEED_MINT_ACCOUNT], &PROGRAM_ID);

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
    //
    // --- Start of reputation proposal ----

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

    println!("✅ Proposal initialized successfully!");

    // ---- End of initialize reputation proposal ----

    let proposal_id: u64 = 0;
    let (proposal_pda, _) = Pubkey::find_program_address(
        &[
            b"proposal",
            author.pubkey().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
        ],
        &PROGRAM_ID,
    );

    let (scores_pda, _) = Pubkey::find_program_address(
        &[
            b"scores",
            author.pubkey().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
        ],
        &PROGRAM_ID,
    );

    let (voter_pda, _) = Pubkey::find_program_address(
        &[
            b"voter",
            author.pubkey().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
            voter.pubkey().as_ref(),
        ],
        &PROGRAM_ID,
    );

    // --- 3️⃣ Associated token accounts ---
    let voter_ata = get_associated_token_address(&voter.pubkey(), &mint_pda);
    let vault_ata = get_associated_token_address(&scores_pda, &mint_pda);

    // --- 4️⃣ Fund voter with some SYSKY ---
    // Normally your initialize_config test has minted to admin, so here assume voter has stake tokens
    //
    CreateAssociatedTokenAccount::new(&mut svm, &authority, &mint_pda)
        .owner(&voter.pubkey()) // important for Token-2022 mint
        .send()
        .unwrap();

    let transfer_amount = 5_000_000_000_000; // e.g., 5000 token if decimals=9

    litesvm_token::Transfer::new(&mut svm, &authority, &mint_pda, &voter_ata, transfer_amount)
        .source(&admin_ata) // source token account (authority's ATA)
        .owner(&authority) // must sign as the owner
        .send()
        .unwrap();

    // --- 5️⃣ Prepare conviction vote instruction ---
    let discriminant = parsed_idl
        .get_discriminant("reputation_conviction_vote")
        .expect("missing conviction_vote discriminant");

    let args = ConvictionVoteArgs {
        proposal_id,
        author: author.pubkey(),
        score: 8,
        conviction: 3,
        stake_amount: 1_000_000_000_000, // 1000 SYSKY
    };

    let mut ix_data = Vec::new();
    ix_data.extend_from_slice(&discriminant);
    args.serialize(&mut ix_data).unwrap();

    // --- 6️⃣ Build account metas ---
    let accounts = vec![
        AccountMeta::new(voter.pubkey(), true),
        AccountMeta::new(config_pda, false),
        AccountMeta::new(proposal_pda, false),
        AccountMeta::new(mint_pda, false),
        AccountMeta::new(voter_ata, false),
        AccountMeta::new(vault_ata, false),
        AccountMeta::new(scores_pda, false),
        AccountMeta::new(voter_pda, false),
        AccountMeta::new_readonly(system_program::id(), false),
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(spl_associated_token_account::id(), false),
    ];

    // --- 7️⃣ Send transaction ---
    let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts);
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&voter.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&voter]).unwrap();

    let sim = svm.simulate_transaction(tx.clone()).unwrap();
    println!("Logs: {:#?}", sim.meta.logs);

    let result = svm.send_transaction(tx).unwrap();
    // assert!(result.meta.err.is_none(), "Transaction failed");

    // --- ✅ Assertions ---
    let scores_acc = svm.get_account(&scores_pda).unwrap();
    assert!(!scores_acc.data.is_empty(), "Scores account missing");

    let voter_acc = svm.get_account(&voter_pda).unwrap();
    assert!(!voter_acc.data.is_empty(), "Voter account missing");

    // Check token transfer: voter balance reduced, vault increased
    let voter_token: TokenAccount = litesvm_token::get_spl_account(&svm, &voter_ata).unwrap();
    let vault_token: TokenAccount = litesvm_token::get_spl_account(&svm, &vault_ata).unwrap();

    println!(
        "Voter ATA balance: {}, Vault ATA balance: {}",
        voter_token.amount, vault_token.amount
    );

    assert_eq!(
        vault_token.amount, 1_000_000_000_000,
        "Stake not locked properly"
    );

    println!("✅ Conviction vote executed successfully!");
}
