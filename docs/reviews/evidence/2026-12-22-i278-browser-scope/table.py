"""Turn `browser-scope.py report --json` rows into runs.tsv, with 12-digit hashes.

Usage: python3 -IB table.py ROWS_JSONL > runs.tsv
"""
import json
from pathlib import Path
import sys

COLUMNS = ("id", "event", "branch", "started_at", "sha", "tree", "base", "queue", "total", "npm", "install", "tests",
           "attempt", "setup_failures", "conclusion", "browser", "source", "prediction", "reason")
print(*COLUMNS, sep="\t")
for line in Path(sys.argv[1]).read_text().splitlines():
    row = json.loads(line)
    print(*("" if row[c] is None else row[c][:12] if c in ("sha", "tree", "base") else row[c] for c in COLUMNS),
          sep="\t")
