#!/usr/bin/env bash
# Run the full verification suite (docs/development/WORKFLOW.md) from any directory.
# Stops at the first failing step, names it and exits 1.
set -uo pipefail
cd "$(dirname "$0")/.."

command -v cargo >/dev/null || PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v cargo >/dev/null; then
    echo "verify: cargo is not on PATH; see docs/development/WORKFLOW.md#developer-setup" >&2
    exit 1
fi

step() {
    local name=$1
    shift
    echo "==> $name"
    if ! "$@"; then
        echo "verify: FAILED at step: $name" >&2
        exit 1
    fi
}

pinned_rustc() {
    local pin version
    pin=$(sed -n 's/^channel = "\([0-9]\+\.[0-9]\+\.[0-9]\+\)"$/\1/p' rust-toolchain.toml)
    [[ -n $pin ]] || { echo 'rust-toolchain.toml must pin an exact channel = "X.Y.Z"' >&2; return 1; }
    version=$(rustc --version) || return
    echo "$version"
    [[ $version == "rustc $pin "* ]] || { echo "expected rustc $pin from rust-toolchain.toml" >&2; return 1; }
}

step "toolchain" pinned_rustc

# walk STATUS EXPECTED ARGS...: the example must exit with STATUS and print exactly EXPECTED.
walk() {
    local expected_status=$1 expected=$2 output status=0
    shift 2
    output=$(RUSTFLAGS="-D warnings" cargo run -q --locked --offline --example walk -- "$@" 2>&1) || status=$?
    if [[ $status != "$expected_status" || $output != "$expected" ]]; then
        printf 'walk %s: exit %s (expected %s)\n--- output\n%s\n--- expected\n%s\n' \
            "$*" "$status" "$expected_status" "$output" "$expected" >&2
        return 1
    fi
}

archive_route='Start at 1
1 -> 2 via Door(BoundaryId(1))
2 -> 4 via Walk
4 -> 5 via Walk
5 -> 1 via Transition(Portal)
Exits from 1: [2]'

# Under the bridge at 35, up the stairs and back over it at 135 (fixtures/bridge-tour.json).
bridge_steps=(32 33 34 35 36 37 38 39 119 118 117 116 115 125 135 145 155)

walk_routes() {
    walk 0 "$archive_route" archive 2 4 5 1 &&
        walk 0 'Start at 10
10 -> 20 via Walk
20 -> 30 via Walk
30 -> 40 via Walk
Exits from 40: [30]' cardinal 20 30 40 &&
        walk 1 'Start at 1
No connection from 1 to 5' archive 5 || return 1
    local dir
    dir=$(mktemp -d) || return 1
    walk 0 "Created $dir/dungeon with maps 1 (Cardinal) and 2 (Archive)" create "$dir/dungeon" &&
        walk 0 "$archive_route" project "$dir/dungeon" 2 2 4 5 1 &&
        RUSTFLAGS="-D warnings" cargo run -q --locked --offline --example demo_project -- "$dir/abbey" &&
        walk 0 'Start at 288
288 -> 265 via Walk
265 -> 242 via Walk
242 -> 219 via Door(BoundaryId(1))
219 -> 196 via Walk
196 -> 173 via Transition(Stair)
173 -> 196 via Transition(Stair)
196 -> 219 via Walk
219 -> 242 via Door(BoundaryId(1))
242 -> 265 via Walk
265 -> 288 via Walk
Exits from 288: [265, 287, 289]' project "$dir/abbey" 1 265 242 219 196 173 196 219 242 265 288 &&
        RUSTFLAGS="-D warnings" cargo run -q --locked --offline --example bridge_project -- "$dir/bridge" &&
        walk 0 'Start at 31
31 -> 32 via Walk
32 -> 33 via Walk
33 -> 34 via Walk
34 -> 35 via Walk
35 -> 36 via Walk
36 -> 37 via Walk
37 -> 38 via Walk
38 -> 39 via Walk
39 -> 119 via Transition(Stair)
119 -> 118 via Walk
118 -> 117 via Walk
117 -> 116 via Walk
116 -> 115 via Walk
115 -> 125 via Walk
125 -> 135 via Walk
135 -> 145 via Walk
145 -> 155 via Walk
Exits from 155: [145, 154, 156]' project "$dir/bridge" 1 "${bridge_steps[@]}"
    local status=$?
    rm -rf "$dir"
    return $status
}

check_connection_definitions() {
    local manifest=verification/connection-definitions.sha256
    local entries file
    entries=$(cut -c 67- "$manifest") || return 1
    for file in verification/{connections,connection_parity}.bend; do
        if ! grep -Fxq "$file" <<< "$entries"; then
            printf '%s: missing hash for %s\n' "$manifest" "$file" >&2
            return 1
        fi
    done
    sha256sum --strict --check "$manifest"
}

# No Bend install in CI. Check the two exact roots approved in #55 before trusting
# any filenames. Rows 1–3 live here. The optional kernel replay checks all six.
check_connection_proofs() (
    cd verification || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
5ff4591440d3014d613593ed7e9e1653dfd6bd8cf2d76f358e8f72029a531637  plan.sha256
362c3b9f3647d175601ced2e3557570d81ad54cf8e77533e0d05251d25c91bab  heading.sha256
ROOTS
    for law in plan heading; do
        head -n 3 "$law.sha256" | sha256sum --strict --check - || exit 1
    done
    # This separate list pins the reviewed proof sources, not the signed inputs.
    echo '1692c8c811f82485168db355661037d483ad80de6648e7ac10730b4947e79c2a  connection-proofs.sha256' | sha256sum --strict --check - || exit 1
    sha256sum --strict --check connection-proofs.sha256
)

step "Bend connection definitions" check_connection_definitions
step "Bend connection proof sources" check_connection_proofs
step "rustfmt" cargo fmt --all -- --check
step "clippy (host)" cargo clippy --workspace --all-targets --locked --offline -- -D warnings
step "clippy (wasm32)" cargo clippy --workspace --all-targets --locked --offline --target wasm32-unknown-unknown -- -D warnings
step "tests (debug)" env RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline
step "tests (release)" env RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline --release
step "workshop build" python3 editor/build.py
step "workshop tests" node tests/workshop.mjs
step "workshop UI tests" node tests/workshop-ui.mjs
step "walk routes" walk_routes
# The fixture test must not write git config outside its temp directory (XDG_CONFIG_HOME is common).
scratch_cleanup() {
    local dir before status=0
    dir=$(mktemp -d) || return 1
    mkdir -p "$dir/git" && printf '[user]\n\tname = Owner\n' >"$dir/git/config"
    before=$(sha256sum <"$dir/git/config")
    XDG_CONFIG_HOME=$dir tests/clean-scratch.sh || status=1
    if [[ $(sha256sum <"$dir/git/config") != "$before" ]]; then
        echo "tests/clean-scratch.sh changed \$XDG_CONFIG_HOME/git/config" >&2
        status=1
    fi
    rm -rf "$dir"
    return $status
}

step "scratch cleanup" scratch_cleanup
echo "verify: all steps passed"
