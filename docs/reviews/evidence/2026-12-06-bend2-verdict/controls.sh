#!/bin/bash
# Negative controls for verification/PROOF.bend. Every mutant must print SOME PROOFS FAIL and exit 1.
# Usage: controls.sh <PROOF.bend> <PROOF.bendtt> <scratch dir>   (bend and lean on PATH; line numbers refer to PROOF.bend)
set -u
src=$1; tt=$2; out=$3
mkdir -p "$out"
kernel=$(ls "$HOME"/.bend/bendtt/*/bendtt | head -1)
show() { diff "$1" "$2" | sed 's/^/   /'; }
clean() { sed 's/\x1b\[[0-9;]*m//g'; }

mutate() {
  name=$1; mode=$2; expr=$3
  f="$out/$name.bend"
  sed -E "$expr" "$src" > "$f"
  echo "== $name (bend $mode)"
  show "$src" "$f"
  bend "$f" "$mode" 2>&1 | clean
  echo "   exit=${PIPESTATUS[0]}"
}

# Each model mutation falsifies one law.
mutate L1_focus_node_kept    --verdict '12s/False\{\}/was_present/'
mutate L2_other_node_dropped --verdict '14s/was_present/False{}/'
mutate L3_outgoing_kept      --verdict '19s/False\{\}/was_present/'
mutate L4_incoming_kept      --verdict '21s/False\{\}/was_present/'
mutate L5_other_link_dropped --verdict '23s/was_present/False{}/'
# A placeholder proof and a law with no proof.
mutate hole_todo             --check-only '30s/\{==\}/?TODO/'
mutate open_law              --verdict '29,31d'

# The Lean-built kernel alone must reject a falsified model in the translation.
k="$out/kernel_L1.bendtt"
sed '8s/λ{(): λx0 => (.False, ()); λ{}}/λ{(): λx0 => x0; λ{}}/' "$tt" > "$k"
echo "== kernel_L1 (bendtt kernel only)"
show "$tt" "$k"
"$kernel" "$k"
echo "   exit=$?"
