#!/usr/bin/env bash
# Run from the repository root after `cargo build --release` in desktop/. Needs dbus-run-session and PyGObject.
set -euo pipefail
evidence=$(cd "$(dirname "$0")" && pwd)
picker=$PWD/desktop/src/folder_picker.rs
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

sed "s#^\#\[path = .*#\#[path = \"$work/picker.rs\"]#" "$evidence/portal-probe.rs" > "$work/probe.rs"
cp "$picker" "$work/picker.rs"
python3 "$evidence/build-probe.py" "$work/probe.rs" "$work/probe"
for mode in selected non-utf8 cancel method-cancel failed method-error no-interface no-reply nonlocal empty abandon; do
  timeout 15s dbus-run-session -- python3 "$evidence/fake-portal.py" "$mode" "$work/probe"
done
result=$(DBUS_SESSION_BUS_ADDRESS="unix:path=$work/nonexistent-bus" "$work/probe")
printf 'missing session bus: %s\n' "$result"
[[ $result == Err\(* ]]

# Each mutation must fail the probe: failure reported as Cancel, and Cancel reported as failure.
mutate() {
  python3 - "$picker" "$work/picker.rs" "$1" "$2" <<'PY'
import sys
source, target, old, new = sys.argv[1:]
text = open(source).read()
assert text.count(old) == 1, old
open(target, "w").write(text.replace(old, new))
PY
}
for mutation in failure cancel; do
  case $mutation in
    failure) mutate 'Err(error) => Err(failed(&error)),' 'Err(_) => Ok(None),'; mode=failed ;;
    cancel) mutate ') => Ok(None),' ') => Err("Injected cancellation error".into()),'; mode=cancel ;;
  esac
  python3 "$evidence/build-probe.py" "$work/probe.rs" "$work/probe"
  set +e
  output=$(timeout 15s dbus-run-session -- python3 "$evidence/fake-portal.py" "$mode" "$work/probe" 2>&1)
  status=$?
  set -e
  printf 'mutation %s (exit %s): %s\n' "$mutation" "$status" "$(grep AssertionError <<<"$output")"
  [[ $status == 1 && $output == *AssertionError* ]]
done
