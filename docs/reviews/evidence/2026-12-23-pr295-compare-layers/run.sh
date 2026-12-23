#!/usr/bin/env bash
# run.sh BIN_DIR FIXTURE OUT BEFORE_SHA AFTER_SHA: every case on both builds (editor-before,
# editor-after), three editors at a time. FIXTURE is a project made by the strata_project example.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 fixture=$2 out=$3
check=$here/../../../../tools/native-check.py
for stamp in "before $4" "after $5"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
mkdir -p "$out"
for window in 1280x720@1 1366x768@1.5; do
    for case in settings paint erase select drag; do
        for side in before after; do echo "$window $case $side"; done
    done
done | xargs -P 3 -L 1 bash -c '
    python3 "$0" "$1/editor-$6" "$2" "$3/$4-$5-$6" --steps "'"$here"'/drive.py" --size "${4%@*}" --scale "${4#*@}" \
        -- --map 1 --compare 2 --compare-offset 0,0,4 > "$3/$4-$5-$6.log"' "$check" "$bin" "$fixture" "$out"
for run in "$out"/*/; do
    echo "$(basename "$run"): $(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["status"])' "$run/result.json")"
    sed -n 's/^  /    /p' "$run/outcome.json"
done > "$out/outcomes.txt"
