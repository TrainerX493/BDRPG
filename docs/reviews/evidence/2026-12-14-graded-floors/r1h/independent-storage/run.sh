#!/usr/bin/env bash
set -euo pipefail
umask 077
proof=$(cd "$(dirname "$0")" && pwd)
mkdir -p .evidence
tmp=$(mktemp -d "$PWD/.evidence/r1h.XXXXXX")
echo "scratch: $tmp" >&2
export TMPDIR="$tmp" CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
test "$(git rev-parse HEAD)" = 93214a759533bf41c9a6a41634b189c5d354b4a8
git rev-parse HEAD HEAD^{tree}
test -z "$(git --no-optional-locks status --porcelain)"
git diff --check a553bb85db7043ac52cc24bfbee22d78d5fda7a0 HEAD
case "${1:-api}" in
stock)
  cargo test --locked --offline -p bdrpg --lib destination_version_tests
  cargo test --locked --offline -p bdrpg --test graded_floors --test graded_planes --test graded_contacts --test graded_seams --test marked_copy --test graded_project --test create_project --test bridge_route -- --test-threads 1
  cargo test --locked --offline -p editor-model --test session -- graded_copy_switches smooth_paint_default_ fractional_strokes_and_fill preview_at_an_exact --test-threads 1
  cargo test --locked --offline --manifest-path desktop/Cargo.toml -- dialogs::copy::tests:: workspace::tests::pending:: toolbar_alignment smooth_brush_ view_band_ paint_elevation_ preview::scene::tests:: plane_camera_ --test-threads 1
  ;;
api)
  cargo build --locked --offline -p editor-model --lib --message-format=json > "$tmp/build.json"
  python3 -I - "$tmp" "$proof" <<'PY'
import json,sys,pathlib,subprocess
tmp,proof=map(pathlib.Path,sys.argv[1:])
paths=[pathlib.Path(x) for line in (tmp/'build.json').read_text().splitlines() if (r:=json.loads(line)).get('reason')=='compiler-artifact' for x in r['filenames'] if x.endswith(('.rlib','.so'))]
args=['-Ldependency='+d for d in sorted({str(p.parent) for p in paths})]
for name in ['bdrpg','editor_model']:
    path,=[str(p) for p in paths if p.name.startswith('lib'+name) and p.suffix=='.rlib']
    args.extend(['--extern',name+'='+path])
subprocess.run(['rustc','--edition=2021','-Dwarnings','--crate-name=r1h_save_guard','-Clink-arg=-Wl,--wrap=fsync','-Clink-arg=-Wl,--wrap=read',*args,proof/'api.rs','-o',tmp/'api'],check=True)
PY
  "$tmp/api" "$tmp/fixtures"
  (cd "$tmp/fixtures" && sha256sum {left,right,clone,duplicate,sibling,v1,v2,lane,mixed,whole,whole-as,create-3}/project.json)
  ;;
ui)
  python3 -I "$proof/stage.py" "$tmp" "$proof"
  cargo test --target-dir "$PWD/desktop/target" --locked --offline --manifest-path "$tmp/desktop/Cargo.toml" -- r1h_saving:: --test-threads=1 --nocapture
  ;;
*) exit 2;;
esac
test -z "$(git --no-optional-locks status --porcelain)"
