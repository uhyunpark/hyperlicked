#!/usr/bin/env bash
# Grade every finished replicate (3 at a time). Env: WORK, GRADE, WARM_TARGET, PROBES, KEYDIR
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
export WORK GRADE WARM_TARGET PROBES
mkdir -p "$GRADE"
while IFS=, read -r id cond task rep start; do
  [ -f "$GRADE/$id/grade.json" ] || echo "$id $task"
done < "$KEYDIR/key.csv" | xargs -P 3 -L 1 "$HERE/grade_one.sh"
