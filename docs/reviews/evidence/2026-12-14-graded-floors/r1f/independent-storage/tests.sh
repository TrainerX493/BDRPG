#!/usr/bin/env bash
set -euo pipefail
umask 077
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR
TMPDIR=$(mktemp -d "$PWD/.evidence/stock.XXXXXX")
git rev-parse HEAD HEAD^{tree}
rustc --version
cargo test --locked --offline -p bdrpg --lib destination_version_tests
cargo test --locked --offline -p bdrpg --test create_project --test graded_project --test marked_copy --test graded_contacts --test graded_planes --test graded_seams --test graded_floors -- --test-threads 1
cargo test --locked --offline -p editor-model --test session -- graded_copy_switches smooth_paint_default_ fractional_strokes_and_fill --test-threads 1
cargo test --locked --offline --manifest-path desktop/Cargo.toml -- dialogs::copy::tests:: palette_dismissals_cannot_pick_another_tool_or_edit_the_map smooth_brush_ view_band_ paint_elevation_tab_ plane_camera_ preview::scene::tests:: --test-threads 1
test -z "$(git status --porcelain)"
