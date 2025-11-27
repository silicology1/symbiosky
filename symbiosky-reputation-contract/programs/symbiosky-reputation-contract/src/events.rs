use anchor_lang::prelude::*;

#[event]
pub struct InitializedConfig {
    pub admin: Pubkey,
    pub initial_supply: u64,
}
