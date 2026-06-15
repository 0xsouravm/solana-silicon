use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: u64,
    pub bump: u8, // PDA concept
} 

// hash(account:counter)[..8]
// hash(account:keyboard)[..8]

// Random Address
// PDA - Program Derived Address

// Normal Account - Private + Public Key

// PDA - No Private Key

// ed25519 - equation - curve 

// Why PDA?
// 1/ Can't have private keys - someone controls the account
// 2/ Derive addresses from certain values. hash(seed = counter, program_id = declare_id!(), bump) - PDA

// BPF Loader
// Rust -> SBF

// hash(seed = counter, program_id = declare_id!(), bump) - PDA1

// hash(seed = keyboard, program_id = declare_id!(), bump) - PDA2
