# Inventory of agent-facing text (as of `4708b73`)

40 files, 240,504 bytes. Final state after the eval ([REPORT.md](REPORT.md)): `CLAUDE.md` 1,142 B + `.claude/settings.json` 361 B. **Restates**: the claim restates code, types or config (delete).
**Enforce**: the claim can be checked mechanically (convert, then delete). **Judgment**: the
claim is irreducible (keep only if concise). Each claim was checked against the code. "Stale"
means the claim contradicts the code.

| File | Bytes | Restates | Enforce | Judgment | Notable findings | Disposition |
|---|---:|---|---|---|---|---|
| `CLAUDE.md` | 3,241 | stack table, layout tree, commands | integer math, 500 LOC, thiserror, no floats, sig-verify-in-prod | determinism, interface migration | 500-LOC rule violated by 28 files; nothing enforced any rule | Rewritten, 1.1 KB |
| `src/app/CLAUDE.md` | 3,061 | module map, MarketConfig table, tx→bucket table, constants | bucket coverage (exhaustive `match`) | insurance-fund flow | **5/14 MarketConfig defaults stale** (tick, lot, max funding, max orders, EMA α) | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `src/api/CLAUDE.md` | 5,303 | endpoint table, rate tiers, WS events | — | — | Pure route listing; code is the source | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `src/storage/CLAUDE.md` | 3,223 | column families, snapshot fields, recovery steps | snapshot back-compat (test) | "not snapshotted: orderbook/mempool" | Field list duplicates `AppSnapshot` | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `blockchain-dev-guidelines/SKILL.md` | 7,958 | tree, traits, Block/Vote, bucket fn | floats, 500 LOC | pitfalls list | **"BlockHash does NOT include AppHash" is false** (`src/types/block.rs:45`); "heap-based orderbook" stale (BTreeMap); bucket fn has 3 of 15 variants | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/CONSENSUS.md` | 9,700 | engine/safety/QC pseudocode | voted_views persistence (exists in tests) | 2-chain commit explanation | Simplified copies of real fns | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/CRYPTO.md` | 11,871 | BLS/EIP-712/agent code | **EIP-712 parity → test** | — | **Domain name `Hyperlicked` ≠ code `HyperLicked`; omits `verifyingContract`; Order fields wrong**: following it breaks every signature | **Deleted** (eval); parity is a test |
| `references/ORDERBOOK.md` | 7,793 | structs, matching loop | — | — | Describes the **old heap orderbook**, plus `NotionalTooSmall` and `bid_heap`, none of which exist | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/PATTERNS.md` | 7,213 | mod.rs/error patterns | 500 LOC, thiserror | static vs dyn dispatch (generic) | Generic Rust advice | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/TESTING.md` | 7,948 | test layout, example tests | — | determinism test idea | `tests/common`, `execute_pending()` don't exist; real harness is `tests/e2e_tests/helpers` | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/TYPES.md` | 7,733 | aliases, Position/Account/MarketConfig | floats | i128 intermediates | MarketConfig fields **don't exist** (`max_leverage`, `maintenance_margin_bps`, …); defaults differ from code and from `src/app/CLAUDE.md` | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `frontend-dev-guidelines/SKILL.md` | 7,579 | tree, store fields, theme classes | `'use client'`, selectors | memo for high-freq views | Theme classes (`text-green-buy`) and `toast` import path don't exist | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/API.md` | 7,088 | api.ts functions | REST only via api.ts | — | 3 functions don't exist; WS uses `op` not `type` | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/COMPONENTS.md` | 5,874 | templates | `'use client'` | — | `ui/Button.tsx`, `ui/Modal.tsx` don't exist; `parseFloat` example conflicts with integer rule | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/HOOKS.md` | 6,667 | hook examples | exhaustive deps (biome) | ref-sync for signing | Generic React | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/STATE.md` | 6,755 | store interfaces | selectors | — | Zustand v4 `shallow` API (removed in v5); `persist` not used | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/STYLING.md` | 5,398 | CSS vars, classes | no raw palette | `font-mono` for numbers | All theme names stale | **Deleted** (eval: S(B)−S(C) = +0.38 < 2) |
| `references/WALLET.md` | 7,296 | wallet hook API | EIP-712 parity | agent-key-first signing | **Order/Delegation EIP-712 fields wrong** (`trader/size/int64` vs `owner/qty/uint256`) | **Deleted** (eval); parity is a test |
| `skill-developer/` (7 files) | 32,662 | hook flow, schema | — | — | Generic Claude Code meta-docs; file/content triggers, `block/warn`, `pathExclusions` **not implemented**; `resources/` vs real `references/` | **Deleted** |
| `skills/README.md` | 1,896 | trigger system | — | — | Wrong layout, false file-trigger claim | **Deleted** |
| `skills/skill-rules.json` | 3,123 | duplicates skill descriptions | — | — | Bare-substring keywords: "blocked CI" → blockchain skill | **Deleted** |
| `hooks/skill-activation-prompt.*` + npm files | 22,281 | — | — | — | ~1 s per prompt, keyword false positives, fires on background-task notifications | **Deleted** |
| `hooks/post-work-verify.sh` | 4,105 | — | build/test → CI | — | Checks `src/Cargo.toml`, so it **never runs cargo**; points to non-existent `/doc-sync` | **Deleted** (CI) |
| `hooks/stop-build-check.sh` | 3,325 | — | build/test → CI | — | Not wired (`"Stop": []`) | **Deleted** (CI) |
| `settings.json` | 603 | — | — | — | Hook registrations removed, env flags kept | Trimmed; `cargo fmt` Stop hook added after eval |
| `agents/backend-architecture-reviewer.md` | 6,856 | persona, checklists | clippy-able checks | trace-before-reporting discipline | `types.rs`, `dev/active/` paths stale; agent has no Write tool but is told to save files | **Deleted** (eval: never spawned; A−B = −0.12) |
| `agents/frontend-architecture-reviewer.md` | 7,144 | persona, checklists | lint-able checks | trace-before-reporting discipline | `docs/frontend/` missing | **Deleted** (eval: never spawned; A−B = −0.12) |
| `commands/commit.md` | 2,231 | git commands | buildable commits (CI) | scope list | ~90% generic | **Deleted** (eval: A-only, never invoked) |
| `docs/blockchain/ROADMAP.md` | 13,975 | status changelog | — | non-goals | Heap orderbook, "needed" optimizations that exist, stale line refs | Human doc; stale lines fixed, agent pointer removed |
| `README.md` | 2,481 | env table, commands | env table → `.env.example` test | — | Env table missing 13 vars; heap orderbook | Human doc; fixed |
| `web/README.md` | 6,752 | setup | — | — | Describes a **Go** backend, mainnet chain id, placeholder chart | Rewritten (human, 0.7 KB) |
| `web/README_CHART_PRODUCTION.md` | 11,369 | Go pipeline, mock chart | — | — | Entirely obsolete | **Deleted** |

## Claims converted to mechanical checks

| Former prose rule | Now enforced by | Passed before? |
|---|---|---|
| "Integer math only / never floats in deterministic state" | `repo_invariants::no_floats_in_deterministic_modules` | **No.** Oracle `f64` parse (`"1.005"` → 100 cents, wrong) and vote limiter `as_secs_f64`; both fixed |
| "`thiserror` for domain errors" | `repo_invariants::domain_modules_use_typed_errors` | Yes |
| "500 LOC max per file" | `repo_invariants::file_size_ratchet` + `tests/loc_baseline.txt` (shrink-only) | **No.** 28 files over the limit, now frozen |
| README env table | `repo_invariants::env_vars_documented` (`.env.example`) | **No.** 13 vars missing |
| CRYPTO.md / WALLET.md EIP-712 layouts | `repo_invariants::eip712_types_match_frontend`, `eip712_domain_matches_frontend` | Code: yes. Docs: **no** |
| "REST only via api.ts", "use selectors", "'use client'" | `repo_invariants::frontend_boundaries` | **No.** 2 whole-store subscriptions, fixed |
| Frontend lint rules in skill/agent | `bun run lint` in CI (0 errors) | **No.** 126 errors |
| "Run cargo build/test" hooks | `.github/workflows/ci.yml` (fmt, invariants, clippy, test, biome, tsc) | No CI existed; repo was not rustfmt-clean (570 diffs) |
| "Skip sig verification only in dev" | Already code: `mode.is_dev() &&` + `config.rs` test | Yes (prose was redundant) |
| Mempool bucket table | Exhaustive `match` in `Transaction::bucket` | Yes (prose was redundant) |
