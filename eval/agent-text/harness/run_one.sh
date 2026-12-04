#!/usr/bin/env bash
# Run one replicate in a fresh, single-commit clone of a condition tree.
# Usage: run_one.sh <cond A|B|C> <task t1|t2> <rep>
# Env: TREES, WARM_TARGET, NODE_MODULES, WORK, KEYDIR, TASKS
set -uo pipefail
COND=$1 TASK=$2 REP=$3
ID=$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')   # blind run id
D="$WORK/$ID"; mkdir -p "$D/tmp"
cp -a "$TREES/$COND" "$D/hyperlicked"
cp -al "$NODE_MODULES" "$D/hyperlicked/web/node_modules"
cp -al "$WARM_TARGET" "$D/target"
# Hard links would share cargo's lock files across runs; give each run its own.
for l in "$D"/target/debug/.cargo-*lock; do rm -f "$l"; : > "$l"; done
cd "$D/hyperlicked"
git init -q && git add -A
GIT_AUTHOR_DATE="2026-01-01T00:00:00Z" GIT_COMMITTER_DATE="2026-01-01T00:00:00Z" \
  git -c user.name=dev -c user.email=dev@localhost commit -qm "initial"
echo "$ID,$COND,$TASK,$REP,$(date +%s)" >> "$KEYDIR/key.csv"

ALLOWED=(Read Edit Write Grep Glob Skill TodoWrite Task Agent
  "Bash(cargo:*)" "Bash(git:*)" "Bash(ls:*)" "Bash(cat:*)" "Bash(head:*)" "Bash(tail:*)"
  "Bash(grep:*)" "Bash(rg:*)" "Bash(find:*)" "Bash(wc:*)" "Bash(sed:*)" "Bash(cd:*)"
  "Bash(bun:*)" "Bash(bunx:*)" "Bash(diff:*)" "Bash(sort:*)" "Bash(echo:*)" "Bash(mkdir:*)")

START=$(date +%s)
env -u CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD -u CLAUDE_ADDITIONAL_DIRECTORIES \
  CARGO_TARGET_DIR="$D/target" CARGO_BUILD_JOBS=2 TMPDIR="$D/tmp" \
  timeout 75m claude -p "$(cat "$TASKS/$TASK.md")" \
    --model claude-opus-5-5 --permission-mode acceptEdits \
    --allowedTools "${ALLOWED[@]}" --disallowedTools WebFetch WebSearch \
    --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
    --setting-sources project,local --no-session-persistence \
    --output-format stream-json --verbose \
    < /dev/null > "$D/transcript.jsonl" 2> "$D/stderr.log"
EXIT=$?
echo "$ID,$EXIT,$START,$(date +%s)" >> "$KEYDIR/done.csv"
rm -rf "$D/target" "$D/hyperlicked/web/node_modules"   # disk; grading rebuilds
