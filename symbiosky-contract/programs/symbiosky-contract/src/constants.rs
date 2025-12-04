use anchor_lang::prelude::*;

#[constant]
pub const SEED: &str = "anchor";
pub const SEED_CONFIG_ACCOUNT: &[u8] = b"config";
pub const SEED_SOL_ACCOUNT: &[u8] = b"sol";
pub const SEED_MINT_ACCOUNT: &[u8] = b"mint"; // Seed for native token mint account
pub const MINT_DECIMALS: u8 = 9;
pub const REPUTATION_SCORE_EXPIRATION: i64 = 3 * 30 * 24 * 60 * 60; // 3 months
pub const REPUTATION_STAKE: u64 = 1_00_000_000; // 0.1 SYSKY
pub const INITIAL_SUPPLY: u64 = 1_000_000 * 10u64.pow(MINT_DECIMALS as u32); // Mint initial supply (e.g., 1,000,000 SYSKY) to the admin’s token account
pub const CONVICTION_LOCK_DURATION: i64 = 30 * 24 * 60 * 60; // 30 days
pub const CONVICTION_VOTE_DURATION: i64 = 20 * 24 * 60 * 60; // 20 days
pub const SEED_PROPOSAL_REGISTRY_ENTRY: &[u8] = b"proposal_registry";
pub const SEED_GLOBAL_COUNTER: &[u8] = b"proposal_counter";
