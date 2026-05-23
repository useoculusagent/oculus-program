use anchor_lang::prelude::*;
use crate::state::Policy;
use crate::errors::OculusError;

#[derive(Accounts)]
pub struct ClosePolicy<'info> {
    #[account(
        mut,
        close = owner,
        has_one = owner @ OculusError::Unauthorized,
        seeds = [b"policy", policy.agent.as_ref()],
        bump = policy.bump,
    )]
    pub policy: Account<'info, Policy>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn handler(_ctx: Context<ClosePolicy>) -> Result<()> {
    Ok(())
}
