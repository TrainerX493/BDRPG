#!/bin/bash
# Negative controls for the connection fixture (#51). Each must fail where it says, or the script exits 1.
# Usage, from the repository root: controls.sh <scratch dir>. Needs bend and cargo on PATH.
set -u
out=$(realpath -m "$1")
root=$PWD
mkdir -p "$out"
bad=0
bend_path=$(command -v bend) || { echo "bend is not on PATH"; exit 1; }
cases=$(grep -c '^[HM] ' verification/connection-cases.txt)

echo "######## Inputs"
sha256sum "$bend_path" | sed "s#$HOME#~#"
sha256sum "$0" verification/LAWS.bend verification/connection-cases.txt verification/connections.bend \
  verification/connection_parity.bend fixtures/connection_cases.rs tests/connection_cases.rs \
  examples/bend_connections.rs src/dungeon.rs src/movement.rs src/navigation.rs

# clean: names the scratch directory, the repository and the home directory instead of spelling them out.
clean() { sed "s#$out#\$OUT#g; s#$root#\$REPO#g; s#$HOME#~#g"; }

# expect NAME RESULT EXPECT: RESULT ends in exit=N and must be a failure containing EXPECT.
expect() {
  echo "$2" | clean | awk '/^(DISAGREE|MISSING)/ { if (++n[$1] > 2) next } 1' | sed 's/^/   /'
  case $2 in
    *exit=0) echo "   CONTROL BROKEN: $1 passed"; bad=1 ;;
    *"$3"*) ;;
    *) echo "   CONTROL BROKEN: $1 failed without \"$3\""; bad=1 ;;
  esac
}

# mutate NAME FILE SED: applies SED to FILE in $repo, after restoring it from the repository.
mutate() {
  cp "$root/$2" "$repo/$2"
  sed -E -i "$3" "$repo/$2"
  echo "== $1: $2"
  if cmp -s "$root/$2" "$repo/$2"; then echo "   CONTROL BROKEN: mutation changed nothing"; bad=1; fi
  diff -u --label "\$REPO/$2" --label "\$OUT/crate/$2" "$root/$2" "$repo/$2" | sed 's/^/   /'
}

harness() {
  (cd "$repo" && cargo run -q --locked --offline --example bend_connections -- ${1:-1} 2>&1; echo "exit=$?")
}

kernel_test() {
  (cd "$repo" && cargo test -q --locked --offline --test connection_cases 2>&1 | grep -E ': (reference|kernel) |panicked|fixture line|^error|test result'; echo "exit=${PIPESTATUS[0]}")
}

# fake NAME BODY: a stand-in for bend, called as `bend RUNNER INPUT`.
fake() {
  printf '#!/bin/bash\n%s\n' "$2" > "$out/$1"
  chmod +x "$out/$1"
  export BEND="$out/$1"
}

repo="$out/crate"
rm -rf "$repo"; mkdir -p "$repo"
cp -r Cargo.toml Cargo.lock rust-toolchain.toml crates src examples fixtures tests verification "$repo"
rm -rf "$repo/crates/editor-model/target"
export CARGO_TARGET_DIR="$out/target"

echo "######## Unchanged"
echo "== baseline"
result=$(harness)
echo "$result" | sed 's/^/   /'
[[ $result == *"$cases agree, 0 disagree, 0 missing"*exit=0 ]] || { echo "   CONTROL BROKEN: baseline failed"; bad=1; }

echo "######## Rust reference"
declare -A reference=(
  [reach_strict]='s/> \*reach as u16/>= *reach as u16/'
  [own_face_only]='s/faces.get\(&edge\(b, back\)\)\]/None]/'
  [portal_both_ways]='s/portals.iter\(\).map\(\|&\(from, to\)\| \(from, to, Via::Portal\)\)/portals.iter().flat_map(|\&(from, to)| [(from, to, Via::Portal), (to, from, Via::Portal)])/'
  [no_ambiguity]='s/else if near.len\(\) == 1/else if !near.is_empty()/'
  [no_wrap]='s/\.min\(32 - e.abs_diff\(requested\)\)//'
  [door_as_walk]='s/if pair.contains\(&Some\(&Face::Door\)\)/if false/'
  [south_edge]='s/Side::S => \(x, z \+ 1, f.level, false\)/Side::S => (x, z, f.level, false)/'
  [adapter_north_south_swapped]='s/Side::N => spatial::Side::North/Side::N => spatial::Side::South/; s/Side::S => spatial::Side::South,/Side::S => spatial::Side::North,/'
  [shared_cell_allowed]='s/a.id == b.id \|\| \(a.x, a.z, a.level\) == \(b.x, b.z, b.level\)/a.id == b.id/'
)
for m in reach_strict own_face_only portal_both_ways no_ambiguity no_wrap door_as_walk south_edge shared_cell_allowed; do
  mutate "$m" fixtures/connection_cases.rs "${reference[$m]}"
  expect "$m" "$(kernel_test)" ": reference "
done
mutate adapter_north_south_swapped fixtures/connection_cases.rs "${reference[adapter_north_south_swapped]}"
expect adapter_north_south_swapped "$(kernel_test)" ": kernel "
cp fixtures/connection_cases.rs "$repo/fixtures/connection_cases.rs"

echo "######## Kernel"
mutate kernel_reach_exclusive src/dungeon.rs 's/range\(bound\(-reach\)\.\.=bound\(reach\)\)/range(bound(-reach)..bound(reach))/'
expect kernel_reach_exclusive "$(kernel_test)" ": kernel "
cp src/dungeon.rs "$repo/src/dungeon.rs"
mutate kernel_no_ambiguity src/movement.rs 's/^    if ambiguous \{/    if false \&\& ambiguous {/'
expect kernel_no_ambiguity "$(kernel_test)" ": kernel "
cp src/movement.rs "$repo/src/movement.rs"
mutate kernel_own_face_only src/navigation.rs 's/let other = self.boundaries\(\).get\(&next.edge\(side.opposite\(\)\)\);/let other: Option<\&Boundary> = None;/'
expect kernel_own_face_only "$(kernel_test)" ": kernel "
cp src/navigation.rs "$repo/src/navigation.rs"

echo "######## Fixture"
mutate wrong_expectation verification/connection-cases.txt 's/^(M blocked\/beyond-reach .*) = -$/\1 = 1>2:walk,2>1:walk/'
expect wrong_expectation "$(kernel_test)" "blocked/beyond-reach"
expect wrong_expectation_bend "$(harness)" "DISAGREE blocked/beyond-reach"
mutate fixture_unencodable verification/connection-cases.txt 's/^(H blocked\/no-exits) 8 /\1 eight /'
expect fixture_unencodable "$(kernel_test)" "is not a number from 0 to 2^48 - 1"
cp verification/connection-cases.txt "$repo/verification/connection-cases.txt"

echo "######## Bend model"
declare -A model=(
  [bend_reach_strict]='s/Nat.is_le\(dist\(a, b\), reach\)/Nat.is_lt(dist(a, b), reach)/'
  [bend_own_face_only]='s/travel\(face_on\(m, Plan.boundaries\(m\), edge\(a, s\)\), face_on\(m, Plan.boundaries\(m\), edge\(b, opposite\(s\)\)\)\)/travel(face_on(m, Plan.boundaries(m), edge(a, s)), None{})/'
  [bend_jump_both_ways]='s/case Con\{Jump\{s, d\}, t\}:/case Con{Jump{+s, +d}, t}:/; s/Link\{s, d, Portal\{\}\} <> jumps\(t\)/Link{s, d, Portal{}} <> (Link{d, s, Portal{}} <> jumps(t))/'
  [bend_no_ambiguity]='s/only.pick\(h, all_same\(t, h\)\)/only.pick(h, True{})/'
  [bend_negative_turn]='s/Nat.sub\(32n, Nat.mod\(1n\+n, 32n\)\)/Nat.sub(32n, Nat.mod(n, 32n))/'
  [bend_no_wrap]='s/Nat.min\(gap\(a, b\), Nat.sub\(32n, gap\(a, b\)\)\)/gap(a, b)/'
  [bend_edge_ignores_level]='s/Bool.and\(Int.same\(l, l2\), Bool.same\(u, u2\)\)/Bool.same(u, u2)/'
  [bend_south_edge]='s/Edge\{x, Int.succ\(z\), l, False\{\}\}/Edge{x, z, l, False{}}/'
  [bend_shared_cell_allowed]='s/Bool.not\(same_cell\(a, f\)\)/True{}/'
)
export BEND="$bend_path"
for m in bend_reach_strict bend_own_face_only bend_jump_both_ways bend_no_ambiguity bend_negative_turn bend_no_wrap bend_edge_ignores_level bend_south_edge bend_shared_cell_allowed; do
  mutate "$m" verification/connections.bend "${model[$m]}"
  expect "$m" "$(harness)" "DISAGREE"
done
mutate bend_ill_typed verification/connections.bend 's/^def gap\(\+a: Nat, \+b: Nat\)/def gap(a: Nat, b: Nat)/'
expect bend_ill_typed "$(harness)" "SOME PROOFS FAIL"
cp verification/connections.bend "$repo/verification/connections.bend"

echo "######## Exchange"
fake_control() { echo "== $1"; expect "$1" "$(harness "${3:-1}")" "$2"; }
export BEND="$out/no-such-bend"
fake_control missing_bend "could not start"
fake exit3.sh 'echo boom >&2; exit 3'
fake_control nonzero_exit "Bend failed (exit status: 3)"
fake bad_query.sh "sed '1s/^H \([^ ]*\) 8 /H \1 X /' \"\$2\" > '$out/bad_query.txt'; exec '$bend_path' \"\$1\" '$out/bad_query.txt'"
fake_control malformed_query "malformed query: H ordinary/straight X "
fake garbage.sh 'echo garbage'
fake_control malformed_output "malformed Bend output line"
fake bad_answer.sh "'$bend_path' \"\$@\" | sed '1s/ 8 8\$/ 8 eight/'"
fake_control malformed_answer "ordinary/straight: malformed answer"
fake extra.sh "'$bend_path' \"\$@\"; echo 'unasked/case -'"
fake_control extra_answer "Bend answered unasked unasked/case"
fake short.sh "'$bend_path' \"\$@\" | head -n 40"
fake_control missing_answers "$((cases - 40)) missing"
fake twice.sh "'$bend_path' \"\$@\" | sed 1p"
fake_control duplicate_answer "answered ordinary/straight twice"
fake unstable.sh "f='$out/unstable.count'; n=\$(cat \"\$f\" 2>/dev/null || echo 0); echo \$((n+1)) > \"\$f\"; '$bend_path' \"\$@\" | sed \"1s/\$/\$((n%2))/\""
rm -f "$out/unstable.count"
fake_control unstable_output "run 2 output differs from run 1" 2
exit $bad
