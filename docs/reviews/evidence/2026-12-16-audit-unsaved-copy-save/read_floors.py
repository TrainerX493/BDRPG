# Print the floors of each project.json given, with its sha256.
import hashlib, json, sys
for path in sys.argv[1:]:
    data = open(path, "rb").read()
    doc = json.loads(data)
    for m in doc["maps"]:
        floors = m["records"]["floors"]
        print(f"{path}\n  sha256 {hashlib.sha256(data).hexdigest()}\n  map {m['id']} {m['name']!r} cardinal_version {m['cardinal_version']} "
              f"created_copy marker {'created_copy' in doc}\n  {len(floors)} floors: {json.dumps(floors)}")
