use anchor_lang::prelude::*;

#[event]
pub struct SpendChecked {
    pub agent: Pubkey,
    pub amount_usdc: u64,
    pub spent_window: u64,
    pub limit: u64,
    pub at: i64,
}

#[event]
pub struct LimitBreached {
    pub agent: Pubkey,
    pub attempted: u64,
    pub limit: u64,
    pub spent_window: u64,
    pub at: i64,
}

#[event]
pub struct AgentPaused {
    pub agent: Pubkey,
    pub reason: u8,
    pub at: i64,
}
