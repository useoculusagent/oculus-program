use anchor_lang::prelude::*;

/// A spending policy bound to a specific agent wallet.
///
/// `spent_window` is reset whenever `now - window_start_at >= window_seconds`.
/// Reset happens implicitly inside `check_spend` to keep the program stateless
/// w.r.t. cron-like maintenance.
#[account]
pub struct Policy {
    pub owner: Pubkey,
    pub agent: Pubkey,
    pub daily_limit_usdc: u64,
    pub window_seconds: u32,
    pub window_start_at: i64,
    pub spent_window: u64,
    pub paused: bool,
    pub pause_reason: u8,
    pub created_at: i64,
    pub bump: u8,
}

impl Policy {
    pub const SIZE: usize = 8     // discriminator
        + 32                       // owner
        + 32                       // agent
        + 8                        // daily_limit_usdc
        + 4                        // window_seconds
        + 8                        // window_start_at
        + 8                        // spent_window
        + 1                        // paused
        + 1                        // pause_reason
        + 8                        // created_at
        + 1;                       // bump
}
