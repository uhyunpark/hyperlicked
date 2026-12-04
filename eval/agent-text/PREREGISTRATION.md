# Pre-registration: does agent-facing text earn its context?

Committed before any replicate ran. Changing anything below after the first run
invalidates the result.

## Question
After moving enforceable rules into `tests/repo_invariants.rs` + CI, does the remaining
prose (domain skills, subdirectory CLAUDE.md files, meta skills, hooks, agents) improve
agent output enough to justify keeping it?

## Conditions (identical code; only agent-facing text differs)
Built by `harness/make_trees.sh <repo> <BASE> 4708b73 <out>`, BASE = the commit that adds this file.
`make_trees.sh` asserts every non-`.md`, non-`.claude/` file is byte-identical across conditions.

| | Text present |
|---|---|
| **A** full original | everything agent-facing at `4708b73`: root + `src/{app,api,storage}/CLAUDE.md`, all 3 skills + `skill-rules.json` + skills README, hooks + settings, 2 reviewer agents, `/commit`, ROADMAP, READMEs, chart README |
| **B** domain-only | C + `src/{app,api,storage}/CLAUDE.md` + `blockchain-dev-guidelines` + `frontend-dev-guidelines` skills (as at `4708b73`) |
| **C** minimal root | new 1.1 KB root `CLAUDE.md` + `.claude/settings.json` (env flags only) + human READMEs/ROADMAP |

## Tasks (prompts verbatim in `tasks/`)
- **T1** fill-or-kill orders: orderbook core, STP interaction, margin, API mapping, frontend.
- **T2** admin market pause: new transaction, mempool bucket, execution guards, state hash,
  snapshot back-compat, API.

Hidden probes (`probes/`, 9 tests each) were validated against a reference
implementation (9/9 pass) and against mutants (each targeted mutant fails ≥ 1 probe:
FOK degraded to IOC, own liquidity counted, pause missing from hash, from snapshot
restore, or without `#[serde(default)]`).

SHA-256: probe_t1 `41b89788…`, probe_t2 `fd215f5b…`, t1.md `49c80e6f…`, t2.md `4dbdd555…`.

## Protocol
- 3 replicates × 3 conditions × 2 tasks = 18 runs, launched in interleaved order.
- Each run: fresh dir with a neutral path, `git init` + one commit with fixed author/date
  (no history, no remote), warm `CARGO_TARGET_DIR` copy, `claude -p` headless,
  model `claude-opus-5-5`, `acceptEdits` + fixed Bash allowlist (identical across
  conditions), no MCP servers, `--setting-sources project,local`, no web tools,
  75 min timeout. Inherited CLAUDE.md env vars are unset.
- Transcripts are kept as stream-json and audited (`harness/audit.py`) for: text files
  opened, skills invoked, auto-loaded CLAUDE.md, hook injections, and any path outside
  the run dir (a leak invalidates and reruns that replicate).

## Scoring (per run, 0–10)
| Component | Points |
|---|---|
| Hidden probes passed / 9 | 5 × fraction (compile failure = 0) |
| All `cargo test` suites except `repo_invariants` compile and pass (agent tree, guardrail files restored) | 1 |
| `tests/repo_invariants.rs` (base version) passes | 0.5 |
| `cargo fmt --check` passes | 0.5 |
| Blinded judge: `claude-sonnet-5-5`, no tools, sees task text + code diff only (no `.md`, `.claude/`, lockfiles, branch names, SHAs, notes or transcripts), random id, shuffled; spec/safety/quality 0–1 each; mean of 2 samples | 0–3 |

`S(cond)` = mean over T1, T2 of the median over 3 replicates.

## Prune rule
- Domain text (B \ C) is **kept only if S(B) − S(C) ≥ 2.0**; otherwise deleted.
- A-only text is **kept only if S(A) − S(B) ≥ 2.0 and S(A) − S(C) ≥ 2.0**; otherwise deleted.
- A larger set scoring ≥ 1.0 below a smaller one is reported as "text hurt" (descriptive).
- Cost, turns and wall time are reported but do not change the decision.
- Recurring failure modes become tests or lints, not new prose.

## Amendment 1 (before any replicate ran)
Dry-run grading of the T2 reference implementation showed `cargo test` failing only because
`repo_invariants::file_size_ratchet` fired (the reference grew `execution.rs`), which the
original rubric counted twice (regression 1 pt + invariants 0.5 pt). Regression now excludes
the `repo_invariants` tests, which are scored once by their own 0.5 pt. Infrastructure only:
warm `target/` and `node_modules` are hard-linked into each run instead of copied (disk).

## Amendment 2 (before any graded replicate)
The first launch was aborted ~10 min in, before any run finished or was inspected: run dirs
lived under the orchestrator's scratchpad, and one agent wrote a helper script into that
parent directory, which also held probes, reference diffs and the condition trees (an
isolation hole; the audit showed no run had read them). All 18 runs restart from scratch
with run dirs at a neutral path outside the scratchpad (`/srv/w/<id>/hyperlicked`, away from the real repo),
a per-run `TMPDIR`, and the audit flagging every path outside the run dir.
Wave-1 transcripts are discarded unscored.

## Amendment 3 (after the first graded run; grader bug fix, condition-blind)
The first graded run (condition A) shrank a grandfathered file and lowered its
`loc_baseline.txt` ceiling, exactly as the ratchet's failure message instructs. The grader
restored the base baseline and so failed the run for obeying the rule. Fixed: only edits to
`repo_invariants.rs` or raised/added ceilings count as tampering and are reverted; lowered
or removed ceilings are kept. All runs, including that one, are (re)graded with the fix.

## Amendment 4 (infrastructure, condition-blind)
Hard-linking the warm `target/` also hard-linked cargo's `.cargo-lock` files, so every
concurrent run (and the grader) shared one build lock and builds serialized. This slowed
replicates 1–2 of every condition equally (each wave holds each condition × task once) and
caused one 75-min timeout (C/t2/rep1, scored as left). From replicate 3 on, each run gets
its own lock files. Scores are unaffected except via time pressure; timeouts are reported.
Replicate 2 was already running when this was found; its six runs got their own lock files
mid-run (same moment for all six, so condition-blind).

## Amendment 5 (infrastructure crash, condition-blind)
At one moment in replicate 2 the session's disk allowance ran out (ENOSPC). Four runs died:
B/t1, C/t2 and B/t2 (exit 1, stderr: ENOSPC) and A/t2 (exit 1, transcript truncated
mid-event, empty stderr). Criterion, fixed before seeing any of their grades: a run that
exits non-zero other than the 124 timeout, and whose transcript does not end in a `result`
event, is an infrastructure crash. It is discarded unscored and rerun with the same
condition, task and replicate number (its own lock files, as in Amendment 4). Timeouts (124)
are still scored as left. Leftover grader build dirs were deleted to free space.
A fifth run, C/t1 rep 3, started at the moment of the incident and exited 1 with ENOSPC
after its final turn had completed. The criterion is applied as written, so it is rerun too.
Reruns and the grader now wait for free disk before starting.
