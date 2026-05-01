use anchor_lang::prelude::*;

#[error_code]
pub enum OculusError {
    #[msg("Spending exceeds the policy daily limit")]
    LimitExceeded,

    #[msg("Policy is currently paused — cannot spend")]
    PolicyPaused,

    #[msg("Caller is not the policy owner")]
    Unauthorized,

    #[msg("Provided amount is zero")]
    ZeroAmount,

    #[msg("Window seconds must be between 60 and 86400")]
    InvalidWindow,

    #[msg("Daily limit cannot exceed 1_000_000 USDC")]
    LimitTooHigh,
}

// pass 3

// pass 27

// pass 42

// pass 52

// pass 55

// pass 64

// pass 76

// pass 88

// pass 90
