use crate::shared::transfer_tokens;
use crate::state::admin_config::Config;
use crate::state::reputation_proposal_state::Proposal;
use crate::{SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};

use crate::error::VotingError;

use crate::state::reputation_voting_state::{Scores, UnlockTimeAndLockedAmount, Voter};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
        close_account, transfer_checked, CloseAccount, Mint, TokenAccount, TokenInterface,
        TransferChecked,
    },
};

pub fn conviction_vote_handler(
    ctx: Context<VoteProposal>,
    _proposal_id: u64,
    _author: Pubkey,
    score: u8,
    conviction: u8,
    stake_amount: u64,
) -> Result<()> {
    require!(conviction <= 6, VotingError::InvalidConviction);

    // ✅ Validate score range
    require!(score <= 10, VotingError::InvalidScore);

    let scores = &mut ctx.accounts.scores;
    let voter_account = &mut ctx.accounts.voter_account;
    let proposal = &ctx.accounts.proposal;
    let config = &ctx.accounts.config_account;

    // // ✅ Check if voter has already voted
    // require!(!voter_account.voted, VotingError::AlreadyVoted);

    let conviction_vote_duration = config.conviction_vote_duration;
    let proposal_submit_time = proposal.proposal_submit_time;

    // Get current on-chain time
    let clock = Clock::get()?;
    let current_time = clock.unix_timestamp;

    let conviction_voting_end_time = proposal_submit_time
        .checked_add(conviction_vote_duration)
        .ok_or(VotingError::OverflowError)?;

    // Ensure vote happens within conviction vote duration
    require!(
        current_time <= conviction_voting_end_time,
        VotingError::VotePeriodExpired
    );

    // ✅ Get conviction weight
    let weight = conviction_weight(conviction, stake_amount)?;

    // Initialize score it scores.count is empty:
    if scores.counts.is_empty() {
        scores.counts = [0u64; 11]; // initialize all score counts
    }

    scores.bump = ctx.bumps.scores;

    // ✅ Multiply score by conviction weight
    let effective_vote = (score as u64)
        .checked_mul(weight)
        .ok_or(VotingError::OverflowError)?;

    // ✅ Increment the weighted vote
    scores.counts[score as usize] = scores.counts[score as usize]
        .checked_add(effective_vote)
        .ok_or(VotingError::OverflowError)?;
    // ✅ Mark voter as voted
    voter_account.voted = true;

    // ✅ Lock tokens
    let lock_amount: u64 = stake_amount; // stake amount
    let lock_duration = config.conviction_lock_duration * (conviction as i64); // days = conviction * lock duration given in config

    let new_entry = UnlockTimeAndLockedAmount {
        vote: score,
        conviction,
        locked_amount: lock_amount,
        unlock_time: Clock::get()?.unix_timestamp + lock_duration,
        lock_amount_released: false,
    };

    // Push it into the Vec
    voter_account.unlock_time_locked_amount.push(new_entry);

    // ✅ Transfer Conviction SYSKY from author to proposal vault
    transfer_tokens(
        &ctx.accounts.voter_token_account,
        &ctx.accounts.vault_token_account,
        &lock_amount,
        &ctx.accounts.mint_account,
        &ctx.accounts.voter,
        &ctx.accounts.token_program,
    )?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(proposal_id: u64, author: Pubkey)]
pub struct VoteProposal<'info> {
    #[account(mut)]
    pub voter: Signer<'info>,

    #[account(
        seeds = [SEED_CONFIG_ACCOUNT],
        bump = config_account.bump
    )]
    pub config_account: Account<'info, Config>,

    #[account(
        seeds = [
            b"proposal",
            author.key().as_ref(),
            &proposal_id.to_le_bytes().as_ref()
        ],
        bump
    )]
    pub proposal: Account<'info, Proposal>,

    // ✅ SPL Token mint (your native token)
    #[account(
        seeds = [SEED_MINT_ACCOUNT],
        bump = config_account.bump_mint_account
    )]
    pub mint_account: InterfaceAccount<'info, Mint>,

    #[account(
          associated_token::mint = mint_account,
          associated_token::authority = voter,
          associated_token::token_program = token_program,
      )]
    pub voter_token_account: InterfaceAccount<'info, TokenAccount>,

    // ✅ PDA vault to hold locked tokens
    #[account(
            init_if_needed, // double check it, init_if_needed or just init
            payer = voter,
            associated_token::mint = mint_account,
            associated_token::authority = scores,
            associated_token::token_program = token_program,
        )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = voter,
        space = 8 + Scores::INIT_SPACE,
        seeds = [
            b"scores",
            author.key().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
        ],
        bump
    )]
    pub scores: Account<'info, Scores>,

    #[account(
        init_if_needed, // May be its init, can vote once.
        payer = voter,
        space = 8 + Voter::INIT_SPACE,
        seeds = [
            b"voter",
            author.key().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
            voter.key().as_ref()
        ],
        bump
    )]
    pub voter_account: Account<'info, Voter>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn conviction_weight(conviction: u8, stake_amount: u64) -> Result<u64> {
    Ok(conviction as u64 * stake_amount)
}
