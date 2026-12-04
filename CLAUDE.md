# Hyperlicked

Perp DEX. Rust: HotStuff-2 consensus (`src/consensus`), exchange state machine (`src/app`), axum API (`src/api`), RocksDB (`src/storage`). Next.js UI in `web/`.

## Done means
- `cargo fmt && cargo clippy --all-targets && cargo test` pass. `tests/repo_invariants.rs` encodes the repo rules (no floats in deterministic modules, thiserror in domain modules, 500-line limit for new files, env vars in `.env.example`, EIP-712 Rust↔TS parity, frontend boundaries); fix the code its failure message points at, never add a file to `tests/legacy_large_files.txt`.
- Frontend changes: `cd web && bun run lint && bunx tsc --noEmit`.

## Judgment calls no check catches
- Block execution must be identical on every validator: integer units only (price i64 cents, size i64 1e-8 units), i128 for products, nothing from wall clock, RNG or HashMap iteration order may reach state.
- State that affects execution belongs in the state hash and in `AppSnapshot`; new snapshot fields need `#[serde(default)]` so old snapshots still load.
- Signed message layouts are a wire protocol shared by `src/crypto` and `web/lib/wallet/types.ts`; change both together.
