#!/usr/bin/env bash
set -euo pipefail
portable=$(mktemp -d .evidence/marked-fault-run.XXXXXX)
cargo test --locked --offline -p bdrpg --test marked_copy --no-run --message-format=json > "$portable/artifacts.json"
artifacts=$(python3 - "$portable/artifacts.json" <<'PY'
from pathlib import Path
import json, sys
rows = [json.loads(line) for line in Path(sys.argv[1]).read_text().splitlines()]
names = [f for row in rows if row.get("reason") == "compiler-artifact" and row["target"]["name"] == "bdrpg" for f in row["filenames"] if f.endswith(".rlib")]
assert len(names) == 1, names
print(names[0])
libraries = {str(Path(f).parent) for row in rows if row.get("reason") == "compiler-artifact" for f in row["filenames"] if f.endswith((".rlib", ".so"))}
print("\n".join(sorted(libraries)))
PY
)
mapfile -t paths <<< "$artifacts"
depflags=()
for path in "${paths[@]:1}"; do depflags+=(-L "dependency=$path"); done
rustc --edition=2021 --extern "bdrpg=${paths[0]}" "${depflags[@]}" \
    -C link-arg=-Wl,--wrap=fsync -C link-arg=-Wl,--wrap=write \
    -C link-arg=-Wl,--wrap=renameat .evidence/copy-faults.rs -o "$portable/probe"
"$portable/probe" "$portable/scratch"
