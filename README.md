# Hyperlicked

High performance blockchain built for perpdex inspired by Hyperliquid. Can also be used as a standalone perpdex starter.

## Quick Start

### Backend
```bash
# Run API server (default port 8080)
cargo run --bin hl-server

# Run with custom config
PORT=3000 BLOCK_TIME_MS=50 cargo run --bin hl-server

# Run consensus-only node
cargo run --bin hl-node

# Build release
cargo build --release
```

### Frontend
```bash
cd web && bun run dev
```

### Process Supervisor (Production)
```bash
# Run as validator
cargo run --bin hl-visor run-validator

# Run as RPC node
cargo run --bin hl-visor run-non-validator
```

### Tests
```bash
cargo test
```

## Environment Variables

See [`.env.example`](.env.example). It lists every variable the binaries read (a test fails if one is missing), with defaults.

## Documentation

- **CLAUDE.md** - Agent instructions (only what CI can't check)
- **docs/blockchain/ROADMAP.md** - Current status and next steps

## Tech Stack

| Layer | Technology |
|-------|------------|
| Consensus | Rust (HotStuff-2, 2-chain commit, BLS signatures) |
| Matching Engine | BTreeMap orderbook, price-time priority |
| API | axum (REST + WebSocket) |
| Frontend | Next.js 15 + Tailwind + Zustand |
| Signing | EIP-712 (customers), BLS12-381 (validators) |

## References

- [HotStuff-2 paper](https://eprint.iacr.org/2023/397) (2-chain commit, pacemaker)
- [Hyperliquid docs](https://hyperliquid.gitbook.io/)
