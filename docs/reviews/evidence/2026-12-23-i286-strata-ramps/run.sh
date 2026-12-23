#!/usr/bin/env bash
# run.sh EDITOR RAMPS STAIRS OUT: every case, four editors at a time, then check.py.
# RAMPS and STAIRS are fresh folders from each side's examples/strata_project.rs.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); editor=$1 ramps=$2 stairs=$3 out=$4
check() { python3 "$here/../../../../tools/native-check.py" "$editor" "$1" "$out/$2" "${@:3}" >/dev/null || echo "$2 did not pass"; }
export -f check; export here editor out
steps="--steps $here/steps.py --size 1366x768"
mkdir -p "$out"
check "$ramps" save $steps
printf '%s\n' "there $steps" "back $steps" "looks@ramps $steps" "landing@ramps $steps" "compare $steps" "standard@1" "standard@1.5 --scale 1.5" |
    xargs -P 4 -I{} bash -c "check '$out/save/project' {}"
check "$stairs" looks@stairs $steps
check "$stairs" landing@stairs $steps
python3 "$here/check.py" "$out"
