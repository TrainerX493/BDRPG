#!/usr/bin/env bash
# Run the full verification suite (docs/development/WORKFLOW.md) from any directory.
# Stops at the first failing step, names it and exits 1.
# CI splits it over two jobs: --release-tests runs only those, and --rest everything else.
set -uo pipefail
cd "$(dirname "$0")/.."

part=${1:---all}
if [[ $# -gt 1 || ! $part =~ ^--(all|release-tests|rest)$ ]]; then
    echo "usage: tools/verify.sh [--release-tests | --rest]" >&2
    exit 2
fi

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

release_tests() {
    step "tests (release)" env RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline --release
}

if [[ $part == --release-tests ]]; then
    release_tests
    echo "verify: the release tests passed"
    exit
fi

# walk STATUS EXPECTED ARGS...: the example must exit with STATUS and print exactly EXPECTED.
# Run an example and compare its exit status and combined output with the expected ones.
run_example() {
    local name=$1 expected_status=$2 expected=$3 output status=0
    shift 3
    output=$(RUSTFLAGS="-D warnings" cargo run -q --locked --offline --example "$name" -- "$@" 2>&1) || status=$?
    if [[ $status != "$expected_status" || $output != "$expected" ]]; then
        printf '%s %s: exit %s (expected %s)\n--- output\n%s\n--- expected\n%s\n' \
            "$name" "$*" "$status" "$expected_status" "$output" "$expected" >&2
        return 1
    fi
}

walk() { run_example walk "$@"; }

archive_route='Start at 1
1 -> 2 via Door(BoundaryId(1))
2 -> 4 via Walk
4 -> 5 via Walk
5 -> 1 via Transition(Portal)
Exits from 1: [2]'

# Culvert Crossing: under the bridge at 35, up the ramp via 157, then over at 135.
# fixtures/bridge-tour.json walks the same way.
bridge_steps=(32 33 34 35 36 37 38 39 157 119 118 117 116 115 125 135 145 155)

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
196 -> 173 via Walk
173 -> 196 via Walk
196 -> 219 via Walk
219 -> 242 via Door(BoundaryId(1))
242 -> 265 via Walk
265 -> 288 via Walk
Exits from 288: [265, 287, 289]' project "$dir/abbey" 1 265 242 219 196 173 196 219 242 265 288 &&
        run_example bridge_project 0 "Created $dir/bridge with map 1 (Culvert Crossing)" "$dir/bridge" &&
        walk 0 'Start at 31
31 -> 32 via Walk
32 -> 33 via Walk
33 -> 34 via Walk
34 -> 35 via Walk
35 -> 36 via Walk
36 -> 37 via Walk
37 -> 38 via Walk
38 -> 39 via Walk
39 -> 157 via Walk
157 -> 119 via Walk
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

# reachability STATUS EXPECTED ARGS...: as walk, for the reachability report example.
reachability() { run_example reachability "$@"; }

# Run the reachability example and compare stdout and stderr separately, byte for byte, so a
# swapped stream or a lost final newline fails too.
reachability_exact() {
    local expected_status=$1 expected_out=$2 expected_err=$3 dir status=0 same=1
    shift 3
    dir=$(mktemp -d) || return 1
    RUSTFLAGS="-D warnings" cargo run -q --locked --offline --example reachability -- "$@" \
        >"$dir/out" 2>"$dir/err" || status=$?
    printf '%s' "$expected_out" >"$dir/want-out"
    printf '%s' "$expected_err" >"$dir/want-err"
    cmp -s "$dir/out" "$dir/want-out" && cmp -s "$dir/err" "$dir/want-err" || same=0
    if [[ $status != "$expected_status" || $same == 0 ]]; then
        printf 'reachability %s: exit %s (expected %s)\n--- stdout diff\n' \
            "$*" "$status" "$expected_status" >&2
        diff "$dir/want-out" "$dir/out" >&2
        printf -- '--- stderr diff\n' >&2
        diff "$dir/want-err" "$dir/err" >&2
        rm -rf "$dir"
        return 1
    fi
    rm -rf "$dir"
}

# Map 2 is the Archive with a wall for its door, Start on room 5 and an island room 6:
# the portal to room 1 can't be undone, and nothing reaches room 6.
# Map 1 is the Cardinal corridor with a floor at elevation 7 over its Start.
edit_reachability_project() {
    python3 -I - "$1" "$2" <<'PY'
import json, sys
path, start_one = sys.argv[1], sys.argv[2]
with open(path) as f:
    project = json.load(f)
maps = {entry["name"]: entry["records"] for entry in project["maps"]}


def add_floor(records, node, cell):
    if all(existing != node for existing, _ in records["floors"]):
        records["floors"].append([node, cell])
        allocations = records["allocations"]
        allocations["nodes"] = max(allocations["nodes"], node)


records = maps["Cardinal"]
add_floor(records, 99, {"x": -1, "z": 0, "level_tenths": 70})
records["start"] = None if start_one == "none" else {"floor": 10, "facing": "north"}
records = maps["Archive"]
for entry in records["boundaries"]:
    if entry["boundary"]["kind"] == "door":
        entry["boundary"]["kind"] = "wall"
add_floor(records, 6, {"x": 9, "z": 9, "level_tenths": 0})
records["start"] = {"floor": 5, "facing": "north"}
with open(path, "w") as f:
    json.dump(project, f)
PY
}

reachability_reports() {
    local usage='Usage: reachability project DIR MAP_ID | reachability <cardinal|archive>'
    reachability 0 'Start at 10 at (-1, 0) elevation 0
Reachable: 4 of 4 Tile Spaces
Unreachable: none
No way back: none' cardinal &&
        reachability 0 'Start at 1 at (0, 1) elevation 0
Reachable: 5 of 5 Tile Spaces
Unreachable: none
No way back: none' archive &&
        reachability_exact 0 $'Start at 10 at (-1, 0) elevation 0\nReachable: 4 of 4 Tile Spaces\nUnreachable: none\nNo way back: none\n' '' cardinal &&
        reachability_exact 1 '' "$usage"$'\n' bogus &&
        reachability 1 "$usage" &&
        reachability 1 "$usage" bogus &&
        reachability 1 "$usage" cardinal extra &&
        reachability 1 'Expected a project directory' project || return 1
    local dir
    dir=$(mktemp -d) || return 1
    walk 0 "Created $dir/edited with maps 1 (Cardinal) and 2 (Archive)" create "$dir/edited" &&
        edit_reachability_project "$dir/edited/project.json" 10 &&
        reachability 0 'Start at 5 at (2, 0) elevation 0
Reachable: 5 of 6 Tile Spaces
Unreachable (1):
  6 at (9, 9) elevation 0
No way back (1):
  1 at (0, 1) elevation 0' project "$dir/edited" 2 &&
        reachability 1 'Start 10 is obstructed by Surface(Floor(NodeId(99)))' project "$dir/edited" 1 &&
        reachability 1 'Unknown map ID 3' project "$dir/edited" 3 &&
        reachability 1 'Expected a numeric map ID' project "$dir/edited" x &&
        reachability 1 "$dir/missing: No such file or directory (os error 2)" project "$dir/missing" 1 &&
        edit_reachability_project "$dir/edited/project.json" none &&
        reachability 1 'Map has no start' project "$dir/edited" 1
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

# HS1 (#162). The first two are the exact files the owner signed. A change to them needs a
# new signature, and a changed model needs new answers in walks.txt (see the package README).
check_highest_support() (
    cd verification/highest-support-162 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
b41f26d06c0756e59116de5f313312d91a4cc3074bf7465f417a421c72da9a3e  statements.bend
ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353  subject.bend
27accc5a6fd4edc3320670fb8202dd927a46d3e08dce7bbc478d9f6533695cff  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    sha256sum --strict --check SOURCES.sha256
)

# UW1 (#163), signed too. The same rules, with the answers in histories.txt.
check_unseen_work() (
    cd verification/unseen-work-163 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
45581966652544b4a06439f2ede8d6311f23e3f86236440c4daa8b23b00f7dcd  statements.bend
7ae93c7da94f1e31fb6ad16375c74e76a499cf3b95d3a55e6a798b680078a751  subject.bend
da5907bf3c351619ce2258e934781044c54ef50f46cb93e9dca3fb79d58daeb9  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    # All in git, so that a clean checkout has them too.
    cut -c 67- SOURCES.sha256 | xargs git ls-files --error-unmatch > /dev/null || exit 1
    sha256sum --strict --check SOURCES.sha256 || exit 1
    # The page that explains the laws gives these two hashes and the toolchain's of base.bend.
    # histories.txt begins with those of the two files that gave its answers.
    diff <(sha256sum statements.bend subject.bend &&
        sed -n 's/^  "base_sha256": "\(.*\)",$/\1  base.bend/p' ../toolchains/bend-2.0.41/evidence.json) \
        <(sed -n 's/^| .*`\(.*\)` | `\(.*\)` |$/\2  \1/p' laws/UW1.md) || exit 1
    diff <(sha256sum answers.bend subject.bend) <(head -n 2 histories.txt)
)

# PM1 (#162). The first four are exact files the owner signed; the last of them is HS1's
# signed model. A change to them needs a new signature, and a changed model needs new answers
# in maps.txt (see the package README). The proof also uses the rest of HS1, which has its own
# check above.
check_painted_map() (
    cd verification/painted-map-162 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
8ca98746a63769651db7f2834d8589b338feefb9ea77c559a9d5fca7452de707  statements.bend
b6d32ac76931fa678cda25f3c27142c67cf4561f0213b9e432e6cf0b3b16c364  map.bend
8fb4b197dd8f8980efa3f97ddda1f1015bfc5c979d18ed7775c5b0f7ac2a0574  subject.bend
ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353  ../highest-support-162/subject.bend
a0c9f0e199fd6f3fc2f2f8e8e4786cb8211ad2f7204fbdd8fcaadc2fd34bef2f  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    # All in git, so that a clean checkout has them too.
    cut -c 67- SOURCES.sha256 | xargs git ls-files --error-unmatch > /dev/null || exit 1
    sha256sum --strict --check SOURCES.sha256 || exit 1
    # The page that explains the laws gives the hashes the signature covers, and maps.txt
    # begins with those of the files that gave its answers.
    diff <(sha256sum statements.bend map.bend subject.bend ../highest-support-162/subject.bend | cut -c -64 &&
        sed -n 's/^  "base_sha256": "\(.*\)",$/\1/p' ../toolchains/bend-2.0.41/evidence.json) \
        <(sed -n 's/^| .* | `\([0-9a-f]\{64\}\)` | .*/\1/p' laws/PM1.md) || exit 1
    diff <(sha256sum answers.bend map.bend subject.bend ../highest-support-162/subject.bend) <(head -n 4 maps.txt)
)

# PD1 (#162), signed too. The first three are the files the owner signed here, the next four are
# PM1's and HS1's, which that signature covers as well. The same rules.
check_painted_doors() (
    cd verification/painted-doors-162 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
47b70b08b709cc4a29d3d49b0ad4ba74dd6d3166590fbfcc959a70672d4c2dec  statements.bend
8b699e98a664fda49a43470edb952b2005b5deb8d0859f50f491979156a1b37f  map.bend
f9c4a1c3a2bc89b03a00158d3ff9825229a0166d5eb6becfa1d298b4b634d009  subject.bend
8ca98746a63769651db7f2834d8589b338feefb9ea77c559a9d5fca7452de707  ../painted-map-162/statements.bend
b6d32ac76931fa678cda25f3c27142c67cf4561f0213b9e432e6cf0b3b16c364  ../painted-map-162/map.bend
8fb4b197dd8f8980efa3f97ddda1f1015bfc5c979d18ed7775c5b0f7ac2a0574  ../painted-map-162/subject.bend
ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353  ../highest-support-162/subject.bend
b41c070c8303b6ed5fc5e70c3b9517760254b68ef720906bee4fa5395b5cf83d  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    # All in git, so that a clean checkout has them too.
    cut -c 67- SOURCES.sha256 | xargs git ls-files --error-unmatch > /dev/null || exit 1
    sha256sum --strict --check SOURCES.sha256 || exit 1
    # The page that explains the laws gives the hashes the signature covers, and maps.txt
    # begins with those of the files that gave its answers.
    diff <(sha256sum {.,../painted-map-162}/{statements,map,subject}.bend ../highest-support-162/subject.bend | cut -c -64 &&
        sed -n 's/^  "base_sha256": "\(.*\)",$/\1/p' ../toolchains/bend-2.0.41/evidence.json) \
        <(sed -n 's/^| .* | `\([0-9a-f]\{64\}\)` | .*/\1/p' laws/PD1.md) || exit 1
    diff <(sha256sum answers.bend map.bend subject.bend ../painted-map-162/{answers,map,subject}.bend ../highest-support-162/subject.bend) \
        <(head -n 7 maps.txt)
)

# MH1 (#161), signed too. The first two are the exact files the owner signed. The same rules,
# with the answers in histories.txt.
check_map_work() (
    cd verification/map-work-161 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
2c96175b7c0722455efd7e63633719bfa8a0086d16e97ab3b21e68df21196680  statements.bend
e5b5bfb9c86391bd782014ef772f57b36b8a356bc39e2fda8b2f6336ccbe16ce  subject.bend
b31f4cfca81d26d84bf3188ecd58bfd225293a0a6bca2684954e77fc05e0af4c  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    # All in git, so that a clean checkout has them too.
    cut -c 67- SOURCES.sha256 | xargs git ls-files --error-unmatch > /dev/null || exit 1
    sha256sum --strict --check SOURCES.sha256 || exit 1
    # The page that explains the law gives these two hashes and the toolchain's of base.bend.
    # histories.txt begins with those of the files that gave its answers.
    diff <(sha256sum statements.bend subject.bend &&
        sed -n 's/^  "base_sha256": "\(.*\)",$/\1  base.bend/p' ../toolchains/bend-2.0.41/evidence.json) \
        <(sed -n 's/^| .*`\(.*\)` | `\(.*\)` |$/\2  \1/p' laws/MH1.md) || exit 1
    diff <(sha256sum answers.bend statements.bend subject.bend) <(head -n 3 histories.txt)
)

# ID1 (#161), signed too. The first two are the exact files that the owner signed. The same
# rules, with the answers in histories.txt.
check_given_numbers() (
    cd verification/given-numbers-161 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
3a972da2cd9380dbb5ed4ab53616a6709012d29e5ad48292e962fc68333c9287  statements.bend
47a1556946b2ce2bfa7ffac19f0a356992bd40b277377110a2515883a8de932c  subject.bend
808d88bcfd978f0e60b78c2d7517f876c57acbcc1dc69be0ec4679d2e606e175  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    # All in git, so that a clean checkout has them too.
    cut -c 67- SOURCES.sha256 | xargs git ls-files --error-unmatch > /dev/null || exit 1
    sha256sum --strict --check SOURCES.sha256 || exit 1
    # The page that explains the laws gives these two hashes and the toolchain's of base.bend.
    # histories.txt begins with those of the files that gave its answers.
    diff <(sha256sum statements.bend subject.bend &&
        sed -n 's/^  "base_sha256": "\(.*\)",$/\1  base.bend/p' ../toolchains/bend-2.0.41/evidence.json) \
        <(sed -n 's/^| .*`\(.*\)` | `\(.*\)` |$/\2  \1/p' laws/ID1.md) || exit 1
    diff <(sha256sum answers.bend statements.bend subject.bend) <(head -n 3 histories.txt)
)

# NL1 (#161), not signed yet. The first two are the exact files that a signature would cover. The
# same rules, with the answers in histories.txt.
check_nothing_lost() (
    cd verification/nothing-lost-161 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
219c0ee3ecf79de0f327f5dc2ded8dd7c10a4858c06d0926f3a919d7f1c2a17a  statements.bend
3b87a07f50454a24b0ebbbea011494a44216155153d5af81958b1abedb275e7d  subject.bend
4a8eedd3236c3d77382239bafbf5c1c59e6f10dd335cb5f9e6568d17134272b7  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    # All in git, so that a clean checkout has them too.
    cut -c 67- SOURCES.sha256 | xargs git ls-files --error-unmatch > /dev/null || exit 1
    sha256sum --strict --check SOURCES.sha256 || exit 1
    # The page that explains the laws gives these two hashes and the toolchain's of base.bend.
    # histories.txt begins with those of the files that gave its answers.
    diff <(sha256sum statements.bend subject.bend &&
        sed -n 's/^  "base_sha256": "\(.*\)",$/\1  base.bend/p' ../toolchains/bend-2.0.41/evidence.json) \
        <(sed -n 's/^| .*`\(.*\)` | `\(.*\)` |$/\2  \1/p' laws/NL1.md) || exit 1
    diff <(sha256sum answers.bend statements.bend subject.bend) <(head -n 3 histories.txt)
)

# SM1 (#163). The first two are the exact files that the owner signed. The same
# rules, with the answers in histories.txt.
check_saved_mark() (
    cd verification/saved-mark-163 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
2ddab6de280a312711d127eb60fffe8ad4ff103012704b215fd1479cccb78d8d  statements.bend
7795a5c426093fd88e390c5d4abf4dc6cfe1c0162b9de432a24637b52f0529e4  subject.bend
b4a8f38b601d31710dba8a060f64c53af1d15a98488e899484bc188ac1d216c7  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    # All in git, so that a clean checkout has them too.
    cut -c 67- SOURCES.sha256 | xargs git ls-files --error-unmatch > /dev/null || exit 1
    sha256sum --strict --check SOURCES.sha256 || exit 1
    # The page that explains the laws gives these two hashes and the toolchain's of base.bend.
    # histories.txt begins with those of the files that gave its answers.
    diff <(sha256sum statements.bend subject.bend &&
        sed -n 's/^  "base_sha256": "\(.*\)",$/\1  base.bend/p' ../toolchains/bend-2.0.41/evidence.json) \
        <(sed -n 's/^| .*`\(.*\)` | `\(.*\)` |$/\2  \1/p' laws/SM1.md) || exit 1
    diff <(sha256sum answers.bend statements.bend subject.bend) <(head -n 3 histories.txt)
)

# The signed models' own answers for the game's tests (#97). The contact model is a copy of the
# signed one; the plan and heading models are checked above.
check_production_answers() (
    cd verification/production-97 || exit 1
    sha256sum --strict --check - <<'ROOTS' || exit 1
257d4186e5e0aefa11db6615072d8c213da07754e2acd36d95ed8235930d62d5  ../wall-grazing-162/model/approved_contact/contact.bend
9f46bf4c7dc0a733c3b9da6bad6adaf6e7733b4ad7be92e325a371f4a05f9bd6  SOURCES.sha256
ROOTS
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    sha256sum --strict --check SOURCES.sha256
)

# The same for histories (#161). Their models are checked above, with the proofs.
check_history_answers() (
    cd verification/production-161 || exit 1
    echo '6fcca9554dfc6ad14eea7319fab2a112e5087b19f6677ef7fd459d80ba194099  SOURCES.sha256' | sha256sum --strict --check - || exit 1
    # Exactly these regular files, no links.
    diff <(sed 's/^.\{66\}/f /' SOURCES.sha256 | sort) \
        <(find . ! -type d ! -path ./README.md ! -path ./SOURCES.sha256 -printf '%y %P\n' | sort) || exit 1
    sha256sum --strict --check SOURCES.sha256
)

step "Bend connection definitions" check_connection_definitions
step "Bend connection proof sources" check_connection_proofs
step "Bend diagnostic identity proof sources" python3 -IB tools/check-bend-law.py \
    verification/diagnostic-identity/proof.json 9fab7a9e62421c01812f4064cf89f756adb7149df781c33b4a147fd1b3de3904
step "Bend first contact proof sources" python3 -IB tools/check-bend-law.py \
    verification/first-contact/proof.json a4cf18b9f86c6f350ca326b2663a3108f0c9efe831b58578e8609f2e8bd28e8e
step "Bend coplanar support and canonical route proof sources" python3 -IB tools/check-coplanar-162-sources.py \
    verification/coplanar-162 193022da9d2e81b94a885fc915f159bccffd32f24fc2a2540fb80e3a8fb82fdf
step "Bend mixed two-map history proof sources" python3 -IB tools/check-mixed-history-161-sources.py \
    verification/mixed-history-161
step "Bend ordinary Wall Height history proof sources" python3 -IB tools/check-ordinary-history-161-sources.py \
    verification/ordinary-history-161
step "Bend Wall Height Apply proof sources" python3 -IB tools/check-wall-height-160-sources.py \
    verification/wall-height-160
step "Bend Wall Height Apply UI proof sources" python3 -IB tools/check-wall-height-ui-u2-sources.py \
    verification/wall-height-ui-u2
step "Bend shared typed Wall Height history proof sources" python3 -IB tools/check-typed-height-history-r2-sources.py \
    verification/typed-height-history-r2 defbbc6b08e04e2c4fbcbdb725072cf8494a99b2e7db0c7cb9d79e99fa6dbcd9
step "Bend ordinary four-way proof sources" python3 -IB tools/check-ordinary-four-way-162-sources.py \
    verification/ordinary-four-way-162 03203f928b180ca2a63bee8c48df4c054cf941f5a5d9791e335de6c3b1586036
step "Bend Portal-to-Walk proof sources" python3 -IB tools/check-portal-walk-162-sources.py \
    2d56782604bcf50cf6fbfe27a0aecfd8fadbb7d09e09dfb3eae7887aa662e018
step "Bend wall-grazing proof sources" python3 -IB tools/check-wall-grazing-162-sources.py \
    d45b217a761eefdce910faa6100c5d05dcd2de05365e71150803ed44a7e807ff
step "Bend ramp side-landing proof sources" python3 -IB tools/check-ramp-side-162-sources.py \
    22e1415a5e1a8754a2d05f83b2db09a2b26e25ad99e894ec2c6e3f7d0e45fb07
step "Bend ordinary reciprocity proof sources" python3 -IB tools/check-ordinary-reciprocity-162-sources.py \
    023458602f9e1eacc91771f4c951fadb61f545016b63a47ba104ae3d63dcc79c
step "Bend abstract first-contact visit-order proof sources" python3 -IB tools/check-first-contact-visit-order-162-sources.py \
    56941676a9205d2bdb8a2b270b6da242a37c708e26fd2a71cb58a46f0009f064
step "Bend highest support proof sources" check_highest_support
step "Bend saving proof sources" check_unseen_work
step "Bend painted map proof sources" check_painted_map
step "Bend painted doors proof sources" check_painted_doors
step "Bend map work proof sources" check_map_work
step "Bend given numbers proof sources" check_given_numbers
step "Bend nothing lost proof sources" check_nothing_lost
step "Bend unsaved mark proof sources" check_saved_mark
step "Bend answers for the game" check_production_answers
step "Bend answers for the editor's histories" check_history_answers
step "rustfmt" cargo fmt --all -- --check
step "clippy (host)" cargo clippy --workspace --all-targets --locked --offline -- -D warnings
step "clippy (wasm32)" cargo clippy --workspace --all-targets --locked --offline --target wasm32-unknown-unknown -- -D warnings
step "tests (debug)" env RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline
[[ $part == --rest ]] || release_tests
step "mutation report" python3 -IB tests/mutants-report.py
step "native check reports" python3 -IB tests/native-check.py
step "desktop build helper" bash tests/build-desktop.sh
step "workshop build" python3 editor/build.py
step "workshop tests" node tests/workshop.mjs
step "workshop UI tests" node tests/workshop-ui.mjs
step "walk routes" walk_routes
step "reachability reports" reachability_reports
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
if [[ $part == --rest ]]; then
    echo "verify: all steps but the release tests passed"
else
    echo "verify: all steps passed"
fi
