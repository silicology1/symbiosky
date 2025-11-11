pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("CphAocA6rLppXJi58CpNfym9kLDcEbuke1ohGJJGTm3z");

#[program]
pub mod symbiosky_contract {
    use super::*;

    pub fn process_initialize_config(ctx: Context<InitializeConfig>) -> Result<()> {
        process_initialize_config_handle(ctx)
    }

    pub fn initialize_proposal(ctx: Context<InitializeProposal>, evidence: String) -> Result<()> {
        initialize_proposal_handler(ctx, evidence)
    }

    pub fn reputation_conviction_vote(
        ctx: Context<VoteProposal>,
        _proposal_id: u64,
        _author: Pubkey,
        score: u8,
        conviction: u8,
        stake_amount: u64,
    ) -> Result<()> {
        conviction_vote_handler(ctx, _proposal_id, _author, score, conviction, stake_amount)
    }

    pub fn calculate_reputation(
        ctx: Context<CalculateReputation>,
        proposal_id: u64,
        author: Pubkey,
    ) -> Result<()> {
        calculate_reputation_handler(ctx, proposal_id, author)
    }

    pub fn release_author_stake(
        ctx: Context<ReleaseAuthorStake>,
        proposal_id: u64,
        author: Pubkey,
    ) -> Result<()> {
        release_author_stake_handler(ctx, proposal_id, author)
    }

    pub fn release_conviction_stake(
        ctx: Context<ReleaseConvictionStake>,
        proposal_id: u64,
        author: Pubkey,
    ) -> Result<()> {
        release_conviction_stake_handler(ctx, proposal_id, author)
    }
}
