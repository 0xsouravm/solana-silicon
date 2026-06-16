use anchor_lang::prelude::*;

use crate::{constants::SEED, state::Counter};

// struct Student<'unga> {
//     name: &'unga str
// }

// Discriminator - Differentiator - Tag


#[derive(Accounts)]
pub struct Initialize<'info> { // Accounts Context Struct 
    #[account(mut)] // 1 - Mutable - Lamports will decrease - Hence the account undergoes changes - Hence Mutable
    pub payer: Signer<'info>,

    #[account(init, payer = payer, space = 8 + Counter::INIT_SPACE, seeds = [SEED.as_bytes()], bump)]
    pub counter: Account<'info, Counter>,

    pub system_program: Program<'info, System>, // Solana built-in native program.
} // Syntactic Sugar

pub fn initialize_handler(ctx: Context<Initialize>) -> Result<()> {
    let counter = &mut ctx.accounts.counter;
    counter.count = 0;
    counter.bump = ctx.bumps.counter; // 30000
    msg!("Counter initialized at {}", counter.key());
    Ok(())
}


// Every Instruction Needs a Context
// Context - All accounts that are touched by that instruction







// Context<T>
// Context<Initialize>



// Initiali