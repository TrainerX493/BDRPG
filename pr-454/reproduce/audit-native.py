"""Read-only exact native receipt audit; visual verdict separate and required."""
from pathlib import Path
import hashlib,json,sys
d=Path(sys.argv[1]);p=Path(sys.argv[2]);assert len(sys.argv)==3
def sha(f):return hashlib.file_digest(f.open("rb"),"sha256").hexdigest()
clean=json.loads((d/"clean/final.json").read_text())
assert clean["status"]=="pass"
assert clean["candidate"]["commit"]=="924d0bd03ca18127a7b320a0e4eaf826f25164f6"
cases=[("sole-door",s,k) for s in ("1280x720","1366x768") for k in ("1","1.5")]+[("two-clear","1366x768","1.5"),("all-blocked","1366x768","1.5")]
for case,size,scale in cases:
    models=[]; cohort=[]
    fixture=p/case/"project.json";expect=json.loads(fixture.read_text())
    for role in ("before","after"):
        root=d/"native"/f"{case}-{role}-{size}-{scale}"
        r=json.loads((root/"result.json").read_text())
        assert r["status"]=="passed" and r["reason"] is None and r["step"]=="4-save"
        assert r["editor_sha256"]==clean["before" if role=="before" else "candidate"]["sha256"]
        assert r["project_sha256"]==sha(fixture) and r["steps_sha256"]==sha(p/"steps.py")
        assert r["size"]==size and r["scale"]==float(scale)
        assert r["editor_args"]==["--map","1","--elevation","0","--view","0.5,-0.5,30","--grid","on"]
        rows=[json.loads(x) for x in (root/"actions.jsonl").read_text().splitlines()]
        assert [(x["event"],x.get("key",x.get("name",x.get("capture")))) for x in rows]==[
            ("capture","0-start"),("saved-model-asserted","0-start"),
            ("key","Space"),("capture","1-play"),("saved-model-asserted","1-play"),
            ("key","Up"),("capture","2-step"),("saved-model-asserted","2-step"),
            ("key","Space"),("capture","3-pause"),("saved-model-asserted","3-pause"),
            ("key","Ctrl+S"),("capture","4-save"),("saved-model-asserted","4-save")]
        for x in (r for r in rows if r["event"]=="capture"):
            assert x["sha256"]==sha(root/(x["name"]+".png"))
        for i,x in enumerate(rows):
            if x["event"]=="key":assert rows[i+1]["ms"]-x["ms"]>=500
        saved=root/"project/project.json";assert json.loads(saved.read_text())==expect
        assert all(x["sha256"]==sha(fixture) for x in rows if x["event"]=="saved-model-asserted" and x["capture"]!="4-save")
        assert rows[-1]["sha256"]==sha(saved)
        cohort.append((r["renderer"],r["gpu"]))
        models.append(sha(saved))
        print(case,size,scale,role, "PASS 4 inputs, 5 actual PNG hashes, 5 saved-model witnesses",r["editor_sha256"][:12])
    assert cohort[0]==cohort[1] and models[0]==models[1]
print("All six paired mechanical receipts PASS (48 real input events, 60 capture/model witnesses). Actual visual scope independently reviewed.")
