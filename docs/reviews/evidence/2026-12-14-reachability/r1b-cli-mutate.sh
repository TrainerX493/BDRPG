#!/usr/bin/env bash
# Apply one CLI mutation to examples/reachability.rs in the review worktree, run only the
# verify.sh "reachability reports" step, restore, and print whether the step caught it.
set -u
src=$1 fns=$2
cd "$src" || exit 1
source "$fns"
f=examples/reachability.rs
cp "$f" "$f.orig"
mutate() { python3 -I -c '
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,o; open(p,"w").write(s.replace(o,n))' "$f" "$1" "$2"; }
check() {
  name=$1; shift
  cp "$f.orig" "$f"; mutate "$@"
  if reachability_reports >/dev/null 2>&1; then echo "$name: NOT CAUGHT"; else echo "$name: caught"; fi
}
check C0-baseline "fn main() -> ExitCode {" "fn main() -> ExitCode {"
check C1-extra-args-accepted 'if args.next().is_some() {' 'if false && args.next().is_some() {'
check C2-error-exits-0 'ExitCode::FAILURE' 'ExitCode::SUCCESS'
check C3-missing-dir-message 'format!("{}: {e}", directory.display())' 'format!("{e}")'
check C4-nonnumeric-id-message '"Expected a numeric map ID"' '"Expected a map ID"'
check C5-unknown-command-to-cardinal '_ => return Err(USAGE.into()),' 'None => return Err(USAGE.into()), _ => cardinal::map(),'
check C6-no-start-message '"Map has no start"' '"Map has no Start"'
check C7-blocked-start-id 'map.start().map_or(0, |id| id.0)' '0'
check C8-missing-dir-arg-message '"Expected a project directory"' '"Expected a directory"'
cp "$f.orig" "$f"; rm "$f.orig"
git status --short
