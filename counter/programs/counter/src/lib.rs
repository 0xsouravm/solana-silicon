pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("2x9Z71zUo5YNyV1T7UrzoGNDYPrNpcaDCuzyWEP2StZv");

// 1 - PDA Derivation
// 2 - Identity Defense 

#[program]
pub mod counter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> { // instruction
        initialize_handler(ctx)
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        increment_handler(ctx)
    }

    pub fn decrement(ctx: Context<Decrement>) -> Result<()> {
        decrement_handler(ctx)
    }
}
