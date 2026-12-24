#!/usr/bin/env bash
# run.sh BIN_DIR OUT BEFORE_SHA AFTER_SHA: every case on both builds (editor-before, editor-after),
# three editors at a time. SIDES="after" runs one build only.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 out=$2; sides=${SIDES:-before after}
root=${ROOT:-$here/../../../..}
for stamp in "before $3" "after $4"; do
    read -r side sha <<< "$stamp"
    [[ " $sides " != *" $side "* ]] || grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
mkdir -p "$out"
fixture=$out/fixture; [ -d "$fixture" ] || python3 "$here/fixture.py" "$fixture"
for window in "1280x720@1 44" "1366x768@1.5 28"; do
    for case in "raise 1 3" "shared 1 3" "far 1 10" "refused 2 5"; do
        for side in $sides; do echo "$window $case $side"; done
    done
done | xargs -P 3 -L 1 bash -c '
    python3 "$0" "$1/editor-$9" "$2" "$3/$4-$6-$9" --steps "'"$here"'/drive.py" --size "${4%@*}" --scale "${4#*@}" \
        -- --map "$7" --elevation "$8" --view "2.5,1.5,$5" --color-elevations on > "$3/$4-$6-$9.log"' \
    "$root/tools/native-check.py" "$bin" "$fixture" "$out" || true
for run in "$out"/*@*/; do
    echo "$(basename "$run"): $(python3 -c 'import json, sys; r = json.load(open(sys.argv[1])); print(r["status"], r["reason"] or "")' "$run/result.json")"
    python3 -c '
import json, sys
for step, saved in json.load(open(sys.argv[1])).items():
    print(f"    {step}:")
    for column, floors in saved["painted columns"].items(): print(f"        {column}:", ", ".join(floors))
    print("        sides:", "; ".join(saved["sides"]))' "$run/outcome.json" || true
done > "$out/outcomes.txt"
