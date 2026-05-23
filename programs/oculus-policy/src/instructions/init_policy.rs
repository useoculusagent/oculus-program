use anchor_lang::prelude::*;
use crate::state::Policy;
use crate::errors::OculusError;

#[derive(Accounts)]
#[instruction(agent: Pubkey)]
pub struct InitPolicy<'info> {
    #[account(
        init,
        payer = owner,
        space = Policy::SIZE,
        seeds = [b"policy", agent.as_ref()],
        bump
    )]
    pub policy: Account<'info, Policy>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitPolicy>,
    agent: Pubkey,
    daily_limit_usdc: u64,
    window_seconds: u32,
) -> Result<()> {
    require!(daily_limit_usdc > 0, OculusError::ZeroAmount);
    require!(daily_limit_usdc <= 1_000_000_000_000, OculusError::LimitTooHigh);
    require!(
        (60..=86_400).contains(&window_seconds),
        OculusError::InvalidWindow
    );

    let clock = Clock::get()?;
    let p = &mut ctx.accounts.policy;
    p.owner = ctx.accounts.owner.key();
    p.agent = agent;
    p.daily_limit_usdc = daily_limit_usdc;
    p.window_seconds = window_seconds;
    p.window_start_at = clock.unix_timestamp;
    p.spent_window = 0;
    p.paused = false;
    p.pause_reason = 0;
    p.created_at = clock.unix_timestamp;
    p.bump = ctx.bumps.policy;

    Ok(())
}
