#!/usr/bin/env bash
# run.sh BIN_DIR FIXTURE OUT BEFORE_SHA AFTER_SHA: every case on both builds (editor-before,
# editor-after), three editors at a time. FIXTURE is a project made by `walk create`.
# SIDES="after" runs one build only.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 fixture=$2 out=$3; sides=${SIDES:-before after}
root=${ROOT:-$here/../../../..}
for stamp in "before $4" "after $5"; do
    read -r side sha <<< "$stamp"
    [[ " $sides " != *" $side "* ]] || grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
mkdir -p "$out"
for window in "1280x720@1 44" "1366x768@1.5 28"; do
    for case in whole part move; do
        for side in $sides; do echo "$window $case $side"; done
    done
done | xargs -P 3 -L 1 bash -c '
    /usr/bin/env python3 "$0" "$1/editor-$7" "$2" "$3/$4-$6-$7" --steps "'"$here"'/drive.py" --size "${4%@*}" --scale "${4#*@}" \
        -- --map 2 --view "5,2,$5" > "$3/$4-$6-$7.log"' "$root/tools/native-check.py" "$bin" "$fixture" "$out"
for run in "$out"/*/; do
    echo "$(basename "$run"): $(python3 -c 'import json, sys; r = json.load(open(sys.argv[1])); print(r["status"], r["reason"] or "")' "$run/result.json")"
    python3 -c 'import json, sys; [print("   ", k + ":", json.dumps(v)) for k, v in json.load(open(sys.argv[1])).items()]' "$run/outcome.json" || true
done > "$out/outcomes.txt"
