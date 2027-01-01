#!/usr/bin/env python3
"""Mechanical audit of actual receipts; visual independent verdict remains mandatory."""
import hashlib,json,sys
from pathlib import Path
from steps import actions,document_at,json_document,canonical,CLICKS,DRAGS,MOVES,KEYS,SAVES
def sha(p): return hashlib.file_digest(p.open("rb"),"sha256").hexdigest()
plan=Path(__file__).parent
root=Path(sys.argv[1]); clean=json.loads(Path(sys.argv[2]).read_text()); initial=json_document((plan/"fixture/project.json").read_bytes())
assert clean["status"]=="pass"
assert clean["refs"]=={"refs/heads/master":"59299367b39b1088c43d369907ebbbd2f2ea42f1",
                        "refs/pull/451/head":"155d00bd772cc7137f91adb44f6af9e2f8710ac8",
                        "refs/pull/451/merge":"f6cd7a92a9575c494e61c10716211f545bce633d"}
assert clean["candidate"]["commit"]=="f6cd7a92a9575c494e61c10716211f545bce633d"
assert clean["candidate"]["tree"]=="98a0cbd8f05f4e6a048cb8496b9db6c6f97d4f4b"
assert clean["before"]["commit"]=="59299367b39b1088c43d369907ebbbd2f2ea42f1"
fixture_sha=sha(plan/"fixture/project.json"); steps_sha=sha(plan/"steps.py")
cases={}
for size in ["1280x720","1366x768"]:
 for scale in ["1","1.5"]:
  for role in ["before","after"]:
   d=root/f"{role}-{size}-{scale}"
   if (role,size,scale)==("after","1280x720","1"):
    # Exact approved retry only; original partial remains separately sealed and uncredited.
    partial=d
    previous=json.loads((partial/"result.json").read_text())
    assert previous["status"]=="interrupted" and previous["step"]=="await undo"
    assert previous["editor_sha256"]==clean["candidate"]["sha256"]
    ack=json.loads((partial/"requests/012.ack").read_text())
    assert ack["capture"]=="012-save-removed" and not ack["terminal"]
    assert ack["latest_sha256"]==sha(partial/"012-save-removed.png")
    assert not (partial/"requests/013.json").exists()
    d=root.parent/"native-retry1"/"after-1280x720-1"
   result=json.loads((d/"result.json").read_text())
   expected_bin=clean["before" if role=="before" else "candidate"]["sha256"]
   assert result["status"]=="passed" and result["reason"] is None and result["editor_sha256"]==expected_bin
   assert result["size"]==size and float(result["scale"])==float(scale) and result["project_sha256"]==fixture_sha and result["steps_sha256"]==steps_sha
   assert result["editor_args"]==["--map","1","--elevation","0","--view","2,0.5,30","--grid","on"]
   stages,cut,representative=actions(role,size,scale)
   events=[json.loads(l) for l in (d/"actions.jsonl").read_text().splitlines()]
   model=[json.loads(l) for l in (d/"model-evidence.jsonl").read_text().splitlines()]
   packets=[(i,e) for i,e in enumerate(events) if e["event"]=="operator-packet"]
   assert len(packets)==len(stages)
   prefix=events[:packets[0][0]]
   prefix_capture=[e for e in prefix if e["event"]=="capture"]
   assert len(prefix_capture)==1 and prefix_capture[0]["name"]=="0-start" and prefix_capture[0]["sha256"]==sha(d/"0-start.png")
   assert not [e for e in prefix if e["event"] in ("key","click","drag","move","wheel")]
   traced_model=[e for e in events if e["event"]=="saved-model-asserted"]
   assert [(e["capture"],e["file_sha256"],e["canonical_sha256"]) for e in traced_model] == [(m["capture"],m["file_sha256"],m["canonical_sha256"]) for m in model]
   assert [r["action"] for r in model]==["start"]+stages
   latest="0-start"; expected=initial; last_hash=fixture_sha
   assert model[0]["action"]=="start" and model[0]["capture"]=="0-start" and model[0]["fixture_sha256"]==fixture_sha and model[0]["file_sha256"]==fixture_sha and model[0]["canonical_sha256"]==hashlib.sha256(canonical(initial)).hexdigest()
   for j,action in enumerate(stages,1):
    packet=d/"requests"/f"{j:03}.json"; ack=d/"requests"/f"{j:03}.ack"
    a=json.loads(packet.read_text()); b=json.loads(ack.read_text())
    idx,e=packets[j-1]
    assert a["sequence"]==b["sequence"]==e["sequence"]==j and a["action"]==b["action"]==e["action"]==action and a["source"]==e["source"]==latest
    assert a["source_sha256"]==sha(d/f"{latest}.png") and sha(packet)==e["packet_sha256"] and a["seen"]==e["seen"]
    actual=events[idx+1:packets[j][0] if j<len(packets) else len(events)]
    traced=[x for x in actual if x["event"] in ("key","click","drag","move","wheel")]
    expected_input=[]
    if action in DRAGS:
      x,y=a["point"]; x2,y2=a["end"]
      expected_input=[{"event":"drag","at":[x,y],"by":[x2-x,y2-y],"button":"left"}]
    elif action in CLICKS: expected_input=[{"event":"click","at":a["point"],"button":"left"}]
    elif action in MOVES: expected_input=[{"event":"move","at":a["point"]}]
    elif action in ("first-removal","second-removal"): expected_input=[{"event":"key","key":"Ctrl+X" if cut else "Delete"}]
    elif action=="type-high": expected_input=[{"event":"key","key":k} for k in ["Ctrl+A","0",".","3","0","Enter"]]
    elif action!="finish": expected_input=[{"event":"key","key":KEYS[action]}]
    if "neutral" in a: expected_input.append({"event":"move","at":a["neutral"]})
    assert [{k:v for k,v in x.items() if k!="ms"} for x in traced]==expected_input,(d,action,traced,expected_input)
    if action=="finish":
      assert b["terminal"] and b["capture"]==latest and not [x for x in actual if x["event"]=="capture"]
    else:
      assert not b["terminal"] and b["capture"]==f"{j:03}-{action}"
      captures=[x for x in actual if x["event"]=="capture"]
      assert len(captures)==1 and captures[0]["name"]==b["capture"] and captures[0]["sha256"]==b["latest_sha256"]
    latest=b["capture"]
    assert b["latest_sha256"]==sha(d/f"{latest}.png")
    if action in SAVES:
      expected=document_at(initial,action)
      snap=d/f"saved-{action}.json"
      assert canonical(json_document(snap.read_bytes()))==canonical(expected)
      last_hash=sha(snap)
    row=model[j]
    assert row["capture"]==latest and row["fixture_sha256"]==fixture_sha and row["file_sha256"]==last_hash
    assert row["canonical_sha256"]==row["expected_sha256"]==hashlib.sha256(canonical(expected)).hexdigest()
   assert sha(d/"project/project.json")==last_hash
   cases[(size,scale,role)]=(result["renderer"],result["gpu"],len(stages),len([a for a in stages if a in SAVES]))
   print(size,scale,role,len(stages),"actual packets/save witnesses",cases[(size,scale,role)][3],result["editor_sha256"][:12],flush=True)
  assert cases[(size,scale,"before")][:2]==cases[(size,scale,"after")][:2],"not a matched renderer/GPU pair"
print("All four matched native receipt pairs mechanically verified; actual visual verdict separate.")
