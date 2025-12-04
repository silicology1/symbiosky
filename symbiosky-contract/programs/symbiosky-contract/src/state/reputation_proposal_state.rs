use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Proposal {
    pub author: Pubkey,
    #[max_len(32)]
    pub evidence: String,
    pub proposal_submit_time: i64,
    pub proposal_stake: u64,
    pub stake_released: bool,
    pub final_score: Option<u64>,
    pub score_updated_at: Option<i64>,
    pub reward_released: bool,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct AuthorState {
    pub author: Pubkey,
    pub proposal_id: u64,
    pub latest_proposal_submit_time: Option<i64>,
    pub final_score: Option<u64>,
    pub score_updated_at: Option<i64>,
}

#[account]
#[derive(InitSpace)]
pub struct ProposalRegistryEntry {
    pub proposal_address: Pubkey,
    pub author: Pubkey,
    pub local_proposal_id: u64,  // author-scoped ID
    pub global_proposal_id: u64, // global sequential ID
    pub created_at: i64,
}

#[account]
#[derive(InitSpace)]
pub struct ProposalCounter {
    pub count: u64,
}
