use crate::shared::transfer_tokens;
use crate::state::admin_config::Config;
use crate::state::reputation_proposal_state::{AuthorState, Proposal};
use crate::{SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};

use crate::error::VotingError;

use crate::state::reputation_voting_state::Scores;
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
        close_account, transfer_checked, CloseAccount, Mint, TokenAccount, TokenInterface,
        TransferChecked,
    },
};

pub fn calculate_score(counts: [u64; 11]) -> u64 {
    let mut weighted_sum = 0u128;
    let mut total_weight = 0u128;

    for (score, &weight) in counts.iter().enumerate() {
        weighted_sum = weighted_sum.saturating_add(score as u128 * weight as u128);
        total_weight = total_weight.saturating_add(weight as u128);
    }

    if total_weight == 0 {
        return 0; // no votes yet
    }

    match weighted_sum.checked_div(total_weight) {
        Some(result) => result as u64,
        None => 0, // fallback if division somehow fails (shouldn’t happen here)
    }
}

pub fn calculate_reputation_handler(
    ctx: Context<CalculateReputation>,
    _proposal_id: u64,
    _author: Pubkey,
) -> Result<()> {
    let scores = &mut ctx.accounts.scores;
    let proposal = &mut ctx.accounts.proposal;
    let config = &ctx.accounts.config_account;
    let author_state = &mut ctx.accounts.author_state;

    require!(
        proposal.final_score.is_none(),
        VotingError::FinalScoreAlreadySet
    );

    let clock = Clock::get()?;
    let current_time = clock.unix_timestamp;

    let conviction_vote_duration = config.conviction_vote_duration;
    let proposal_submit_time = proposal.proposal_submit_time;

    let score_calculation_time = proposal_submit_time
        .checked_add(conviction_vote_duration)
        .ok_or(VotingError::OverflowError)?;

    require!(
        current_time > score_calculation_time,
        VotingError::ScoreTimeNotReached
    );

    msg!("current_time: {}", current_time);
    msg!("score_calculation_time: {}", score_calculation_time);

    // Calculate reputation based on proposal outcome and voter's contribution
    let mean = calculate_score(scores.counts);

    proposal.final_score = Some(mean);
    proposal.score_updated_at = Some(current_time);
    author_state.final_score = Some(mean);
    author_state.score_updated_at = Some(current_time);
    Ok(())
}

#[derive(Accounts)]
#[instruction(proposal_id: u64, author: Pubkey)]
pub struct CalculateReputation<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        seeds = [SEED_CONFIG_ACCOUNT],
        bump = config_account.bump
    )]
    pub config_account: Account<'info, Config>,

    #[account(
        mut,
        seeds = [
            b"proposal",
            author.key().as_ref(),
            &proposal_id.to_le_bytes().as_ref()
        ],
        bump
    )]
    pub proposal: Account<'info, Proposal>,

    #[account(
        mut,
        seeds = [b"author_state", author.key().as_ref()],
        bump
    )]
    pub author_state: Account<'info, AuthorState>,

    #[account(
        seeds = [
            b"scores",
            author.key().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
        ],
        bump
    )]
    pub scores: Account<'info, Scores>,

    pub system_program: Program<'info, System>,
}
