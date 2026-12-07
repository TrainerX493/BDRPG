#!/bin/bash
# Negative controls for examples/bend_parity.rs. Each control must make the harness exit non-zero and print what it targets.
# Usage, from the repository root: controls.sh <scratch dir>
# bend and cargo on PATH. Line numbers refer to verification/PROOF.bend. Exits 1 unless every control fails where it should.
set -u
out=$(realpath -m "$1")
root=$PWD
mkdir -p "$out"
bad=0
bend_path=$(command -v bend) || { echo "bend is not on PATH"; exit 1; }

# control NAME EXPECT [RUNS]: runs the harness from $repo with $BEND and checks it fails printing EXPECT.
control() {
  name=$1; expect=$2
  echo "== $name"
  result=$(cd "$repo" && cargo run -q --locked --offline --example bend_parity -- ${3:-} 2>&1; echo "exit=$?")
  echo "$result" | sed 's/^/   /'
  case $result in
    *exit=0) echo "   CONTROL BROKEN: harness passed"; bad=1 ;;
    *"$expect"*) ;;
    *) echo "   CONTROL BROKEN: failed without \"$expect\""; bad=1 ;;
  esac
}

# fake NAME BODY: a stand-in for bend, called as `bend RUNNER INPUT`.
fake() {
  printf '#!/bin/bash\n%s\n' "$2" > "$out/$1"
  chmod +x "$out/$1"
  export BEND="$out/$1"
}

# model NAME SED: a mutated copy of verification/, run by the real bend.
model() {
  rm -rf "$out/$1"; cp -r verification "$out/$1"
  sed -E -i "$2" "$out/$1/PROOF.bend"
  echo "== $1: PROOF.bend mutation"
  diff -u verification/PROOF.bend "$out/$1/PROOF.bend" | sed 's/^/   /'
  fake "$1.sh" "exec '$bend_path' '$out/$1/deletion_parity.bend' \"\$2\""
}

repo=$root
export BEND="$out/no-such-bend"
control missing_bend "could not start"
fake exit3.sh 'echo boom >&2; exit 3'
control nonzero_exit "Bend failed (exit status: 3)"
fake bad_query.sh "sed '1s/ D / X /' \"\$2\" > '$out/bad_query.txt'; exec '$bend_path' \"\$1\" '$out/bad_query.txt'"
control malformed_query "malformed query: e7-f7-t7-l0/node7 node X 1"
fake garbage.sh 'echo garbage'
control malformed_output "malformed Bend output line"
fake extra.sh "'$bend_path' \"\$@\"; echo 'unasked 1'"
control extra_answer "EXTRA unasked"
fake short.sh "'$bend_path' \"\$@\" | head -n 200"
control missing_answers "16 missing"
fake twice.sh "'$bend_path' \"\$@\" | sed 1p"
control duplicate_answer "answered e7-f7-t7-l0/node7 twice"
fake unstable.sh "f='$out/unstable.count'; n=\$(cat \"\$f\" 2>/dev/null || echo 0); echo \$((n+1)) > \"\$f\"; '$bend_path' \"\$@\" | sed \"1s/ 0\$/ \$((n%2))/\""
rm -f "$out/unstable.count"
control unstable_output "run 2 output differs from run 1" 2

# The incoming link survives deletion of its target. With its law in place the checker refuses to run;
# without it the model runs and the comparison must report the six linked cases into the erased node.
model law_breaks '21s/False\{\}/was_present/'
control law_breaks "SOME PROOFS FAIL"
model model_disagrees '21s/False\{\}/was_present/; 52,63d'
control model_disagrees "6 disagree"

# A mapping that keeps the erased ID as Kept, and a fixture with a duplicated case, in a copy of the crate.
unset BEND
repo="$out/crate"
rm -rf "$repo"; mkdir -p "$repo"
cp -r Cargo.toml Cargo.lock rust-toolchain.toml src examples fixtures verification "$repo"
export CARGO_TARGET_DIR="$out/target"
sed -i 's/        "D".into()/        format!("K{}", id.0)/' "$repo/examples/bend_parity.rs"
echo "== mapping_keeps_erased: bend_parity.rs mutation"
diff -u examples/bend_parity.rs "$repo/examples/bend_parity.rs" | sed 's/^/   /'
control mapping_keeps_erased "disagree"
cp examples/bend_parity.rs "$repo/examples/"
sed -i '$p' "$repo/verification/deletion-cases.txt"
control duplicate_case "expected 54 distinct keyed cases"
printf '# nothing\n' > "$repo/verification/deletion-cases.txt"
control empty_fixture "the fixture lists no nodes"
exit $bad
