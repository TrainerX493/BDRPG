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

# A constant wellformed makes law A vacuous. The A proof becomes {==}; only dangling_link notices.
weak='/^def wellformed/,/^$/c\def wellformed(g: Graph) -> Bool:\n  True{}\n'
vacuous='/^def L.reference_integrity/,/^$/c\def L.reference_integrity(g, x, ok):\n  {==}\n'
copy weak_wellformed LAWS.bend "$weak"
sed -E -i "$vacuous" "$out/weak_wellformed/PROOF.bend"
verdict weak_wellformed fail "Location: dangling_link"
# With that sanity lemma deleted too, everything checks: only review catches this.
rm -rf "$out/weak_unguarded"; cp -r "$out/weak_wellformed" "$out/weak_unguarded"
sed -E -i '/^law dangling_link/,$d' "$out/weak_unguarded/PROOF.bend"
echo "== weak_unguarded: weak_wellformed without dangling_link (expected to pass)"
verdict weak_unguarded pass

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

# The kernel's Erase keeps transitions into the erased node, in a copy of the crate.
unset BEND
repo="$out/crate"
rm -rf "$repo"; mkdir -p "$repo"
cp -r Cargo.toml Cargo.lock rust-toolchain.toml src examples fixtures verification "$repo"
export CARGO_TARGET_DIR="$out/target"
sed -i 's/let keep = t.from != id \&\& t.to != id;/let keep = t.from != id;/' "$repo/src/dungeon.rs"
echo "== kernel_keeps_incoming: src/dungeon.rs mutation"
diff -u src/dungeon.rs "$repo/src/dungeon.rs" | sed 's/^/   /'
cmp -s src/dungeon.rs "$repo/src/dungeon.rs" && { echo "   CONTROL BROKEN: mutation changed nothing"; bad=1; }
control kernel_keeps_incoming " disagree,"
exit $bad
