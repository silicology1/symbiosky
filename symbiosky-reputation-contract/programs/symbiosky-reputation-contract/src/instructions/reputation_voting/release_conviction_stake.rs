use crate::error::VotingError;
use crate::state::admin_config::Config;
use crate::state::reputation_proposal_state::Proposal;
use crate::state::reputation_voting_state::{Scores, UnlockTimeAndLockedAmount, Voter};
use crate::{SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};

use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};

/// Release conviction stake tokens after lock time ends
pub fn release_conviction_stake_handler(
    ctx: Context<ReleaseConvictionStake>,
    proposal_id: u64,
    author: Pubkey,
) -> Result<()> {
    let voter_account = &mut ctx.accounts.voter_account;
    let scores = &ctx.accounts.scores;
    let current_time = Clock::get()?.unix_timestamp;

    // Track total releasable amount
    let mut total_releasable: u64 = 0;

    // Iterate and mark releasable entries
    for entry in voter_account.unlock_time_locked_amount.iter_mut() {
        if !entry.lock_amount_released && current_time >= entry.unlock_time {
            total_releasable = total_releasable
                .checked_add(entry.locked_amount)
                .ok_or(VotingError::OverflowError)?;
            entry.lock_amount_released = true;
        }
    }

    // ✅ Nothing to release
    require!(total_releasable > 0, VotingError::NothingToRelease);

    // ✅ Transfer tokens back from vault to voter

    // ✅ Prepare transfer CPI (from vault back to voter)
    let transfer_cpi_accounts = TransferChecked {
        from: ctx.accounts.vault_token_account.to_account_info(),
        mint: ctx.accounts.mint_account.to_account_info(),
        to: ctx.accounts.voter_token_account.to_account_info(),
        authority: scores.to_account_info(), // vault authority is the Scores PDA
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();

    let proposal_id_bytes = proposal_id.to_le_bytes();

    // ✅ PDA signer seeds for `scores`
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"scores",
        author.as_ref(),
        &proposal_id_bytes.as_ref(),
        &[scores.bump],
    ]];

    // ✅ Create CPI context
    let cpi_context = CpiContext::new(cpi_program, transfer_cpi_accounts).with_signer(signer_seeds);

    // ✅ Perform transfer from vault → voter
    let decimals = ctx.accounts.mint_account.decimals;
    token_interface::transfer_checked(cpi_context, total_releasable, decimals)?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(proposal_id: u64, author: Pubkey)]
pub struct ReleaseConvictionStake<'info> {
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
        bump = proposal.bump
    )]
    pub proposal: Account<'info, Proposal>,

    #[account(
        seeds = [SEED_MINT_ACCOUNT],
        bump = config_account.bump_mint_account
    )]
    pub mint_account: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint_account,
        associated_token::authority = voter,
        associated_token::token_program = token_program
    )]
    pub voter_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_account,
        associated_token::authority = scores,
        associated_token::token_program = token_program
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [
            b"scores",
            author.key().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
        ],
        bump
    )]
    pub scores: Account<'info, Scores>,

    #[account(
        mut,
        seeds = [
            b"voter",
            author.key().as_ref(),
            proposal_id.to_le_bytes().as_ref(),
            voter.key().as_ref()
        ],
        bump
    )]
    pub voter_account: Account<'info, Voter>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
