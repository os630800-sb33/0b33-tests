# 0b33-tests

Test and verification suite for the [`subscription_vault`](../0b33) contract.

This repo holds all unit tests, integration tests, benches, and formal verification
that were previously embedded in the contract crate. The production contract code
lives in `0b33/` at the same level; this repo depends on it via a local path dependency.

## Structure

```
stellabill-tests/
├── Cargo.toml
└── contracts/
    └── subscription_vault/
        ├── Cargo.toml
        ├── src/
        │   ├── lib.rs           # Re-exports contract crate + declares all test modules
        │   ├── test.rs
        │   ├── test_helpers.rs
        │   ├── test_utils/      # Shared test fixtures and setup helpers
        │   └── test_*.rs        # Per-feature unit test modules
        ├── tests/               # Integration tests (cargo [[test]] entries)
        ├── benches/             # Gas / performance benchmarks
        ├── verification/        # Property-based and formal verification
        └── kani/                # Kani model-checking harnesses
```

## Running tests

```bash
# From this directory
cargo test

# Specific integration test
cargo test --test channel_account_auth
```

## Prerequisites

- Rust stable (same version as the contract crate)
- `0b33/` must be present at the path `../0b33`
  relative to this repo (the default layout when both are cloned side by side)
