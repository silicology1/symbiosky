use crate::state::admin_config::Config;
use crate::{
    CONVICTION_LOCK_DURATION, CONVICTION_VOTE_DURATION, INITIAL_SUPPLY, MINT_DECIMALS,
    REPUTATION_SCORE_EXPIRATION, REPUTATION_STAKE, SEED_CONFIG_ACCOUNT, SEED_MINT_ACCOUNT,
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface},
};

use crate::events::InitializedConfig;

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    // Global configuration PDA
    #[account(
        init,
        payer = authority,
        space = 8 + Config::INIT_SPACE,
        seeds = [SEED_CONFIG_ACCOUNT],
        bump,
    )]
    pub config_account: Account<'info, Config>,

    // SYSKY Mint account
    #[account(
        init,
        payer = authority,
        seeds = [SEED_MINT_ACCOUNT],
        bump,
        mint::decimals = MINT_DECIMALS,
        mint::authority = mint_account, // The mint is self-authorized (programmatic mint)
        mint::freeze_authority = mint_account,
        mint::token_program = token_program
    )]
    pub mint_account: InterfaceAccount<'info, Mint>,

    /// The admin's token account (to hold initial minted SYSKY)
    #[account(
        init_if_needed,
        payer = authority,
        associated_token::mint = mint_account,
        associated_token::authority = authority,
        associated_token::token_program = token_program,
    )]
    pub admin_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn process_initialize_config_handle(ctx: Context<InitializeConfig>) -> Result<()> {
    // ✅ Save configuration data
    *ctx.accounts.config_account = Config {
        authority: ctx.accounts.authority.key(),
        mint_account: ctx.accounts.mint_account.key(),
        reputation_score_expiration: REPUTATION_SCORE_EXPIRATION,
        reputation_stake: REPUTATION_STAKE,
        conviction_lock_duration: CONVICTION_LOCK_DURATION,
        conviction_vote_duration: CONVICTION_VOTE_DURATION,
        bump: ctx.bumps.config_account,
        bump_mint_account: ctx.bumps.mint_account,
    };

    // ✅ Mint initial supply to the admin’s token account
    // Because mint authority = mint itself, we need to sign with mint PDA seeds
    let bump = ctx.bumps.mint_account;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_MINT_ACCOUNT, &[bump]]];

    let initial_supply: u64 = INITIAL_SUPPLY;

    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint_account.to_account_info(),
                to: ctx.accounts.admin_token_account.to_account_info(),
                authority: ctx.accounts.mint_account.to_account_info(),
            },
            signer_seeds,
        ),
        initial_supply,
    )?;

    msg!(
        "✅ SYSKY mint initialized with supply of {}",
        initial_supply
    );
    msg!(
        "✅ Tokens stored in admin ATA: {}",
        ctx.accounts.admin_token_account.key()
    );

    emit!(InitializedConfig {
        admin: ctx.accounts.authority.key(),
        initial_supply
    });

    Ok(())
}
