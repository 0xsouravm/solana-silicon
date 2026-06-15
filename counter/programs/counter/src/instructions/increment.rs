use anchor_lang::prelude::*;

use crate::{constants::SEED, error::ErrorCode, state::Counter};

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut, seeds = [SEED.as_bytes()], bump = counter.bump)]
    pub counter: Account<'info, Counter>,
}

pub fn increment_handler(ctx: Context<Increment>) -> Result<()> {
    let counter = &mut ctx.accounts.counter;
    counter.count = counter.count.checked_add(1).ok_or(ErrorCode::Overflow)?;
    msg!("Counter incremented to {}", counter.count);
    Ok(())
}
