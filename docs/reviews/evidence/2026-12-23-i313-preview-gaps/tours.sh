#!/usr/bin/env bash
# tours.sh BIN_DIR ABBEY CULVERT TOURS: both scripted walks on both builds, dark and light.
# About six minutes on four cores without a GPU.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 abbey=$2 culvert=$3 out=$4
tour=$here/../2026-12-23-i292-preview-palette/tour.sh fixtures=$here/../../../../fixtures
mkdir -p "$out"
for side in before after; do
    for theme in dark light; do
        echo "$bin/editor-$side $abbey $fixtures/abbey-tour.json $out/abbey-$side-$theme $theme 1"
        echo "$bin/editor-$side $culvert $fixtures/bridge-current-tour.json $out/culvert-$side-$theme $theme 1"
    done
done | xargs -P 4 -L 1 bash "$tour"
