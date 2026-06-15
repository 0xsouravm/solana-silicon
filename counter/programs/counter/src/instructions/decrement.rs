use anchor_lang::prelude::*;

use crate::{constants::SEED, error::ErrorCode, state::Counter};

#[derive(Accounts)]
pub struct Decrement<'info> {
    #[account(mut, seeds = [SEED.as_bytes()], bump = counter.bump)]
    pub counter: Account<'info, Counter>,
}

pub fn decrement_handler(ctx: Context<Decrement>) -> Result<()> {
    let counter = &mut ctx.accounts.counter;
    counter.count = counter.count.checked_sub(1).ok_or(ErrorCode::Underflow)?;
    msg!("Counter decremented to {}", counter.count);
    Ok(())
}
