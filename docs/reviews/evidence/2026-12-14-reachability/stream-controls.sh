#!/usr/bin/env bash
# Negative controls for the exact-stream checks in tools/verify.sh. The script copies only the
# required sources from WORKTREE and builds in a private temporary directory,
# so WORKTREE is never written. For each control it applies one break to the copy's
# examples/reachability.rs, builds the example, and runs only the "reachability reports" step.
#   bash stream-controls.sh WORKTREE
# With WITHOUT_EXACT=1 the exact checks are skipped, to show what the merged-output checks miss.
# Each control prints "caught" (the step failed with an output mismatch) or "NOT CAUGHT" (the
# step passed). The script exits 2 without a verdict when a break can't be applied, the
# example doesn't build, the baseline C0 fails, or the step fails for another reason.
set -u
unset CDPATH
src=$(cd -- "$1" && pwd -P) || exit 2
tmp=$(mktemp -d) || exit 2
tmp=$(cd -- "$tmp" && pwd -P) || exit 2
trap 'rm -rf -- "$tmp"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cp -R -- "$src"/{Cargo.toml,Cargo.lock,rust-toolchain.toml,crates,src,fixtures} "$tmp/" || exit 2
mkdir "$tmp/examples" || exit 2
cp -- "$src/examples/walk.rs" "$tmp/examples/" || exit 2
export CARGO_TARGET_DIR="$tmp/target"
f=examples/reachability.rs
before=$(sha256sum "$src/$f") || exit 2
cd "$tmp" || exit 2
python3 -I - "$src/tools/verify.sh" >functions <<'PY' || exit 2
import sys
s = open(sys.argv[1]).read()
for name in ["run_example", "walk", "reachability", "reachability_exact",
             "edit_reachability_project", "reachability_reports"]:
    i = s.index(f"\n{name}() {{") + 1
    line = s[i:s.index("\n", i)]
    print(line if line.rstrip().endswith("}") else s[i:s.index("\n}\n", i) + 3])
PY
source ./functions || exit 2
without=${WITHOUT_EXACT:-0}
[[ $without == 0 || $without == 1 ]] || exit 2
[[ $without == 1 ]] && reachability_exact() { return 0; }
fail() { echo "$1: ERROR: $2" >&2; exit 2; }
mutate() { python3 -I -c '
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,o; open(p,"w").write(s.replace(o,n))' "$f" "$1" "$2"; }
# The exact check prints the command and status, then runs diff expected actual.
# A Cargo failure (even exit 1 for bogus) is not the changed program's output.
expected_mismatch() {
    local header actual
    case $1 in
        S1-*|S2-*) header="reachability cardinal: exit 0 (expected 0)"
                   actual="> No way back: none" ;;
        S3-*|S4-*) header="reachability bogus: exit 1 (expected 1)"
                   actual="> Usage: reachability project DIR MAP_ID | reachability <cardinal|archive>" ;;
        *) return 1 ;;
    esac
    [[ $without == 0 ]] && grep -Fxq "$header" "$2" && grep -Fxq "$actual" "$2"
}
check() {
    local name=$1 log=$tmp/log status=0
    shift
    cp "$src/$f" "$f" && mutate "$@" || fail "$name" "the break could not be applied"
    RUSTFLAGS="-D warnings" cargo build -q --locked --offline --example reachability >"$log" 2>&1 ||
        fail "$name" "the example did not build: $(head -c 400 "$log")"
    reachability_reports >"$log" 2>&1 || status=$?
    if [[ $status == 0 ]]; then
        [[ $name == C0-* ]] && echo "$name: NOT CAUGHT (expected)" || echo "$name: NOT CAUGHT"
    elif [[ $name == C0-* ]]; then
        fail "$name" "the baseline failed: $(head -c 400 "$log")"
    elif expected_mismatch "$name" "$log"; then
        echo "$name: caught"
    else
        fail "$name" "the step failed for another reason: $(head -c 400 "$log")"
    fi
}
check C0-baseline 'fn main() -> ExitCode {' 'fn main() -> ExitCode {'
check S1-report-on-stderr 'print!("{report}");' 'eprint!("{report}");'
check S2-report-loses-final-newline 'print!("{report}");' 'print!("{}", report.trim_end());'
check S3-error-on-stdout 'eprintln!("{message}");' 'println!("{message}");'
check S4-error-loses-final-newline 'eprintln!("{message}");' 'eprint!("{message}");'
[[ $(sha256sum "$src/$f") == "$before" ]] && echo "WORKTREE unchanged" || fail WORKTREE "changed"
