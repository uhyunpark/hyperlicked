# HyperLicked Frontend

Next.js 15 + Tailwind + Zustand trading UI for the hyperlicked node.

```bash
bun install
cargo run --bin hl-server        # backend on :8080 (from repo root, separate terminal)
bun run dev                      # http://localhost:3000
bun run lint && bunx tsc --noEmit
```

Configuration is read in `lib/config.ts` (`NEXT_PUBLIC_API_URL`, `NEXT_PUBLIC_WS_URL`,
`NEXT_PUBLIC_CHAIN_ID`, `NEXT_PUBLIC_EIP712_*`, …); every variable has a dev default there.
The EIP-712 domain and types must match the backend; `cargo test --test repo_invariants` checks that.
