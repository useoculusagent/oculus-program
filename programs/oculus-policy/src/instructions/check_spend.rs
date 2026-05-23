use anchor_lang::prelude::*;
use crate::state::Policy;
use crate::errors::OculusError;
use crate::events::{SpendChecked, LimitBreached};

#[derive(Accounts)]
pub struct CheckSpend<'info> {
    #[account(
        mut,
        seeds = [b"policy", policy.agent.as_ref()],
        bump = policy.bump,
    )]
    pub policy: Account<'info, Policy>,

    /// The agent wallet signing the spend.
    pub agent: Signer<'info>,
}

pub fn handler(ctx: Context<CheckSpend>, amount_usdc: u64, _memo: [u8; 32]) -> Result<()> {
    let p = &mut ctx.accounts.policy;
    require!(!p.paused, OculusError::PolicyPaused);
    require!(amount_usdc > 0, OculusError::ZeroAmount);
    require!(
        ctx.accounts.agent.key() == p.agent,
        OculusError::Unauthorized
    );

    let clock = Clock::get()?;
    let now = clock.unix_timestamp;

    // Roll the window if expired.
    if now - p.window_start_at >= p.window_seconds as i64 {
        p.window_start_at = now;
        p.spent_window = 0;
    }

    let next = p.spent_window.saturating_add(amount_usdc);
    if next > p.daily_limit_usdc {
        emit!(LimitBreached {
            agent: p.agent,
            attempted: amount_usdc,
            limit: p.daily_limit_usdc,
            spent_window: p.spent_window,
            at: now,
        });
        return err!(OculusError::LimitExceeded);
    }

    p.spent_window = next;
    emit!(SpendChecked {
        agent: p.agent,
        amount_usdc,
        spent_window: p.spent_window,
        limit: p.daily_limit_usdc,
        at: now,
    });

    Ok(())
}
