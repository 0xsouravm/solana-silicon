// 1/ Revist PDAs
// 2/ Security

// PDAs
// Program Derived Address - Basically a public key with no private key 
//                         - No one can sign for it with a keypair
//                         - It lies off the ed25519 curve 
//                         - Stores program state storage
//                         - Derived using hash of seed, program_id and bump
//                         - Owner of PDA is the program

// Bump
// - Used to derive PDA
// - Extra byte, that pushes the point(address) of the curve - 1 byte = u8 - Max = 255 
// find_program_address - Finds the bump thru iteration - Generates bump
// create_program_address - Takes a given bump and verifies the address is off the curve - Verifies bump

// fn find_program_address(
//     seeds[],
//     program_id
// ) -> (PubKey, u8) {
//     for bump in (0..=255).rev() { // 255 -> 0 - canonical bump(largest valid bump) 200 196 32 7
//         seeds.to_vec();
//         seeds.push(bump)
//         let pubkey_result = create_program_address(seeds[], program_id);
//         match pubkey_result {
//             Ok(pubkey) => return (pubkey, bump)
//             Err(_) => println!("Not a Valid Bump");
//         }
//     }
// }

// Why canonical bump matters? - There might be multiple valid bumps for a given set of seeds and program_id. 
// This creates an attack vector. 

// Counter - 247, 200, 176, .... , 31 - A valid PDA

// Attack Vectors (Security and Auditing)
// 1. Missing Signer Check

// withdraw instruction

pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
    // withdraw to whoever is calling
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub authority: Signer<'info>, // I don't need a signature for this account
}

// Hrit Pub Key - 123 - 1 Mil Dollars

// 2. Reinitialization Attack
// Initialization -
// Step 1 - Allocate Memory(space) for the account
// Step 2 - Running your handler code


// init - Step 1 + Step 2 - First Run
// init - Step 1 - Already existing account - Throw error - Technically nothing is executed


// init_if_needed - Step 1 + Step 2 - First Run
// init_if_needed - Step 1(skip) + Step 2(This will run the handler)

// 3. PDA Collisions

// "alice" "bob" -> one account
// "alic" "ebob" -> another account

// Alice - BTC
// Alic - eBTC
 
// "Alice" + "BTC" + program_id -> Alice's BTC Account
// "Alic" + "eBTC" + program_id -> Alic's eBTC Account

// 4. Arithmetic Overflow Attack
Account - Balance - u64
u64::MAX -> deposit
Balance + deposit  =  wrap = 0
// Creeper - Silent but Deadly

