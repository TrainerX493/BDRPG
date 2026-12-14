#!/usr/bin/env bash
# Negative controls for the exact-stream checks in tools/verify.sh: apply one break to the
# example's output in WORKTREE, run only the "reachability reports" step, restore, and say
# whether the step caught it. C0 changes nothing and must pass.
#   bash stream-controls.sh WORKTREE
# With WITHOUT_EXACT=1 the exact checks are skipped, to show what the merged-output checks miss.
set -u
cd "$1" || exit 1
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
f=examples/reachability.rs
cp "$f" "$f.orig"
mutate() { python3 -I -c '
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,o; open(p,"w").write(s.replace(o,n))' "$f" "$1" "$2"; }
check() {
    name=$1; shift
    cp "$f.orig" "$f"; mutate "$@"
    if reachability_reports >/dev/null 2>&1; then echo "$name: NOT CAUGHT"; else echo "$name: caught"; fi
}
check C0-baseline 'fn main() -> ExitCode {' 'fn main() -> ExitCode {'
check S1-report-on-stderr 'print!("{report}");' 'eprint!("{report}");'
check S2-report-loses-final-newline 'print!("{report}");' 'print!("{}", report.trim_end());'
check S3-error-on-stdout 'eprintln!("{message}");' 'println!("{message}");'
check S4-error-loses-final-newline 'eprintln!("{message}");' 'eprint!("{message}");'
cp "$f.orig" "$f"; rm "$f.orig"
git status --short
