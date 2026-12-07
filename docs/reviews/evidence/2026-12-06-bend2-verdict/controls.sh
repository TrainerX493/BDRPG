#!/bin/bash
# Negative controls for verification/PROOF.bend. Every mutant must exit non-zero and print the failure it targets.
# Usage: controls.sh <PROOF.bend> <PROOF.bendtt> <bendtt kernel> <scratch dir>
# bend and lean on PATH; line numbers refer to PROOF.bend. Exits 1 unless every control fails where it should.
set -u
src=$1; tt=$2; kernel=$3; out=$4
mkdir -p "$out"
bad=0
show() { diff "$1" "$2" | sed 's/^/   /'; }
clean() { sed 's/\x1b\[[0-9;]*m//g'; }

mutate() {
  name=$1; mode=$2; expr=$3; expect=$4
  f="$out/$name.bend"
  sed -E "$expr" "$src" > "$f"
  echo "== $name (bend $mode)"
  if cmp -s "$src" "$f"; then echo "   CONTROL BROKEN: mutation changed nothing"; bad=1; return; fi
  show "$src" "$f"
  result=$(bend "$f" "$mode" 2>&1 | clean; echo "exit=${PIPESTATUS[0]}")
  echo "$result" | sed '$!b; s/^/   /'
  case $result in
    *exit=0) echo "   CONTROL BROKEN: mutant passed"; bad=1 ;;
    *"$expect"*) ;;
    *) echo "   CONTROL BROKEN: failed without \"$expect\""; bad=1 ;;
  esac
}

# Each model mutation falsifies one law.
mutate L1_deleted_node_kept  --verdict '12s/False\{\}/was_present/'  'Location: deleted_node_absent'
mutate L2_kept_node_dropped  --verdict '14s/was_present/False{}/'      'Location: unrelated_node_preserved'
mutate L3_outgoing_kept      --verdict '19s/False\{\}/was_present/'  'Location: outgoing_absent'
mutate L4_incoming_kept      --verdict '21s/False\{\}/was_present/'  'Location: incoming_absent'
mutate L5_kept_link_dropped  --verdict '23s/was_present/False{}/'      'Location: unrelated_link_preserved'
# A placeholder proof and a law with no proof. Bend's TODO error names no location, so these can't detect a wrong line.
mutate hole_todo             --check-only '30s/\{==\}/?TODO/'            '1 TODO found'
mutate open_law              --verdict '29,31d'                        '1 TODO found'

# The Lean-built kernel alone must reject a falsified model in the translation.
k="$out/kernel_L1.bendtt"
sed '8s/λ{(): λx0 => (.False, ()); λ{}}/λ{(): λx0 => x0; λ{}}/' "$tt" > "$k"
echo "== kernel_L1 (bendtt kernel only)"
if cmp -s "$tt" "$k"; then echo "   CONTROL BROKEN: mutation changed nothing"; exit 1; fi
show "$tt" "$k"
result=$("$kernel" "$k" 2>&1; echo "exit=$?")
echo "$result" | sed '$!b; s/^/   /'
case $result in
  *exit=0) echo "   CONTROL BROKEN: kernel accepted"; bad=1 ;;
  *"In deleted__node__absent:"*) ;;
  *) echo "   CONTROL BROKEN: kernel failed elsewhere"; bad=1 ;;
esac
exit $bad
