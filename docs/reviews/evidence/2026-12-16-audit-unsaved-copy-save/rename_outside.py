# Rename map 1 in a project.json from outside the editor, keeping it valid JSON. Writes in place.
import json, sys
path = sys.argv[1]
doc = json.load(open(path))
doc["maps"][0]["name"] = "Changed on disk"
with open(path, "r+") as f:
    f.seek(0)
    f.write(json.dumps(doc, indent=2) + "\n")
    f.truncate()
