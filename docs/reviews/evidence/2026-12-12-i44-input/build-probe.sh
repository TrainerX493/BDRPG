#!/usr/bin/env bash
# Run from the repo root after a release desktop build: build-probe.sh INPUT_RS OUT [rustc args].
# For the pre-fix control, pass `git show f37085a:desktop/src/input.rs` as INPUT_RS and `--cfg old`.
set -euo pipefail
root=${CARGO_TARGET_DIR:-$PWD/desktop/target}/release/build
args=()
while IFS= read -r -d '' path; do args+=(-L "dependency=$path"); done < <(find "$root" -type d -name out -print0)
for name in bevy bevy_egui; do
  lib=$(find "$root/$name" -name "lib${name}*.rlib" -printf '%T@ %p\n' | sort -rn | sed -n '1s/^[^ ]* //p')
  args+=(--extern "$name=$lib")
done
in=$1 out=$2; shift 2
CARGO_MANIFEST_DIR=$PWD/desktop PRESS_INPUT_SRC=$in rustc --edition 2021 -C opt-level=1 --cap-lints allow "${args[@]}" "$@" docs/reviews/evidence/2026-12-12-i44-input/mixed-input-probe.rs -o "$out"
