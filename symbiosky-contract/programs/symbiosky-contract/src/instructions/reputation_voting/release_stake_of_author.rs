use crate::error::VotingError;
use crate::shared::transfer_tokens;
use crate::state::admin_config::Config;
use crate::state::reputation_proposal_state::Proposal;
use crate::{SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};

pub fn release_author_stake_handler(
    ctx: Context<ReleaseAuthorStake>,
    proposal_id: u64,
    _author: Pubkey,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let config = &ctx.accounts.config_account;

    // ✅ Ensure proposal final score exists
    require!(
        proposal.final_score.is_some(),
        VotingError::ScoreNotCalculated
    );

    // ✅ Ensure stake hasn't already been released
    require!(!proposal.stake_released, VotingError::StakeAlreadyReleased);

    // Transfer token to author:

    // ✅ Prepare transfer CPI (refund from proposal vault to author)
    let transfer_cpi_accounts = TransferChecked {
        from: ctx.accounts.proposal_vault.to_account_info(),
        mint: ctx.accounts.mint_account.to_account_info(),
        to: ctx.accounts.author_token_account.to_account_info(),
        authority: proposal.to_account_info(), // proposal PDA is the vault authority
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();

    let proposal_id_bytes = proposal_id.to_le_bytes();

    // ✅ PDA signer seeds for proposal (authority of the vault)
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"proposal",
        _author.as_ref(),
        &proposal_id_bytes.as_ref(),
        &[proposal.bump],
    ]];

    // ✅ Create CPI context
    let cpi_context = CpiContext::new(cpi_program, transfer_cpi_accounts).with_signer(signer_seeds);

    let decimals = ctx.accounts.mint_account.decimals;
    let refund_amount = proposal.proposal_stake; // Assuming `author_stake` is stored in proposal

    // ✅ Transfer tokens from proposal vault to author
    token_interface::transfer_checked(cpi_context, refund_amount, decimals)?;

    proposal.stake_released = true;

    Ok(())
}

#[derive(Accounts)]
#[instruction(proposal_id: u64, author: Pubkey)]
pub struct ReleaseAuthorStake<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        seeds = [SEED_CONFIG_ACCOUNT],
        bump = config_account.bump
    )]
    pub config_account: Account<'info, Config>,

    /// ✅ Proposal account where stake and score are tracked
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

    /// ✅ Proposal vault holding staked SYSKY
    #[account(
        mut,
        associated_token::mint = mint_account,
        associated_token::authority = proposal,
        associated_token::token_program = token_program,
    )]
    pub proposal_vault: InterfaceAccount<'info, TokenAccount>,

    /// ✅ Author token account to receive released SYSKY
    #[account(
        mut,
        associated_token::mint = mint_account,
        associated_token::authority = author,
        associated_token::token_program = token_program,
    )]
    pub author_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [SEED_MINT_ACCOUNT],
        bump = config_account.bump_mint_account
    )]
    pub mint_account: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
