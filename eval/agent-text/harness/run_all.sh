#!/usr/bin/env bash
# Launch all 18 replicates, interleaved, 6 at a time.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
export TREES WARM_TARGET NODE_MODULES WORK KEYDIR TASKS
mkdir -p "$WORK" "$KEYDIR"
jobs=()
for rep in 1 2 3; do
  for task in t1 t2; do
    for cond in $(printf "A\nB\nC\n" | shuf --random-source=<(yes "$rep$task")); do
      jobs+=("$cond $task $rep")
    done
  done
done
printf "%s\n" "${jobs[@]}" > "$KEYDIR/order.txt"
printf "%s\n" "${jobs[@]}" | xargs -P 6 -L 1 "$HERE/run_one.sh"
