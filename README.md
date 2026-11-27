# turbin_week4_assignment

An Anchor-based Solana program for exploring SPL Token-2022 mint and token-account extensions. The program demonstrates extension-aware mint creation and validation, transfer fees, frozen-by-default accounts for a KYC-style flow, confidential transfers, and token authority patterns.

## Program details

- **Program ID:** `FpaapicK2G64zfL738gCpVGnkHTr7gMypg923r8urZNy`
- **Default cluster:** localnet (`Anchor.toml`)
- **Token program:** Token-2022 for the extension workflows

## What it implements

- **Mint creation:** declarative extension setup, transfer-fee mints, remittance mints, confidential mints, and confidential mints with transfer fees.
- **Remittance and KYC flow:** remittance mints use transfer fees and default-frozen token accounts; an authorized freeze authority can thaw an account, and transfers calculate and apply the current epoch's configured fee.
- **Confidential transfers:** instructions to approve a confidential account, deposit tokens into its confidential balance, and apply pending balance using the supplied decryptable balance and credit counter.
- **Delegation and seizure:** owner-authorized token delegation and delegated transfers, plus transfer through a mint's permanent delegate. The combined seizable/confidential mint variant also configures confidential transfer and fee extensions.
- **Mint validation:** `assert_supported_mint` checks the mint's owner and rejects extensions outside its allowlist (mint close authority, metadata pointer, transfer-fee config, default account state, permanent delegate, and confidential transfer mint).

The `create_seizable_mint` instruction is currently a placeholder; it returns successfully without initializing a mint. The implemented combined seizable/confidential mint flow is exposed separately as `create_seizable_confidential_mint`.

## Project layout

```text
.
├── Anchor.toml
├── Cargo.toml
└── programs/turbin_week4_assignment
    ├── Cargo.toml
    ├── src
    │   ├── lib.rs             # Anchor program entry points and program ID
    │   └── instructions/      # Token-2022 instruction handlers
    └── tests                 # LiteSVM integration tests
```

## Prerequisites

- Rust 1.89.0 (the version pinned in `rust-toolchain.toml`)
- Solana SBF build tools and Anchor CLI compatible with the project's Anchor dependencies

## Build and test

Build the SBF program first. The integration tests load the generated program binary into LiteSVM from `target/deploy/turbin_week4_assignment.so`.

```sh
anchor build
cargo test --workspace
```

The test suite covers mint sizing and extension validation, transfer-fee and remittance flows, confidential-transfer lifecycles and fees, and Token-2022 authority behavior. The Anchor test script is also configured to run `cargo test`; the local validator is skipped.

## Configuration

`Anchor.toml` sets the provider cluster to `localnet` and the wallet to `~/.config/solana/id.json`. It also declares the program ID above. Tests use LiteSVM and create their own funded test accounts; they do not require a running local validator.
