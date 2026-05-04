//! Internal helpers — kept here so they stay BPF-cheap and inline.

pub const SECONDS_PER_HOUR: i64 = 3_600;
pub const SECONDS_PER_DAY: i64 = 86_400;

#[inline(always)]
pub fn saturating_window_remaining(limit: u64, spent: u64) -> u64 {
    limit.saturating_sub(spent)
}

// maintenance pass 10

// maintenance pass 15

// pass 31

// pass 53

// pass 56

// pass 58

// pass 87

// pass 92
