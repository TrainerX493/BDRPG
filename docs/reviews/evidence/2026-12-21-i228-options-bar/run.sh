#!/bin/sh
# Usage: run.sh master|after WIDTH HEIGHT SCALE
# Needs editor-master and editor-after (release builds of each side) in $EDITOR_DIR, the folder of
# this script by default, and fixture/project/project.json made by `walk create fixture/project`.
side=$1 w=$2 h=$3 s=$4
here=$(cd "$(dirname "$0")" && pwd)
out=$here/runs/$side-${w}x${h}@$s
rm -rf "$out"; mkdir -p "$here/runs"
proj=$(mktemp -d /tmp/i228p.XXXXXX)
cp "$here/fixture/project/project.json" "$proj/"
timeout 300 python3 -I "$here/drive.py" "${EDITOR_DIR:-$here}/editor-$side" "$proj" "$out" "$w" "$h" "$s"
status=$?
rm -rf "$proj"
exit $status
