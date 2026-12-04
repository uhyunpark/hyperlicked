#!/usr/bin/env bash
# Build the three condition trees. They share one code tree (BASE) and differ
# only in agent-facing text. Usage: make_trees.sh <repo> <BASE-rev> <ORIG-rev> <outdir>
set -euo pipefail
REPO=$1 BASE=$2 ORIG=$3 OUT=$4

# Every agent-facing text path, in either revision. Stripped from the common tree.
TEXT_PATHS=(CLAUDE.md src/app/CLAUDE.md src/api/CLAUDE.md src/storage/CLAUDE.md .claude
  README.md web/README.md web/README_CHART_PRODUCTION.md docs/blockchain/ROADMAP.md)

rm -rf "$OUT" && mkdir -p "$OUT/common"
git -C "$REPO" archive "$BASE" | tar -x -C "$OUT/common"
rm -rf "$OUT/common/eval"
for p in "${TEXT_PATHS[@]}"; do rm -rf "$OUT/common/$p"; done

overlay() { # overlay <rev> <dest> <paths...>
  local rev=$1 dest=$2; shift 2
  git -C "$REPO" archive "$rev" -- "$@" | tar -x -C "$dest"
}

for c in A B C; do cp -a "$OUT/common" "$OUT/$c"; done

# A: the full original text set (everything agent-facing at ORIG).
overlay "$ORIG" "$OUT/A" "${TEXT_PATHS[@]::4}" .claude README.md web/README.md \
  web/README_CHART_PRODUCTION.md docs/blockchain/ROADMAP.md

# C: minimal root instructions only, plus the human docs that ship regardless.
overlay "$BASE" "$OUT/C" CLAUDE.md .claude/settings.json README.md web/README.md \
  docs/blockchain/ROADMAP.md

# B: C + domain-only docs as they stood at ORIG (subdir CLAUDE.md + 2 domain skills).
cp -a "$OUT/C/." "$OUT/B/"
overlay "$ORIG" "$OUT/B" src/app/CLAUDE.md src/api/CLAUDE.md src/storage/CLAUDE.md \
  .claude/skills/blockchain-dev-guidelines .claude/skills/frontend-dev-guidelines

# Prove the trees differ only in text.
for c in A B C; do
  (cd "$OUT/$c" && find . -type f | sort) > "$OUT/$c.files"
done
for c in A B; do
  diff <(cd "$OUT/C" && find . -type f ! -name '*.md' ! -path './.claude/*' -exec sha256sum {} + | sort -k2) \
       <(cd "$OUT/$c" && find . -type f ! -name '*.md' ! -path './.claude/*' -exec sha256sum {} + | sort -k2) \
    && echo "non-text files identical: C vs $c"
done
for c in A B C; do
  echo "== $c text files:"; (cd "$OUT/$c" && { find . -name '*.md'; find .claude -type f 2>/dev/null; } | sort -u | xargs wc -c | tail -1)
done
