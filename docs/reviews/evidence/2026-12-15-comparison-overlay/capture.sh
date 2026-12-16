#!/usr/bin/env bash
# capture.sh SIDE NAME ARGS... : one still from the before or after binary, under Xvfb with lavapipe.
set -euo pipefail
side=$1 name=$2
shift 2
cd /home/claude/bdrpg
out=.evidence/cmp/$side
mkdir -p "$out"
rm -f "$out/$name.png" "$out/$name.json"
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json timeout 300 \
  xvfb-run -a -s "-screen 0 2560x1440x24" \
  /home/claude/bin/bdrpg-editor-$side .evidence/cmp/strata --capture "$out/$name.png" "$@" >/dev/null 2>&1
echo "$side/$name $(sha256sum "$out/$name.png" | cut -c1-16)"
