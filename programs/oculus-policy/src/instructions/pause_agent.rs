use anchor_lang::prelude::*;
use crate::state::Policy;
use crate::errors::OculusError;
use crate::events::AgentPaused;

#[derive(Accounts)]
pub struct PauseAgent<'info> {
    #[account(
        mut,
        has_one = owner @ OculusError::Unauthorized,
        seeds = [b"policy", policy.agent.as_ref()],
        bump = policy.bump,
    )]
    pub policy: Account<'info, Policy>,

    pub owner: Signer<'info>,
}

pub fn handler(ctx: Context<PauseAgent>, reason: u8) -> Result<()> {
    let clock = Clock::get()?;
    let p = &mut ctx.accounts.policy;
    p.paused = true;
    p.pause_reason = reason;
    emit!(AgentPaused {
        agent: p.agent,
        reason,
        at: clock.unix_timestamp,
    });
    Ok(())
}
