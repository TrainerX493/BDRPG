#!/bin/bash
# Negative controls for the deletion laws (#26). Each control must fail where it says, or the script exits 1.
# Usage, from the repository root: controls.sh <scratch dir>
# bend, lean (for --verdict) and cargo on PATH.
set -u
out=$(realpath -m "$1")
root=$PWD
here=$(dirname "$(realpath "$0")")
mkdir -p "$out"
bad=0
bend_path=$(command -v bend) || { echo "bend is not on PATH"; exit 1; }
clean() { sed 's/\x1b\[[0-9;]*m//g'; }

# expect NAME STATUS RESULT EXPECT: STATUS is fail or pass; RESULT ends in exit=N.
expect() {
  echo "$3" | sed 's/^/   /'
  case $2:$3 in
    fail:*exit=0) echo "   CONTROL BROKEN: $1 passed"; bad=1 ;;
    pass:*exit=0) ;;
    pass:*) echo "   CONTROL BROKEN: $1 failed"; bad=1 ;;
    *"$4"*) ;;
    *) echo "   CONTROL BROKEN: $1 failed without \"$4\""; bad=1 ;;
  esac
}

# copy NAME FILE SED: verification/ copied to $out/NAME with SED applied to FILE.
copy() {
  rm -rf "$out/$1"; cp -r verification "$out/$1"
  sed -E -i "$3" "$out/$1/$2"
  echo "== $1: $2 mutation"
  if cmp -s "verification/$2" "$out/$1/$2"; then echo "   CONTROL BROKEN: mutation changed nothing"; bad=1; fi
  diff -u "verification/$2" "$out/$1/$2" | sed 's/^/   /'
}

# verdict NAME STATUS EXPECT: bend --verdict on the copy's PROOF.bend.
verdict() {
  expect "$1" "$2" "$(cd "$out/$1" && bend PROOF.bend --verdict 2>&1 | clean; echo "exit=${PIPESTATUS[0]}")" "${3:-}"
}

# refute NAME LAWS: the refutation refute/NAME.bend against LAWS's definitions, with its laws cut.
refute() {
  local dir="$out/refute-$1-$2"
  rm -rf "$dir"; mkdir -p "$dir"
  cp "$here/refute/$1.bend" "$here/refute/clash.bend" "$dir/"
  sed '/^# A · Reference integrity/,$d' "$3" > "$dir/LAWS.bend"
  echo "== refute/$1.bend against the $2 definitions"
  local status=pass; [[ $2 == real ]] && status=fail
  expect "refute $1 ($2)" $status "$(cd "$dir" && bend "$1.bend" --verdict 2>&1 | clean; echo "exit=${PIPESTATUS[0]}")" "Location: "
}

links='put\(Link, Bool.and\(Bool.not\(same\(s, x\)\), Bool.not\(same\(d, x\)\)\),'
declare -A mutant=(
  [keep_incoming]="s/$links/put(Link, Bool.not(same(s, x)),/"
  [keep_outgoing]="s/$links/put(Link, Bool.not(same(d, x)),/"
  [drop_unrelated]="s/$links/put(Link, Bool.and(Bool.and(Bool.not(same(s, x)), Bool.not(same(d, x))), Bool.not(same(s, d))),/"
  [keep_node]='s/put\(Nat, Bool.not\(same\(h, x\)\), h,/put(Nat, True{}, h,/'
)

echo "######## Proofs"
# Each erase mutation breaks the proof, and its refutation shows the targeted law is false, not just unproven.
for m in keep_incoming keep_outgoing drop_unrelated keep_node; do
  copy "$m" LAWS.bend "${mutant[$m]}"
  verdict "$m" fail "SOME PROOFS FAIL"
  refute "$m" mutated "$out/$m/LAWS.bend"
  refute "$m" real verification/LAWS.bend
done

copy hole PROOF.bend 's/^      nodes\(ns, x, y\)$/      ?TODO/'
verdict hole fail "1 TODO found"
copy open_law PROOF.bend '/^def L.link_effect/,/^$/d'
verdict open_law fail "1 TODO found"
copy unsafe PROOF.bend 's/^def L.node_effect/@unsafe def L.node_effect/'
verdict unsafe fail "SOME PROOFS FAIL"

# hashed NAME DIR STATUS: compares DIR/LAWS.bend's SHA-256 with the one FORMAL-VERIFICATION records.
recorded=$(grep -o 'Current LAWS.bend SHA-256: `[0-9a-f]\{64\}`' docs/FORMAL-VERIFICATION.md | grep -o '[0-9a-f]\{64\}')
hashed() {
  local actual; actual=$(sha256sum "$2/LAWS.bend" | cut -d' ' -f1)
  echo "== $1: LAWS.bend hash"
  if [[ $actual == "$recorded" ]]; then
    expect "$1" "$3" "$(echo "LAWS.bend $actual matches the recorded hash"; echo exit=0)"
  else
    expect "$1" "$3" "$(echo "LAWS.bend $actual differs from the recorded ${recorded:-<none>}"; echo exit=1)" "differs"
  fi
}
hashed recorded_hash verification pass

# A constant wellformed makes law A vacuous; A's proof becomes {==}. wellformed_one_link rejects it.
weak='/^def wellformed/,/^$/c\def wellformed(g: Graph) -> Bool:\n  True{}\n'
vacuous='/^def L.reference_integrity/,/^$/c\def L.reference_integrity(g, x, ok):\n  {==}\n'
copy weak_wellformed LAWS.bend "$weak"
sed -E -i "$vacuous" "$out/weak_wellformed/PROOF.bend"
# wellformed_append holds for a constant too; its proof becomes {==} as well.
sed -E -i '/^def L.wellformed_append/,/^$/c\def L.wellformed_append(ns, ls, ks):\n  {==}\n' "$out/weak_wellformed/PROOF.bend"
verdict weak_wellformed fail "Location: L.wellformed_one_link"
# Deleting the meaning laws and their proofs lets it check, but changes LAWS.bend's hash.
rm -rf "$out/weak_unguarded"; cp -r "$out/weak_wellformed" "$out/weak_unguarded"
sed -i '/^# What the helpers mean\./,$d' "$out/weak_unguarded/LAWS.bend"
sed -i '/^def L.same_refl(/,/^$/d; /^def L.same_eq(/,/^$/d; /^# What the helpers mean$/,$d' "$out/weak_unguarded/PROOF.bend"
echo "== weak_unguarded: weak_wellformed without the meaning laws (expected to check)"
verdict weak_unguarded pass
hashed weak_unguarded "$out/weak_unguarded" fail

# patched NAME: verification/ copied to $out/NAME with weak/NAME.patch applied.
patched() {
  rm -rf "$out/$1"; cp -r verification "$out/$1"
  echo "== $1: weak/$1.patch"
  patch -s -p1 -d "$out/$1" < "$here/weak/$1.patch" || { echo "   CONTROL BROKEN: patch failed"; bad=1; }
}

# Helpers weakened so the deletion laws still check, with their proofs re-done where needed.
# Each must fail at a meaning law; with that law's proof removed, only it stays open, and its
# refutation shows the law is false for the weakened helper.
declare -A target=([src_only]=L.wellformed_one_link [undirected]=L.link_of_one [same_zero]=L.same_refl
  [xor_node]=L.node_of_append [xor_link]=L.link_of_append [skip_self]=L.wellformed_one_link
  [at_most_one]=L.wellformed_append)
for m in src_only undirected same_zero xor_node xor_link skip_self at_most_one; do
  patched "$m"
  verdict "$m" fail "Location: ${target[$m]}"
  rm -rf "$out/$m-open"; cp -r "$out/$m" "$out/$m-open"
  sed -i "/^def ${target[$m]}(/,/^\$/d" "$out/$m-open/PROOF.bend"
  echo "== $m-open: proof of ${target[$m]} removed"
  verdict "$m-open" fail "1 TODO found"
  refute "$m" mutated "$out/$m/LAWS.bend"
  refute "$m" real verification/LAWS.bend
done

# Weakenings without re-done proofs: the verdict fails somewhere, and the refutation shows the
# named meaning law is false for the weakened helper.
for m in skip_third dst_only first_directed; do
  patched "$m"
  verdict "$m" fail "SOME PROOFS FAIL"
  refute "$m" mutated "$out/$m/LAWS.bend"
  refute "$m" real verification/LAWS.bend
done

echo "######## Comparison"
# control NAME EXPECT [ARGS]: runs the harness from $repo with $BEND and checks it fails printing EXPECT.
control() {
  echo "== $1"
  local result
  result=$(cd "$repo" && cargo run -q --locked --offline --example bend_parity -- ${3:-300} 2>&1; echo "exit=$?")
  # Keep the first three DISAGREE and MISSING lines; the summary line counts them all.
  expect "$1" fail "$(echo "$result" | awk '/^(DISAGREE|MISSING)/ { if (++n[$1] > 3) next } 1')" "$2"
}

# fake NAME BODY: a stand-in for bend, called as `bend RUNNER INPUT`.
fake() {
  printf '#!/bin/bash\n%s\n' "$2" > "$out/$1"
  chmod +x "$out/$1"
  export BEND="$out/$1"
}

repo=$root
# Each erase mutation runs only once its laws are dropped; then it must disagree with Rust.
for m in keep_incoming keep_outgoing drop_unrelated keep_node; do
  rm -rf "$out/compare-$m"; cp -r "$out/$m" "$out/compare-$m"
  sed -i '/^import .\/PROOF.bend as P$/d' "$out/compare-$m/deletion_parity.bend"
  sed -i '/^# A · Reference integrity/,$d' "$out/compare-$m/LAWS.bend"
  fake "$m.sh" "exec '$bend_path' '$out/compare-$m/deletion_parity.bend' \"\$2\""
  control "compare_$m" " disagree,"
done
# With the laws in place the checker refuses to run a mutated model.
fake law_breaks.sh "exec '$bend_path' '$out/keep_node/deletion_parity.bend' \"\$2\""
control law_breaks "SOME PROOFS FAIL"

export BEND="$out/no-such-bend"
control missing_bend "could not start"
fake exit3.sh 'echo boom >&2; exit 3'
control nonzero_exit "Bend failed (exit status: 3)"
fake bad_query.sh "sed '1s/^g0 [0-9]* /g0 X /' \"\$2\" > '$out/bad_query.txt'; exec '$bend_path' \"\$1\" '$out/bad_query.txt'"
control malformed_query "malformed query: g0 X "
fake garbage.sh 'echo garbage'
control malformed_output "malformed Bend output line"
fake extra.sh "'$bend_path' \"\$@\"; echo \"unasked-\$(basename \"\$2\") - -\""
control extra_answer "EXTRA unasked-batch-000.txt"
fake short.sh "'$bend_path' \"\$@\" | head -n 90"
control missing_answers "30 missing"
fake twice.sh "'$bend_path' \"\$@\" | sed 1p"
control duplicate_answer "answered g0 twice"
fake unstable.sh "f='$out/unstable.count'; n=\$(cat \"\$f\" 2>/dev/null || echo 0); echo \$((n+1)) > \"\$f\"; '$bend_path' \"\$@\" | sed \"1s/\$/\$((n%2))/\""
rm -f "$out/unstable.count"
control unstable_output "run 2 output differs from run 1" "300 2"

# Kernel Erase mutations, in a copy of the crate. One that drops unrelated self-links must disagree.
# One that keeps transitions into the erased node leaves a dangling transition.
unset BEND
repo="$out/crate"
rm -rf "$repo"; mkdir -p "$repo"
cp -r Cargo.toml Cargo.lock rust-toolchain.toml src examples fixtures verification "$repo"
export CARGO_TARGET_DIR="$out/target"
keep='let keep = t.from != id \&\& t.to != id;'
declare -A kernel=(
  [kernel_drops_self_links]="s/$keep/let keep = t.from != id \&\& t.to != id \&\& t.from != t.to;/"
  [kernel_keeps_incoming]="s/$keep/let keep = t.from != id;/"
)
declare -A caught=([kernel_drops_self_links]=" disagree," [kernel_keeps_incoming]="dangling transition")
for m in kernel_drops_self_links kernel_keeps_incoming; do
  cp src/dungeon.rs "$repo/src/dungeon.rs"
  sed -i "${kernel[$m]}" "$repo/src/dungeon.rs"
  echo "== $m: src/dungeon.rs mutation"
  diff -u src/dungeon.rs "$repo/src/dungeon.rs" | sed 's/^/   /'
  cmp -s src/dungeon.rs "$repo/src/dungeon.rs" && { echo "   CONTROL BROKEN: mutation changed nothing"; bad=1; }
  control "$m" "${caught[$m]}"
done
exit $bad
