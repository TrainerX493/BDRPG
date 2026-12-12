#!/usr/bin/env bash
# Run after a release desktop build. The portal probe needs dbus-run-session and PyGObject.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --manifest-path desktop/Cargo.toml --release --locked --offline
evidence=docs/reviews/evidence
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$evidence/2026-12-12-i44-input/build-probe.sh" "$PWD/desktop/src/input.rs" "$work/input"
for mode in multiple focus mixed interleaved frames frames-touch; do
    for buffers in always waiting; do
        echo "input: $mode $buffers"
        "$work/input" "$mode" "$buffers"
    done
done
bash "$evidence/2026-12-12-i58-portal/run.sh"
