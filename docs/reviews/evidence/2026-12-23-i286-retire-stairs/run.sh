#!/usr/bin/env bash
# run.sh BEFORE_EDITOR AFTER_EDITOR SAMPLES PYTHON_WITH_GI OUT: every case in the real editor, one at a time.
# SAMPLES is the folder that formats.py describes.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); samples=$(realpath "$3"); python=$4; mkdir -p "$5"; out=$(realpath "$5")
check() { python3 "$here/../../../../tools/native-check.py" "$1" "$samples/$2" "$out/$3" --steps "$here/steps.py" --size 1366x768 "${@:4}" | tail -2; }
for side in before after; do
    editor=$(realpath "$1"); shift
    check "$editor" $side-walk-create save@$side
    check "$editor" $side-walk-create outliner@$side -- --map 2
    check "$editor" $side-abbey walk@$side
    # The same editor on a bus of its own, whose folder picker always picks a copy of the old project.
    printf '#!/bin/sh\nexec dbus-run-session -- %s %s "%s" %s "$@"\n' "$python" "$here/portal.py" "$out/old project" "$editor" > "$out/$side.sh"
    chmod +x "$out/$side.sh"; [[ -e $out/old\ project ]] || cp -r "$samples/stairs-abbey" "$out/old project"
    check "$out/$side.sh" $side-abbey open@$side
done
check "$out/after.sh" after-abbey save-as@after
diff -r "$samples/stairs-abbey" "$out/old project" && echo "the old project is unchanged"
for picture in "$out"/walk@before/*.png; do cmp "$picture" "$out/walk@after/$(basename "$picture")"; done && echo "the walk looks the same in both"
