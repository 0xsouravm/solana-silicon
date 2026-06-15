use {
    anchor_lang::{
        prelude::Pubkey, solana_program::instruction::Instruction, system_program,
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    counter::{state::Counter, SEED},
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

/// Boots a fresh LiteSVM with the program loaded and a funded payer,
/// and returns the counter PDA.
fn setup() -> (LiteSVM, Keypair, Pubkey) {
    let program_id = counter::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/counter.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    let (counter_pda, _) = Pubkey::find_program_address(&[SEED.as_bytes()], &program_id);
    (svm, payer, counter_pda)
}

/// Signs and sends a single-instruction transaction, expiring the blockhash
/// afterwards so identical back-to-back instructions get distinct signatures.
fn send(svm: &mut LiteSVM, payer: &Keypair, instruction: Instruction) -> Result<(), String> {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer]).unwrap();
    let res = svm.send_transaction(tx);
    svm.expire_blockhash();
    res.map(|_| ()).map_err(|e| e.meta.logs.join("\n"))
}

fn initialize_ix(payer: &Keypair, counter_pda: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        counter::id(),
        &counter::instruction::Initialize {}.data(),
        counter::accounts::Initialize {
            payer: payer.pubkey(),
            counter: counter_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn increment_ix(counter_pda: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        counter::id(),
        &counter::instruction::Increment {}.data(),
        counter::accounts::Increment {
            counter: counter_pda,
        }
        .to_account_metas(None),
    )
}

fn decrement_ix(counter_pda: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        counter::id(),
        &counter::instruction::Decrement {}.data(),
        counter::accounts::Decrement {
            counter: counter_pda,
        }
        .to_account_metas(None),
    )
}

fn read_counter(svm: &LiteSVM, counter_pda: &Pubkey) -> Counter {
    let account = svm.get_account(counter_pda).unwrap();
    Counter::try_deserialize(&mut account.data.as_slice()).unwrap()
}

#[test]
fn test_initialize() {
    let (mut svm, payer, counter_pda) = setup();

    send(&mut svm, &payer, initialize_ix(&payer, counter_pda)).unwrap();

    let counter = read_counter(&svm, &counter_pda);
    assert_eq!(counter.count, 0);
}

#[test]
fn test_initialize_twice_fails() {
    let (mut svm, payer, counter_pda) = setup();

    send(&mut svm, &payer, initialize_ix(&payer, counter_pda)).unwrap();
    let res = send(&mut svm, &payer, initialize_ix(&payer, counter_pda));
    assert!(res.is_err(), "re-initializing the counter must fail");
}

#[test]
fn test_increment() {
    let (mut svm, payer, counter_pda) = setup();

    send(&mut svm, &payer, initialize_ix(&payer, counter_pda)).unwrap();
    send(&mut svm, &payer, increment_ix(counter_pda)).unwrap();
    send(&mut svm, &payer, increment_ix(counter_pda)).unwrap();
    send(&mut svm, &payer, increment_ix(counter_pda)).unwrap();

    let counter = read_counter(&svm, &counter_pda);
    assert_eq!(counter.count, 3);
}

#[test]
fn test_decrement() {
    let (mut svm, payer, counter_pda) = setup();

    send(&mut svm, &payer, initialize_ix(&payer, counter_pda)).unwrap();
    send(&mut svm, &payer, increment_ix(counter_pda)).unwrap();
    send(&mut svm, &payer, increment_ix(counter_pda)).unwrap();
    send(&mut svm, &payer, decrement_ix(counter_pda)).unwrap();

    let counter = read_counter(&svm, &counter_pda);
    assert_eq!(counter.count, 1);
}

#[test]
fn test_decrement_underflow_fails() {
    let (mut svm, payer, counter_pda) = setup();

    send(&mut svm, &payer, initialize_ix(&payer, counter_pda)).unwrap();
    let res = send(&mut svm, &payer, decrement_ix(counter_pda));

    let logs = res.expect_err("decrementing a zero counter must fail");
    assert!(logs.contains("Underflow"), "expected Underflow error, got:\n{logs}");

    // The failed transaction must not have changed state.
    let counter = read_counter(&svm, &counter_pda);
    assert_eq!(counter.count, 0);
}

#[test]
fn test_increment_before_initialize_fails() {
    let (mut svm, payer, counter_pda) = setup();

    let res = send(&mut svm, &payer, increment_ix(counter_pda));
    assert!(res.is_err(), "incrementing an uninitialized counter must fail");
}
