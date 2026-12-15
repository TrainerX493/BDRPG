#!/usr/bin/env bash
set -euo pipefail
umask 077
proof=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "$PWD/.evidence/guard-run.XXXXXX")
echo "private run: $work" >&2
export TMPDIR="$work" CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
git rev-parse HEAD HEAD^{tree}
git diff --check a553bb85db7043ac52cc24bfbee22d78d5fda7a0 HEAD
test -z "$(git status --porcelain)"
cargo build --locked --offline -p editor-model --lib --message-format=json >"$work/artifacts.json"
python3 - "$work" "$proof" <<'PY'
import json, pathlib, subprocess, sys
work, proof=map(pathlib.Path,sys.argv[1:])
paths=[pathlib.Path(x) for l in (work/'artifacts.json').read_text().splitlines() if (r:=json.loads(l)).get('reason')=='compiler-artifact' for x in r['filenames'] if x.endswith(('.rlib','.so'))]
flags=['-Ldependency='+d for d in sorted({str(x.parent) for x in paths})]
for name in ('bdrpg','editor_model'):
    item,=[str(x) for x in paths if x.name.startswith('lib'+name) and x.suffix=='.rlib']
    flags.extend(['--extern',name+'='+item])
subprocess.run(['rustc','--edition=2021','--crate-name=graded_copy_guard_review','-Dwarnings','-Clink-arg=-Wl,--wrap=fsync',*flags,proof/'check.rs','-o',work/'guard'],check=True)
PY
"$work/guard" "$work/fixtures"
(cd "$work/fixtures" && sha256sum {v1,plain,mixed-in,mixed-out,lane,whole,other,a0,z0,during,sync-3}/project.json)
test -z "$(git status --porcelain)"
