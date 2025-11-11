use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Scores {
    pub counts: [u64; 11], // 0–10 scores
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Voter {
    pub voted: bool,
    #[max_len(10)]
    pub unlock_time_locked_amount: Vec<UnlockTimeAndLockedAmount>, // Unix timestamp when tokens can be unlocked
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default, InitSpace)]
pub struct UnlockTimeAndLockedAmount {
    pub vote: u8,
    pub locked_amount: u64,
    pub unlock_time: i64,
    pub lock_amount_released: bool,
    pub conviction: u8,
}
