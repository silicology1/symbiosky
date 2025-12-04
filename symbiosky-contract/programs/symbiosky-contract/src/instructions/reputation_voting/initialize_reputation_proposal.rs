use crate::error::VotingError;
use crate::shared::transfer_tokens;
use crate::state::admin_config::Config;
use crate::state::reputation_proposal_state::{
    AuthorState, Proposal, ProposalCounter, ProposalRegistryEntry,
};
use crate::{
    SEED_CONFIG_ACCOUNT, SEED_GLOBAL_COUNTER, SEED_MINT_ACCOUNT, SEED_PROPOSAL_REGISTRY_ENTRY,
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

pub fn initialize_proposal_handler(
    ctx: Context<InitializeProposal>,
    evidence: String,
) -> Result<()> {
    let clock = Clock::get()?;
    let author_state = &mut ctx.accounts.author_state;

    let config = &ctx.accounts.config_account;

    // ✅ Enforce cooldown: one proposal allowed every 3 months
    if let Some(last_time) = author_state.latest_proposal_submit_time {
        require!(
            clock.unix_timestamp - last_time >= config.reputation_score_expiration as i64,
            VotingError::CooldownPeriodActive
        );
    }

    // ✅ Transfer 0.1 SYSKY (REPUTATION_STAKE) from author to proposal vault
    transfer_tokens(
        &ctx.accounts.author_token_account,
        &ctx.accounts.proposal_vault,
        &config.reputation_stake,
        &ctx.accounts.mint_account,
        &ctx.accounts.author,
        &ctx.accounts.token_program,
    )?;

    *ctx.accounts.proposal = Proposal {
        author: ctx.accounts.author.key(),
        evidence,
        proposal_submit_time: clock.unix_timestamp,
        proposal_stake: config.reputation_stake,
        stake_released: false,
        final_score: None,
        score_updated_at: None,
        reward_released: false,
        bump: ctx.bumps.proposal,
    };

    let global_id = ctx.accounts.proposal_counter.count;
    ctx.accounts.proposal_counter.count += 1;

    let proposal_id = author_state
        .proposal_id
        .checked_add(1)
        .ok_or(VotingError::OverflowError)?;

    if author_state.proposal_id == 0 && author_state.latest_proposal_submit_time.is_none() {
        *ctx.accounts.author_state = AuthorState {
            author: ctx.accounts.author.key(),
            proposal_id: 0,
            latest_proposal_submit_time: Some(clock.unix_timestamp),
            final_score: None,
            score_updated_at: None,
        };

        *ctx.accounts.registry_entry = ProposalRegistryEntry {
            proposal_address: ctx.accounts.proposal.key(),
            author: ctx.accounts.author.key(),
            local_proposal_id: 0,
            global_proposal_id: global_id,
            created_at: clock.unix_timestamp,
        };
    } else {
        author_state.proposal_id = proposal_id;

        // Update timestamps
        author_state.author = ctx.accounts.author.key();
        author_state.latest_proposal_submit_time = Some(clock.unix_timestamp);

        *ctx.accounts.registry_entry = ProposalRegistryEntry {
            proposal_address: ctx.accounts.proposal.key(),
            author: ctx.accounts.author.key(),
            local_proposal_id: proposal_id,
            global_proposal_id: global_id,
            created_at: clock.unix_timestamp,
        };
    }

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeProposal<'info> {
    #[account(mut)]
    pub author: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_CONFIG_ACCOUNT],
        bump = config_account.bump
    )]
    pub config_account: Account<'info, Config>,

    /// Author’s SYSKY token account (payer of the stake)
    #[account(
        associated_token::mint = mint_account,
        associated_token::authority = author,
        associated_token::token_program = token_program,
    )]
    pub author_token_account: InterfaceAccount<'info, TokenAccount>,

    /// Vault to hold the proposal’s staked SYSKY (escrow or burn later)
    #[account(
        init_if_needed,
        payer = author,
        associated_token::mint = mint_account,
        associated_token::authority = proposal,
        associated_token::token_program = token_program,
    )]
    pub proposal_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [SEED_MINT_ACCOUNT],
        bump = config_account.bump_mint_account
    )]
    pub mint_account: InterfaceAccount<'info, Mint>,

    #[account(
        init_if_needed,
        payer = author,
        space = 8 + AuthorState::INIT_SPACE,
        seeds = [b"author_state", author.key().as_ref()],
        bump
    )]
    pub author_state: Account<'info, AuthorState>,

    #[account(
        init,
        payer = author,
        space = 8 + Proposal::INIT_SPACE,
        seeds = [
            b"proposal",
            author.key().as_ref(),
            &author_state.proposal_id.to_le_bytes().as_ref()
        ],
        bump
    )]
    pub proposal: Account<'info, Proposal>,
    #[account(
        init_if_needed,
        payer = author,
        space = 8 + ProposalCounter::INIT_SPACE,
        seeds = [SEED_GLOBAL_COUNTER],
        bump,
       )]
    pub proposal_counter: Account<'info, ProposalCounter>,

    // ✅ New registry entry (one per proposal)
    #[account(
           init,
           payer = author,
           space = 8 + ProposalRegistryEntry::INIT_SPACE,
           seeds = [
               SEED_PROPOSAL_REGISTRY_ENTRY,
               proposal_counter.count.to_le_bytes().as_ref()
           ],
           bump
       )]
    pub registry_entry: Account<'info, ProposalRegistryEntry>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
