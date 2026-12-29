import hashlib,json
from pathlib import Path
root=Path(__file__).resolve().parents[1]
records={}
for f in sorted(root.glob("*/result.json")):
    result=json.loads(f.read_text())
    folder=f.parent
    records[folder.name]=result
print({k:v["status"] for k,v in records.items() if v["status"]!="passed"})
for k in ("1280x720-s1","1280x720-s1.5","1366x768-s1","1366x768-s1.5"):
    a,b=[root/(("r3" if k=="1280x720-s1" else "r4")+"-"+role+"-"+k) for role in ("base","trial")]
    for name in ("initial","sentinel","after-menu","after-paste","undo-sentinel","redo-sentinel","final"):
        assert (a/f"model-{name}.json").read_bytes()==(b/f"model-{name}.json").read_bytes(),(k,name)
    for folder in (a,b):
        assert records[folder.name]["status"]=="passed"
    print(k,"all seven shared model snapshots match byte for byte")
with (root/"native-results.json").open("x") as f:json.dump(records,f,indent=2)
files=[p for p in sorted(root.rglob("*")) if p.is_file() and (p.parts[len(root.parts)]=="native" or p.parts[len(root.parts)] in records or p.name=="native-results.json") and "__pycache__" not in p.parts]
with (root/"native-SHA256SUMS").open("x") as f:
    for p in files:
        print(hashlib.sha256(p.read_bytes()).hexdigest(),str(p.relative_to(root)),sep="  ",file=f)
print(len(files),"evidence files")
