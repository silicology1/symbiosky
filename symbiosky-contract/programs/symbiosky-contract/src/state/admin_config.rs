use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace, Debug)]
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
