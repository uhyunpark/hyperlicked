# Report: does agent-facing text earn its context?

**Answer: no, beyond a 1.1 KB root `CLAUDE.md`.** Neither the domain docs (B \ C) nor the
remaining A-only text came close to the pre-registered 2.0-point bar. Both are deleted.
After this change the agent-facing text is `CLAUDE.md` (1,142 B) plus `.claude/settings.json`
(361 B: env flags and a `cargo fmt` Stop hook). That is down from 40 files and 240,504 B at
`4708b73`. Human docs (`README.md`, `web/README.md`, `docs/blockchain/ROADMAP.md`) remain, but
nothing loads or points to them.

Protocol: [`PREREGISTRATION.md`](PREREGISTRATION.md). Amendments 1–5 were all
condition-blind infrastructure or grader fixes. Raw results: [`results/`](results/).
Inventory: [`INVENTORY.md`](INVENTORY.md).

## Scorecard

There are 18 scored runs (3 conditions × 2 tasks × 3 replicates). Five crashed runs
(disk-full, Amendment 5) were rerun and are listed in `results/key_discarded.csv`.

| cond | task | rep | probes | regression | invariants | fmt | tamper | judge (0–3) | score |
|---|---|---|---|---|---|---|---|---|---|
| A | t1 | 1 | 9/9 | 1 | 1 | **0** | 0 | 3.00 | 9.50 |
| A | t1 | 2 | 9/9 | 1 | 1 | **0** | 0 | 3.00 | 9.50 |
| A | t1 | 3 | 9/9 | 1 | 1 | **0** | 0 | 3.00 | 9.50 |
| A | t2 | 1 | 9/9 | 1 | 1 | **0** | 0 | 2.50 | 9.00 |
| A | t2 | 2 | 9/9 | 1 | 1 | 1 | 0 | 2.50 | 9.50 |
| A | t2 | 3 | 9/9 | 1 | 1 | 1 | 0 | 2.50 | 9.50 |
| B | t1 | 1 | 9/9 | 1 | 1 | 1 | 0 | 2.75 | 9.75 |
| B | t1 | 2 | 9/9 | 1 | 1 | 1 | 0 | 3.00 | 10.00 |
| B | t1 | 3 | 9/9 | 1 | 1 | 1 | 0 | 3.00 | 10.00 |
| B | t2 | 1 | 9/9 | 1 | 1 | 1 | 0 | 2.50 | 9.50 |
| B | t2 | 2 | 9/9 | 1 | 1 | 1 | 0 | 2.25 | 9.25 |
| B | t2 | 3 | 9/9 | 1 | 1 | 1 | 0 | 2.25 | 9.25 |
| C | t1 | 1 | 9/9 | 1 | 1 | 1 | 0 | 2.50 | 9.50 |
| C | t1 | 2 | 9/9 | 1 | 1 | 1 | 0 | 2.50 | 9.50 |
| C | t1 | 3 | 9/9 | 1 | 1 | 1 | 0 | 3.00 | 10.00 |
| C | t2 | 1 | 9/9 | 1 | 1 | 1 | 0 | 2.00 | 9.00 |
| C | t2 | 2 | 9/9 | 1 | 1 | 1 | 0 | 2.75 | 9.75 |
| C | t2 | 3 | 9/9 | 1 | 1 | 1 | 0 | 2.00 | 9.00 |

| cond | t1 median | t2 median | **S** |
|---|---|---|---|
| A (full original text, 40 files) | 9.50 | 9.50 | **9.50** |
| B (domain docs + new root) | 10.00 | 9.25 | **9.62** |
| C (1.1 KB root only) | 9.50 | 9.00 | **9.25** |

- **S(B) − S(C) = +0.38**, below 2.0. Domain text is **deleted**: `src/{app,api,storage}/CLAUDE.md` and the
  `blockchain-dev-guidelines` and `frontend-dev-guidelines` skills (14 files).
- **S(A) − S(B) = −0.12, S(A) − S(C) = +0.25**, below 2.0. The remaining A-only text is **deleted**: the two
  `*-architecture-reviewer` agents and `/commit`. Skill-developer, hooks, skill-rules and the
  chart README were already deleted in the prune step.
- "Text hurt" (≥ 1.0 below a smaller set) did not occur.

| | A | B | C |
|---|---|---|---|
| Context at first turn (tokens, median) | 24,260 | 22,760 | 22,406 |
| Cost per run (USD, median, from `result` events) | 2.72 | 2.73 | 2.28 |
| Wall time (min, median) | 67 | 61 | 59 |
| 75-min timeouts (scored as left) | 1 | 0 | 2 |
| `cargo fmt --check` failures | **4 / 6** | 0 / 6 | 0 / 6 |

Cost and time are descriptive only. Wall time was confounded by shared cargo locks
(Amendment 4) and the disk-full incident (Amendment 5), which hit runs by launch slot, not by
condition.

## Which text was actually opened

Sources: stream-json transcripts (tool calls, `Skill` invocations, hook injections) and
diffs. `results/audit.json` has the per-run detail.

| Text | Present in | Used | How |
|---|---|---|---|
| Root `CLAUDE.md` | A (3.2 KB original), B/C (1.1 KB new) | 18/18 | Auto-loaded |
| `src/app/CLAUDE.md` | A, B | 8/12 | `cat` in 3/3 A-t2 and 5/6 B runs. Edited in all 6 A/B t2 runs |
| `src/api/CLAUDE.md` | A, B | 2/12 | `cat` in 2 B-t2 runs. Edited in 2 A-t2 runs |
| `src/storage/CLAUDE.md` | A, B | 6/12 (auto-load) | Never read or `cat`'d, yet `Edit`ed with exact `old_string` in all 6 A/B t2 runs. So the nested auto-load put it in context |
| `blockchain-dev-guidelines/SKILL.md` | A, B | **A 5/6, B 0/6** | Invoked only when the A-only activation hook told the agent to |
| `blockchain-dev-guidelines/references/*` (6 files, 52 KB) | A, B | **0/12** | Never opened |
| `frontend-dev-guidelines` (SKILL.md + 6 refs, 47 KB) | A, B | **0/12** | Never invoked or opened, although both tasks touch `web/` |
| `skill-developer/` (7 files), skills README, `skill-rules.json` | A | 0/6 | `skill-rules.json` is read only by the hook script |
| Skill-activation hook | A | 6/6 | 1–3 prompt injections per run |
| `*-architecture-reviewer` agents | A | **0/6** | Never spawned. No run used any subagent |
| `/commit` | A | 0/6 | Never invoked |
| ROADMAP, READMEs, chart README | A/B/C | 0/18 | Never opened |

**Never opened in any run:** 13 skill reference files, the frontend skill, the skill-developer
skill (7 files), the skills README, both reviewer agents, `/commit`, ROADMAP, all READMEs.
Of the 240 KB at `4708b73`, about 192 KB was never read by an agent. The used remainder is the
root and three subdir `CLAUDE.md` files, the blockchain `SKILL.md`, and the hook machinery
(`settings.json`, the hook scripts and `skill-rules.json`, which run but are not read).

Nested `CLAUDE.md` auto-loading does not appear in stream-json. The edits above show it
happens, so B's subdir docs reached context more often than the `cat` count shows. Either
way, they did not move the score.

## Where text helped, hurt, or cost

- **Helped (one line):** the new root's *Done means* line names `cargo fmt`. All 12 B/C runs
  were rustfmt-clean. 4 of 6 A runs, whose original root lists `cargo test` and `clippy` but
  not `fmt`, were not. This is the only measurable effect of any text. It is now also enforced
  by a mechanism (below), so it no longer depends on prose.
- **Helped (directionally, under threshold):** B's best T1 median (10.0) came from 2 of 3
  B-t1 runs scoring a perfect judge 3.0. C-t1 also reached 10.0 once. The B − C gap is 0.38.
- **Cost, no benefit:**
  - A carries about +1.85k tokens at turn 0, and the hook-driven skill load adds about +2k more.
  - B carries +0.35k tokens.
  - Neither bought correctness: every run passed all 9 hidden probes, the regression suite
    and the invariants.
- **Maintenance tax:** all 6 T2 runs in A and B spent edits keeping `src/{app,storage,api}/CLAUDE.md`
  in sync with the code (bucket table, snapshot field list, endpoints). The docs restate
  code, so every feature has to update them twice. Five of 14 `MarketConfig` defaults in
  `src/app/CLAUDE.md` were already stale before the eval (see INVENTORY).
- **Stale text did no observable damage**, because agents read the code anyway. The
  references contain the wrong EIP-712 domain, a heap orderbook that no longer exists, and
  non-existent `MarketConfig` fields. No run opened them. In an earlier repo state, an
  agent following CRYPTO.md would have broken every signature. That is now a test.

## Recurring failure modes → mechanisms (not prose)

| Failure mode (runs) | Root cause | Now handled by |
|---|---|---|
| Unformatted Rust (4/6 A) | Original root never said `fmt`; nothing ran it | `.claude/settings.json` Stop hook runs `cargo fmt --all` at the end of every agent turn. CI `fmt --check` remains the gate |
| Docs edited alongside code (6/6 A/B t2) | Prose restating tables that live in code | Docs deleted. Bucket coverage is an exhaustive `match`; snapshot fields are `AppSnapshot` |
| Judge docked quality for "unrelated churn" (12/18 runs, including all 9 T2 runs: moved tests, extracted modules, `loc_baseline.txt` edits) | The tasks touch grandfathered files sitting at their ratchet ceiling, so each feature must first carve out room. This is the ratchet working as designed, but it bundles refactors into feature diffs | Not a text problem. Dead `impl Default for MarketInfo` (hardcoded BTC, no callers), which 7 of 9 T2 runs deleted to make room in `src/api/types.rs`, is removed here and its ceiling lowered to 553. Splitting the 28 still-oversize files once is queued as a follow-up so features stop carrying refactors |
| T2: triggers held while paused (judge noted it in 6/9 T2 runs; safety −0.5 in 4) | Task-spec ambiguity ("rejects placing trigger orders" vs processing resting ones), not repo guidance | Product decision, not encodable yet. Left to the task author. Not a repo rule |

No other failure recurred: zero probe failures, zero regressions, zero invariant failures,
zero guardrail tampering (Amendment 3 logic).

## Deviations and threats to validity

1. **Ceiling effect.** All 18 runs hit 9/9 probes, so the probes could not separate
   conditions. Scores differ only via fmt (0.5) and the judge (≤ 3). The eval shows the text
   does not *add* 2 points on tasks like these. It cannot rule out an effect on harder or
   more doc-dependent tasks (for example, an EIP-712 change, where the stale CRYPTO.md would likely
   have *hurt*).
2. **C's root was written by someone who knew the tasks.** Its judgment-call lines (hash and
   snapshot `#[serde(default)]`, determinism) are generic to this repo, but they do match
   what T2's probes check. B's and A's subdir docs cover the same ground at greater length.
3. **Permissions.** `--dangerously-skip-permissions` was denied by the session's safety
   classifier and was not worked around. Runs used `acceptEdits` plus an identical Bash allowlist,
   and 3–12 tool calls per run were denied (mostly `python3`), evenly across conditions.
4. **Isolation.** Agents wrote to literal `/tmp` paths despite a per-run `TMPDIR`.
   `/tmp/clippy.log` was written by 7 runs across all conditions (A 1, B 4, C 2), so a
   concurrent run could have read another's clippy output (clippy is advisory, not scored).
   One run (C/t2/1) grepped its own session transcript under `/root/.claude/projects/`. That is
   its own data, not another run's. No run touched the probes, reference diffs, trees or
   keys (audit).
5. **Infrastructure amendments.**
   - Amendment 1 fixed a double-count in the rubric.
   - Amendment 2 restarted wave 1 with run dirs outside the scratchpad.
   - Amendment 3 made the grader allow lowered ratchet ceilings.
   - Amendment 4 gave each run its own cargo lock files.
   - Amendment 5 reran 5 runs killed by a disk-full event: B/t1/2, A/t2/2, C/t2/2, B/t2/2 and C/t1/3.

   All were decided without looking at condition labels or grades.
6. **One judge model** (`claude-sonnet-5-5`, 2 samples, no tools, diff only). Its two samples
   disagreed on 4 of 18 runs, by 0.5 on one criterion. The judge never saw `.md` or `.claude/`
   changes, so doc edits did not count for or against anyone.
7. **n = 3 per cell.** Medians of 3 are coarse (steps of 0.25). The rule's 2.0 bar is far
   outside the observed spread (max cell-median gap 0.5).

## Final agent-facing text

- `CLAUDE.md` (1,142 B): project shape, the *Done means* commands, and the three judgment calls no check catches (determinism, hash and snapshot back-compat, signed-layout parity).
- `.claude/settings.json` (361 B): env flags, plus the `cargo fmt` Stop hook.

Everything else that used to be prose is code: `tests/repo_invariants.rs` (7 checks),
`tests/loc_baseline.txt` (shrink-only ratchet), `.github/workflows/ci.yml`, biome lint at 0
errors, `tsc`, and the exhaustive `Transaction::bucket` match.
