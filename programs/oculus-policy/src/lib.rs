//! Oculus Policy Program
//!
//! Solana program that enforces spending policies for AI agent wallets.
//! Every outbound transfer must pass through `check_spend` which validates
//! the daily budget remaining; on overrun, the transaction is rejected
//! before settlement and an event is emitted for off-chain reimbursement.

use anchor_lang::prelude::*;

pub mod errors;
pub mod events;
pub mod state;
pub mod instructions;
pub mod util;

use instructions::*;

declare_id!("OcuLus1111111111111111111111111111111111111");

#[program]
pub mod oculus_policy {
    use super::*;

    pub fn init_policy(
        ctx: Context<InitPolicy>,
        agent: Pubkey,
        daily_limit_usdc: u64,
        window_seconds: u32,
    ) -> Result<()> {
        instructions::init_policy::handler(ctx, agent, daily_limit_usdc, window_seconds)
    }

    pub fn check_spend(
        ctx: Context<CheckSpend>,
        amount_usdc: u64,
        memo: [u8; 32],
    ) -> Result<()> {
        instructions::check_spend::handler(ctx, amount_usdc, memo)
    }

    pub fn pause_agent(ctx: Context<PauseAgent>, reason: u8) -> Result<()> {
        instructions::pause_agent::handler(ctx, reason)
    }

    pub fn close_policy(ctx: Context<ClosePolicy>) -> Result<()> {
        instructions::close_policy::handler(ctx)
    }
}

// maintenance pass 1

// maintenance pass 2

// pass 17

// pass 38

// pass 48

// pass 83

// pass 86

// pass 93

// pass 114
