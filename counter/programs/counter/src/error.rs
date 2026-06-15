use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Counter overflow: count is already at u64::MAX")]
    Overflow,
    #[msg("Counter underflow: count is already zero")]
    Underflow,
}
