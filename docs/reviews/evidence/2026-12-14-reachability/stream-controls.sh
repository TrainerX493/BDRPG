#!/usr/bin/env bash
# Negative controls for the exact-stream checks in tools/verify.sh. The script copies WORKTREE
# (without .git and target) into a private temporary directory and changes files only there,
# so WORKTREE is never written. For each control it applies one break to the copy's
# examples/reachability.rs, builds the example, and runs only the "reachability reports" step.
#   bash stream-controls.sh WORKTREE
# With WITHOUT_EXACT=1 the exact checks are skipped, to show what the merged-output checks miss.
# Each control prints "caught" (the step failed with an output mismatch) or "NOT CAUGHT" (the
# step passed). The script exits 2 without a verdict when a break can't be applied, the
# example doesn't build, the baseline C0 fails, or the step fails for another reason.
set -u
src=$(cd "$1" && pwd) || exit 2
tmp=$(mktemp -d) || exit 2
trap 'rm -rf "$tmp"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
tar -C "$src" --exclude=./.git --exclude=./target -cf - . | tar -C "$tmp" -xf - || exit 2
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$tmp/target}
f=examples/reachability.rs
before=$(sha256sum "$src/$f")
cd "$tmp" || exit 2
source <(python3 -I - tools/verify.sh <<'PY'
import sys
s = open(sys.argv[1]).read()
for name in ["run_example", "walk", "reachability", "reachability_exact",
             "edit_reachability_project", "reachability_reports"]:
    i = s.index(f"\n{name}() {{") + 1
    line = s[i:s.index("\n", i)]
    print(line if line.rstrip().endswith("}") else s[i:s.index("\n}\n", i) + 3])
PY
)
[[ ${WITHOUT_EXACT:-} ]] && reachability_exact() { return 0; }
fail() { echo "$1: ERROR: $2" >&2; exit 2; }
mutate() { python3 -I -c '
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,o; open(p,"w").write(s.replace(o,n))' "$f" "$1" "$2"; }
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
    elif grep -q '^reachability .*: exit [0-9]* (expected [0-9]*)$' "$log"; then
        echo "$name: caught"
    else
        fail "$name" "the step failed without an output mismatch: $(head -c 400 "$log")"
    fi
}
check C0-baseline 'fn main() -> ExitCode {' 'fn main() -> ExitCode {'
check S1-report-on-stderr 'print!("{report}");' 'eprint!("{report}");'
check S2-report-loses-final-newline 'print!("{report}");' 'print!("{}", report.trim_end());'
check S3-error-on-stdout 'eprintln!("{message}");' 'println!("{message}");'
check S4-error-loses-final-newline 'eprintln!("{message}");' 'eprint!("{message}");'
[[ $(sha256sum "$src/$f") == "$before" ]] && echo "WORKTREE unchanged" || fail WORKTREE "changed"
