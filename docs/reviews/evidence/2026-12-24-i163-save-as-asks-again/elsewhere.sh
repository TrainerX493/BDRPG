#!/usr/bin/env bash
# elsewhere.sh NEW_DIR: check the branch that other systems use, in a scratch copy with the
# Linux conditions reversed. It leaves out the tests that need Linux's lock or its own rename.
set -euo pipefail
cd "$(dirname "$0")/../../../.."
mkdir "$1"
git archive HEAD | tar -xf - -C "$1"
cd "$1"
sed -i 's/#\[cfg(not(target_os = "linux"))\]/#[cfg(all())]/; s/#\[cfg(target_os = "linux")\]/#[cfg(any())]/
    s/not(target_os = "linux")/all()/; s/all(\(.*\), target_os = "linux")/any()/' src/storage.rs src/storage/{binding,tests}.rs
sed -i 's/cfg(target_os = "linux")/cfg(any())/' tests/project.rs crates/editor-model/tests/{session,unseen_work}.rs
cargo clippy --workspace --all-targets --locked --offline -- -D warnings -A clippy::non_minimal_cfg
cargo test --workspace --locked --offline --no-fail-fast --lib --test project --test session --test clipboard
cargo test --locked --offline -p editor-model --test failed_saves -- --skip lock --skip rename
