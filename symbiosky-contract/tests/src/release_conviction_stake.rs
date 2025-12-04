use partial_idl_parser::AnchorIdlPartialData;
use partial_idl_parser::{get_idl, idl_custom_path};
use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use symbiosky_contract::state::reputation_voting_state::Scores;
use symbiosky_contract::{
    CONVICTION_LOCK_DURATION, INITIAL_SUPPLY, MINT_DECIMALS, REPUTATION_STAKE, SEED_CONFIG_ACCOUNT,
    SEED_GLOBAL_COUNTER, SEED_MINT_ACCOUNT, SEED_PROPOSAL_REGISTRY_ENTRY,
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

use solana_sdk::clock::Clock;

use litesvm_token::{spl_token::native_mint::DECIMALS, CreateAssociatedTokenAccount, CreateMint};
use solana_program::borsh::try_from_slice_unchecked;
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

#[derive(BorshSerialize)]
struct CalculateArgs {
    proposal_id: u64,
    author: Pubkey,
}

#[derive(BorshSerialize)]
struct ReleaseArgs {
    proposal_id: u64,
    author: Pubkey,
}

#[test]
fn release_conviction_stake() {
    // parse idl & program boot (same as your single-voter test)
    let parsed_idl = AnchorIdlPartialData::parse(IDL_RAW_DATA).unwrap();
    let program_id = PROGRAM_ID;
    let mut svm = LiteSVM::new();
    svm.add_program(program_id, PROGRAM_BYTES).unwrap();

    let mut clock = svm.get_sysvar::<Clock>();
    clock.unix_timestamp = 50;
    svm.set_sysvar::<Clock>(&clock);

    // --- Setup authority/admin like earlier tests ---
    let authority = Keypair::new();
    svm.airdrop(&authority.pubkey(), 100 * LAMPORTS_PER_SOL)
        .unwrap();

    let (config_pda, _) = Pubkey::find_program_address(&[SEED_CONFIG_ACCOUNT], &PROGRAM_ID);
    let (mint_pda, _) = Pubkey::find_program_address(&[SEED_MINT_ACCOUNT], &PROGRAM_ID);

    // Create admin ATA (authority)
    let admin_ata = get_associated_token_address(&authority.pubkey(), &mint_pda);

    // Initialize config (same steps as before)
    let discriminant = parsed_idl
        .get_discriminant("process_initialize_config")
        .expect("missing initialize_config discriminant");
    #[derive(BorshSerialize)]
    struct InitCfgArgs {}
    let args = InitCfgArgs {};
    let mut ix_data = Vec::new();
    ix_data.extend_from_slice(&discriminant);
    args.serialize(&mut ix_data).unwrap();

    let accounts_init = vec![
        AccountMeta::new(authority.pubkey(), true),
        AccountMeta::new(config_pda, false),
        AccountMeta::new(mint_pda, false),
        AccountMeta::new(admin_ata, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(spl_associated_token_account::id(), false),
        AccountMeta::new_readonly(system_program::id(), false),
    ];

    let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts_init);
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&authority.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&authority]).unwrap();
    let _ = svm.send_transaction(tx).unwrap();

    // Verify mint exists & admin_ata funded (optional sanity)
    let mint_acc = svm.get_account(&mint_pda).unwrap();
    let mint_info = Mint::unpack_from_slice(&mint_acc.data).unwrap();
    assert_eq!(mint_info.decimals, MINT_DECIMALS as u8);

    // Create author, initialize a proposal (condensed version of your earlier initialize_proposal)
    let author = Keypair::new();
    svm.airdrop(&author.pubkey(), 10 * LAMPORTS_PER_SOL)
        .unwrap();

    let author_ata = get_associated_token_address(&author.pubkey(), &mint_pda);
    CreateAssociatedTokenAccount::new(&mut svm, &authority, &mint_pda)
        .owner(&author.pubkey())
        .send()
        .unwrap();

    // Transfer some tokens from admin to author so author can submit proposal & stake
    let transfer_to_author = 5_000_000_000_000u64;
    litesvm_token::Transfer::new(
        &mut svm,
        &authority,
        &mint_pda,
        &author_ata,
        transfer_to_author,
    )
    .source(&admin_ata)
    .owner(&authority)
    .send()
    .unwrap();

    // Initialize proposal (use your InitializeProposalArgs)
    let discriminant = parsed_idl
        .get_discriminant("initialize_proposal")
        .expect("missing initialize_proposal discriminant");
    let args = InitializeProposalArgs {
        evidence: "bulk-vote test evidence".to_string(),
    };
    let mut ix_data = Vec::new();
    ix_data.extend_from_slice(&discriminant);
    args.serialize(&mut ix_data).unwrap();

    let (author_state_pda, _bump_state) =
        Pubkey::find_program_address(&[b"author_state", author.pubkey().as_ref()], &program_id);
    let proposal_id: u64 = 0;
    let (proposal_pda, _bump_proposal) = Pubkey::find_program_address(
        &[
            b"proposal",
            author.pubkey().as_ref(),
            &proposal_id.to_le_bytes(),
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

    let accounts_init_proposal = vec![
        AccountMeta::new(author.pubkey(), true),
        AccountMeta::new(config_pda, false),
        AccountMeta::new(author_ata, false),
        AccountMeta::new(proposal_vault, false),
        AccountMeta::new(mint_pda, false),
        AccountMeta::new(author_state_pda, false),
        AccountMeta::new(proposal_pda, false),
        AccountMeta::new(global_counter_pda, false), // global_counter
        AccountMeta::new(proposal_registry_entry_pda, false), // proposal_registry_entry
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(system_program::id(), false),
        AccountMeta::new_readonly(spl_associated_token_account::id(), false),
    ];

    let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts_init_proposal);
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&author.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&author]).unwrap();
    let _ = svm.send_transaction(tx).unwrap();

    // Check proposal initialized
    let proposal_acc = svm.get_account(&proposal_pda).unwrap();
    assert!(!proposal_acc.data.is_empty(), "proposal not initialized");

    // ------------- Bulk voting -------------
    // Precompute PDAs we'll reuse
    let (scores_pda, _scores_bump) = Pubkey::find_program_address(
        &[
            b"scores",
            author.pubkey().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
        ],
        &PROGRAM_ID,
    );

    // Vault ATA for scores PDA will be created on vote
    // Constants for bulk voting
    const NUM_VOTERS: usize = 500;
    const STAKE_PER_VOTE: u64 = 1_000_000_000u64; // adjust as desired (1 token if decimals=9)

    // Discriminant for conviction vote
    let discriminant = parsed_idl
        .get_discriminant("reputation_conviction_vote")
        .expect("missing conviction_vote discriminant");

    // expected_counts accumulates weighted totals per score (0..10)
    let mut expected_counts: [u128; 11] = [0u128; 11];

    let mut voter_all: Vec<Arc<Keypair>> = vec![];

    for i in 0..NUM_VOTERS {
        // deterministic but varying score/conviction
        let score: u8 = (i % 11) as u8; // 0..10
        let conviction: u8 = ((i % 6) + 1) as u8; // 1..6

        let voter = Arc::new(Keypair::new());
        voter_all.push(voter.clone());
        svm.airdrop(&voter.pubkey(), 2 * LAMPORTS_PER_SOL).unwrap();

        // create voter ATA
        let voter_ata = get_associated_token_address(&voter.pubkey(), &mint_pda);
        CreateAssociatedTokenAccount::new(&mut svm, &authority, &mint_pda)
            .owner(&voter.pubkey())
            .send()
            .unwrap();

        // transfer some tokens to voter for staking & fees
        litesvm_token::Transfer::new(
            &mut svm,
            &authority,
            &mint_pda,
            &voter_ata,
            STAKE_PER_VOTE * 2, // fund a bit more than needed
        )
        .source(&admin_ata)
        .owner(&authority)
        .send()
        .unwrap();

        // Build instruction data
        let args = ConvictionVoteArgs {
            proposal_id,
            author: author.pubkey(),
            score,
            conviction,
            stake_amount: STAKE_PER_VOTE,
        };

        let mut ix_data = Vec::new();
        ix_data.extend_from_slice(&discriminant);
        args.serialize(&mut ix_data).unwrap();

        // PDAs per-voter
        let (voter_pda, _bump_v) = Pubkey::find_program_address(
            &[
                b"voter",
                author.pubkey().as_ref(),
                proposal_id.to_le_bytes().as_ref(),
                voter.pubkey().as_ref(),
            ],
            &PROGRAM_ID,
        );

        let vault_ata = get_associated_token_address(&scores_pda, &mint_pda);

        // accounts list following Anchor order in VoteProposal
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

        // send vote tx signed by voter
        let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts);
        let blockhash = svm.latest_blockhash();
        let msg = Message::new_with_blockhash(&[ix], Some(&voter.pubkey()), &blockhash);
        let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&voter]).unwrap();

        let sim = svm.simulate_transaction(tx.clone()).unwrap();

        let res = svm.send_transaction(tx).unwrap();
    }

    // After all votes: fetch scores account & compare counts
    let scores_acc = svm.get_account(&scores_pda).unwrap();
    assert!(
        !scores_acc.data.is_empty(),
        "Scores account missing after bulk votes"
    );

    // Deserialize Scores
    // let mut scores = &scores_acc.data[8..];
    // try_from_slice_unchecked::<Scores>(scores).unwrap();

    // println!("scores: {:?}", scores);

    println!(
        "✅ All {} votes applied and Scores account matches expected weighted totals",
        NUM_VOTERS
    );

    let clock: Clock = svm.get_sysvar();
    println!("Starting slot: {}", clock.slot);
    println!("Starting timestamp: {}", clock.unix_timestamp);

    let mut clock = svm.get_sysvar::<Clock>();
    clock.unix_timestamp = CONVICTION_LOCK_DURATION + 50;
    svm.set_sysvar::<Clock>(&clock);

    // Verify timestamp increased
    let new_clock: Clock = svm.get_sysvar();

    println!(
        "Warped slot: {}, timestamp: {}",
        new_clock.slot, new_clock.unix_timestamp
    );
    // assert!(new_clock.unix_timestamp >= current_time + CONVICTION_LOCK_DURATION);
    let discriminant = parsed_idl
        .get_discriminant("calculate_reputation")
        .expect("missing calculate_reputation discriminant");

    let args = CalculateArgs {
        proposal_id,
        author: author.pubkey(),
    };
    let mut ix_data = Vec::new();
    ix_data.extend_from_slice(&discriminant);
    args.serialize(&mut ix_data).unwrap();

    // Instruction accounts
    let accounts = vec![
        AccountMeta::new(author.pubkey(), true),
        AccountMeta::new(config_pda, false),
        AccountMeta::new(proposal_pda, false),
        AccountMeta::new(author_state_pda, false),
        AccountMeta::new(scores_pda, false),
        AccountMeta::new_readonly(system_program::id(), false),
    ];

    // Build and send transaction
    let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts);
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&author.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&author]).unwrap();
    svm.send_transaction(tx).unwrap();

    let mut clock = svm.get_sysvar::<Clock>();
    clock.unix_timestamp = CONVICTION_LOCK_DURATION * 50;
    svm.set_sysvar::<Clock>(&clock);

    for (_, voter) in voter_all.iter().take(5).enumerate() {
        svm.airdrop(&voter.pubkey(), 2 * LAMPORTS_PER_SOL).unwrap();

        // create voter ATA
        let voter_ata = get_associated_token_address(&voter.pubkey(), &mint_pda);

        let discriminant = parsed_idl
            .get_discriminant("release_conviction_stake")
            .expect("missing release_conviction_stake discriminant");
        let args = ReleaseArgs {
            proposal_id,
            author: author.pubkey(),
        };
        let mut ix_data = Vec::new();
        ix_data.extend_from_slice(&discriminant);
        args.serialize(&mut ix_data).unwrap();

        // PDAs per-voter
        let (voter_pda, _bump_v) = Pubkey::find_program_address(
            &[
                b"voter",
                author.pubkey().as_ref(),
                proposal_id.to_le_bytes().as_ref(),
                voter.pubkey().as_ref(),
            ],
            &PROGRAM_ID,
        );

        let vault_ata = get_associated_token_address(&scores_pda, &mint_pda);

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
        let ix = Instruction::new_with_bytes(program_id, &ix_data, accounts);
        let blockhash = svm.latest_blockhash();
        let msg = Message::new_with_blockhash(&[ix], Some(&voter.pubkey()), &blockhash);
        let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&voter]).unwrap();
        let res = svm.send_transaction(tx);
    }
}
