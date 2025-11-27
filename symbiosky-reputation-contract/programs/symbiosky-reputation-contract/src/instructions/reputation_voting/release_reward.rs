use anchor_lang::prelude::*;

use crate::error::VotingError;
use crate::state::admin_config::Config;

use crate::state::reputation_proposal_state::Proposal;
use crate::{MINT_DECIMALS, SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};
pub fn calculate_reward(final_score: u64) -> Result<u64> {
    // Score must be 0–10
    if final_score > 10 {
        return Err(VotingError::InvalidScore.into());
    }

    let decimals = 10u64.pow(MINT_DECIMALS as u32);

    match final_score {
        0 => Ok(0),

        // 1–4 → 0.1, 0.2, 0.3, 0.4 tokens
        1..=4 => final_score
            .checked_mul(decimals / 10)
            .ok_or(VotingError::OverflowError.into()),

        // 5–10 → 5–10 tokens
        5..=10 => final_score
            .checked_mul(decimals)
            .ok_or(VotingError::OverflowError.into()),

        _ => Err(VotingError::InvalidScore.into()),
    }
}

pub fn release_reputation_reward_handler(
    ctx: Context<ReleaseReputationReward>,
    _proposal_id: u64,
    author: Pubkey,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let mint = &ctx.accounts.mint_account;
    let config = &ctx.accounts.config_account;

    // --------------------------------
    // ❌ Prevent double release
    // --------------------------------
    require!(
        !proposal.reward_released,
        VotingError::RewardAlreadyReleased
    );

    // --------------------------------
    // ❌ Score must exist
    // --------------------------------
    let final_score = proposal.final_score.ok_or(VotingError::FinalScoreNotSet)?;

    // --------------------------------
    // ❌ Ensure score was calculated in time window
    // --------------------------------
    let updated_at = proposal
        .score_updated_at
        .ok_or(VotingError::FinalScoreNotSet)?;

    let now = Clock::get()?.unix_timestamp;

    require!(
        now <= updated_at + config.reputation_score_expiration,
        VotingError::ScoreExpired
    );

    // --------------------------------
    // 💰 Calculate reward amount
    // --------------------------------
    let reward_amount: u64 = calculate_reward(final_score)?;

    // --------------------------------
    // 🧾 Sign with mint PDA
    // --------------------------------
    let bump = config.bump_mint_account;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_MINT_ACCOUNT, &[bump]]];

    // --------------------------------
    // 💸 Mint reward tokens to author
    // --------------------------------
    anchor_spl::token_interface::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            anchor_spl::token_interface::MintTo {
                mint: mint.to_account_info(),
                to: ctx.accounts.author_token_account.to_account_info(),
                authority: mint.to_account_info(),
            },
            signer_seeds,
        ),
        reward_amount,
    )?;

    // Mark released
    proposal.reward_released = true;

    msg!("✅ Released {} tokens to author {}", reward_amount, author);

    Ok(())
}

#[derive(Accounts)]
#[instruction(proposal_id: u64, author: Pubkey)]
pub struct ReleaseReputationReward<'info> {
    #[account(mut)]
    pub signer: Signer<'info>, // Anyone can trigger release (not just author)

    #[account(
        seeds = [SEED_CONFIG_ACCOUNT],
        bump = config_account.bump
    )]
    pub config_account: Account<'info, Config>,

    #[account(
        mut,
        seeds = [
            b"proposal",
            proposal.author.key().as_ref(),
            &proposal_id.to_le_bytes().as_ref()
        ],
        bump = proposal.bump,
        constraint = proposal.author == author @ VotingError::InvalidAuthor
    )]
    pub proposal: Account<'info, Proposal>,

    /// ATA to receive reward
    #[account(
        mut,
        associated_token::mint = mint_account,
        associated_token::authority = proposal.author,
        associated_token::token_program = token_program
    )]
    pub author_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        seeds = [SEED_MINT_ACCOUNT],
        bump = config_account.bump_mint_account
    )]
    pub mint_account: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
