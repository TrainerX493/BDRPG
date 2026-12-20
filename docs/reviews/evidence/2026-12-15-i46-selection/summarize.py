#!/usr/bin/env python3
"""Compare the saved project with the fixture: counts, new floor IDs and cells, new boundaries."""
import json, sys
base, after = (json.load(open(p))['maps'][0] for p in sys.argv[1:3])
for label, m in (("fixture", base), ("saved", after)):
    r = m['records']
    print(label, {k: len(v) for k, v in r.items() if isinstance(v, list)}, m.get('spatial', {}).get('allocations'))
old = {i for i, _ in base['records']['floors']}
new = [(i, c) for i, c in after['records']['floors'] if i not in old]
print("new floor ids", [i for i, _ in new])
print("cells", sorted((c['x'], c['z'], c['level']) for _, c in new))
ob = json.dumps(base['records'].get('boundaries'))
print("boundaries fixture -> saved", len(base['records'].get('boundaries', [])), len(after['records'].get('boundaries', [])))
