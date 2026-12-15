#!/usr/bin/env bash
set -euo pipefail
umask 077
proof=$(cd "$(dirname "$0")" && pwd)
mkdir -p .evidence
work=$(mktemp -d "$PWD/.evidence/pairs.XXXXXX")
echo "raw scratch: $work" >&2
export TMPDIR="$work"
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
git rev-parse HEAD HEAD^{tree}
cargo build --locked --offline -p bdrpg --lib --message-format=json > "$work/artifacts.json"
python3 - "$work" "$proof" <<'PY'
import json, pathlib, subprocess, sys
work, proof = map(pathlib.Path, sys.argv[1:])
files = [x for l in (work / 'artifacts.json').read_text().splitlines() if (r:=json.loads(l)).get('reason')=='compiler-artifact' for x in r['filenames'] if x.endswith(('.rlib', '.so'))]
lib, = [x for x in files if pathlib.Path(x).name.startswith('libbdrpg') and x.endswith('.rlib')]
flags = ['-Ldependency='+p for p in sorted({str(pathlib.Path(x).parent) for x in files})]
subprocess.run(['rustc', '--edition=2021', '-Dwarnings','--crate-name=review_graded_pairing', *flags, '--extern', 'bdrpg='+lib, proof / 'pair.rs', '-o', work / 'pair'], check=True)
PY
"$work/pair" "$work/synthetic"
(cd "$work/synthetic" && sha256sum {A,B}/project.json)
