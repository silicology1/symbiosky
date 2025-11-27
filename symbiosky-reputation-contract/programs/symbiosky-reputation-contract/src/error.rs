use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Custom error message")]
    CustomError,
}

#[error_code]
pub enum VotingError {
    #[msg("Invalid score (must be between 0–10).")]
    InvalidScore,
    #[msg("Invalid conviction (must be between 0–6).")]
    InvalidConviction,
    #[msg("No votes yet.")]
    NoVotes,
    #[msg("Already Voted.")]
    AlreadyVoted,
    #[msg("Unauthorized.")]
    Unauthorized,
    #[msg("No space left.")]
    NoSpaceLeft,
    #[msg("Invalid account owner.")]
    InvalidAccountOwner,
    #[msg("Overflow error.")]
    OverflowError,
    #[msg("Cooldown period active.")]
    CooldownPeriodActive,
    #[msg("Vote period expired.")]
    VotePeriodExpired,
    #[msg("Score time not reached.")]
    ScoreTimeNotReached,
    #[msg("Final score already set.")]
    FinalScoreAlreadySet,
    #[msg("Score not calculated.")]
    ScoreNotCalculated,
    #[msg("Stake already released.")]
    StakeAlreadyReleased,
    #[msg("Nothing to release.")]
    NothingToRelease,
    #[msg("Invalid author.")]
    InvalidAuthor,
    #[msg("Final score not set.")]
    FinalScoreNotSet,
    #[msg("Score expired.")]
    ScoreExpired,
    #[msg("Reward already released.")]
    RewardAlreadyReleased,
}
