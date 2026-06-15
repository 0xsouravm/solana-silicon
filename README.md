# Solana with Silicon (2026)

Hands-on repository for the **Solana** track of the **Advancing With Rust** internship (2026).

This repo collects the on-chain programs written while working through Solana and
the [Anchor](https://www.anchor-lang.com/) framework, one project at a time. Each
project is a self-contained Anchor workspace so it can be built, tested, and
deployed on its own.

## Prerequisites

- [Rust toolchain](https://www.rust-lang.org/tools/install) (`rustc` + `cargo`)
  - Programs pin `rustc 1.89.0` via `rust-toolchain.toml`
- [Solana CLI](https://docs.solanalabs.com/cli/install) — built against `solana-cli 4.0.1` (Agave)
- [Anchor](https://www.anchor-lang.com/docs/installation) — built against `anchor-cli 1.0.1`
- A JS package manager (`yarn`) for the TypeScript tests

Check your install:

```sh
rustc --version
solana --version
anchor --version
```

## Programs

| Project | Program | What it covers |
|---------|---------|----------------|
| [`counter`](./counter) | `counter` | A PDA-backed counter: `initialize`, `increment`, `decrement`, with `InitSpace`, checked arithmetic, and a custom `Overflow` error |
| [`vault-demo`](./vault-demo) | `vault_demo` | Scaffold for a vault program — currently the `initialize` entrypoint, in progress |
| [`default-program`](./default-program) | `default_program` | The baseline `anchor init` scaffold, kept as a reference starting point |

### counter

The most fleshed-out project. Demonstrates **Program Derived Addresses (PDAs)**:

- `state.rs` — the `Counter` account (`count: u64`, `bump: u8`) deriving `InitSpace`.
- `initialize` — creates the counter PDA from a fixed seed.
- `increment` / `decrement` — mutate `count` using `checked_add` / `checked_sub`,
  returning the custom `ErrorCode::Overflow` on wrap-around.

The source files carry inline notes on why PDAs exist (no private key, addresses
derived from `hash(seed, program_id, bump)`) as a learning trail.

### vault-demo

An Anchor workspace being grown into a vault program. For now it exposes the
default `initialize` instruction; state and deposit/withdraw logic come next.

### default-program

An untouched `anchor init` workspace — a clean reference for the default project
layout (`initialize` greeting handler, empty `state`/`constants`/`error` modules).

## Building, testing, and deploying

Each project is its own Anchor workspace. `cd` into one first:

```sh
cd counter

anchor build      # compile the program to SBF
anchor test       # spin up a local validator and run the TS tests
anchor deploy      # deploy to the configured cluster (localnet by default)
```

The provider cluster is set to `localnet` in each `Anchor.toml`.

## Layout

```
solana-silicon/
├── counter/                 # PDA counter (initialize / increment / decrement)
│   ├── Anchor.toml
│   ├── programs/counter/    # on-chain program (Rust)
│   └── tests/               # TypeScript integration tests
├── vault-demo/              # vault program (work in progress)
│   ├── Anchor.toml
│   └── programs/vault-demo/
└── default-program/         # anchor init scaffold (reference)
    ├── Anchor.toml
    └── programs/default-program/
```
