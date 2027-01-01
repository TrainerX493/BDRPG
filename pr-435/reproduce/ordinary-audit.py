#!/usr/bin/env python3
"""Mechanical read-only check of four completed #434 native pairs. Visual verdict remains independent."""
import argparse
import copy
import hashlib
import json
from pathlib import Path

SIZES = ("1280x720","1366x768")
SCALES = ("1","1.5")
COMMON = ["brush","outliner","center"]
AFTER = ["ramp-east","repeat-ramp","undo","redo","save-ramp","upper","keyboard-step","save-step"]
BLOCKED = ["map-list","open-blocked","blocked-outliner","blocked-center","blocked-ramp","save-blocked"]
CLICKS = {"outliner","center","ramp-east","repeat-ramp","upper","map-list","open-blocked","blocked-outliner","blocked-center","blocked-ramp"}
KEYS = {"brush":"Ctrl+Shift+D","undo":"Ctrl+Z","redo":"Ctrl+Y","save-ramp":"Ctrl+S",
        "save-step":"Ctrl+S","save-blocked":"Ctrl+S","tab":"Tab","shift-tab":"Shift+Tab"}
SAVES = {"save-ramp":(1,"ramp"), "save-step":(1,"step"), "save-blocked":(2,"ramp")}

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def model_sha(value):
    return hashlib.sha256(json.dumps(value,sort_keys=True,separators=(",",":"),allow_nan=False).encode()).hexdigest()

def rows(path):
    return [json.loads(line) for line in path.read_text().splitlines()]

def audit(root,role,size,scale,binary_sha,fixture,steps_sha):
    run=root/f"{role}-{size}-{scale}"
    fixture_sha=sha(fixture)
    result=json.loads((run/"result.json").read_text())
    assert result["status"]=="passed" and result["reason"] is None, (run.name,result)
    assert (result["editor_sha256"],result["project_sha256"],result["steps_sha256"])==(binary_sha,fixture_sha,steps_sha)
    assert result["size"]==size and result["scale"]==float(scale)
    events=rows(run/"actions.jsonl")
    model=rows(run/"model-evidence.jsonl")
    packets=[e for e in events if e["event"]=="operator-packet"]
    captures=[e for e in events if e["event"]=="capture"]
    shots={e["name"]:e["sha256"] for e in captures}
    assert len(shots)==len(captures) and "0-start" in shots
    for name,digest in shots.items():
        assert sha(run/f"{name}.png")==digest, (run.name,name)
    planned=COMMON+(AFTER if role=="after" else [])+(BLOCKED if role=="after" and size=="1280x720" and scale=="1.5" else [])+["finish"]
    assert [e["action"] for e in packets if e["action"] not in ("reveal","tab","shift-tab")]==planned
    assert [e["sequence"] for e in packets]==list(range(1,len(packets)+1))
    assert len(model)==len(packets)+1
    assert model[0]["action"]=="start" and model[0]["capture"]=="0-start"
    expected=json.loads(fixture.read_text())
    assert model[0]["file_sha256"]==fixture_sha and model[0]["canonical_sha256"]==model_sha(expected)
    disk=fixture_sha
    latest="0-start"
    positions=[i for i,e in enumerate(events) if e["event"]=="operator-packet"]+[len(events)]
    for n,(event,row,begin,end) in enumerate(zip(packets,model[1:],positions,positions[1:]),1):
        packet_path=run/"requests"/f"{n:03}.json"
        ack_path=run/"requests"/f"{n:03}.ack"
        packet=json.loads(packet_path.read_text())
        ack=json.loads(ack_path.read_text())
        assert sha(packet_path)==event["packet_sha256"]
        assert event["source"]==packet["source"]==latest and packet["source_sha256"]==shots[latest]
        action=packet["action"]
        assert action==row["action"]==event["action"]==ack["action"]
        assert (ack["sequence"],ack["capture"],ack["latest_sha256"])==(n,row["capture"],shots[row["capture"]])
        assert ack["terminal"]==(action=="finish")
        chunk=events[begin+1:end]
        clicks=[e for e in chunk if e["event"]=="click"]
        keys=[e["key"] for e in chunk if e["event"]=="key"]
        wheel=[e for e in chunk if e["event"]=="wheel"]
        assert len(clicks)==int(action in CLICKS)
        if clicks:
            assert clicks[0]["at"]==packet["point"] and clicks[0]["button"]=="left"
        assert len(wheel)==int(action=="reveal")
        if wheel:
            assert wheel[0]["at"]==packet["point"] and wheel[0]["steps"]==packet["wheel"]
        expected_key=(["Enter"] if action=="open-blocked" else
                      ["Space" if scale=="1" else "Enter"] if action=="keyboard-step" else
                      [KEYS[action]] if action in KEYS else [])
        assert keys==expected_key,(run.name,action,keys)
        if action=="keyboard-step":
            assert n>1 and packets[n-2]["action"] in ("tab","shift-tab")
            assert "focus: Step West to #10" in packet["seen"]
        if action!="finish":
            capture_event=[e for e in chunk if e["event"]=="capture"]
            assert len(capture_event)==1 and capture_event[0]["name"]==row["capture"]
            assert capture_event[0]["ms"]-event["ms"]>=500, "settled capture latency"
        if action in SAVES:
            mid,kind=SAVES[action]
            next(m["records"] for m in expected["maps"] if m["id"]==mid)["finishes"]=[[10,20,"step"],[10,30,kind]]
            saved=run/f"saved-{action}.json"
            disk=row["file_sha256"]
            assert sha(saved)==disk and model_sha(json.loads(saved.read_text()))==model_sha(expected)
        else:
            assert row["file_sha256"]==disk,"unexpected intervening disk change"
        assert row["canonical_sha256"]==row["expected_sha256"]==model_sha(expected)
        assert row["fixture_sha256"]==fixture_sha
        latest=row["capture"]
    assert sha(run/"project/project.json")==disk
    assert model_sha(json.loads((run/"project/project.json").read_text()))==model_sha(expected)
    first=next(r["capture"] for r in model if r["action"]=="center")
    return result,dict(run=run.name,captures=len(captures),packets=len(packets),
                       center_capture=first,final_sha256=disk,
                       final_model_sha256=model_sha(expected),gpu=result.get("gpu"))

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("runs",type=Path)
    p.add_argument("base_binary_sha256")
    p.add_argument("candidate_binary_sha256")
    a=p.parse_args()
    here=Path(__file__).resolve().parent
    fixture=here/"fixture/project.json"
    summaries=[]
    for size in SIZES:
        for scale in SCALES:
            b,bs=audit(a.runs,"before",size,scale,a.base_binary_sha256,fixture,sha(here/"steps.py"))
            c,cs=audit(a.runs,"after",size,scale,a.candidate_binary_sha256,fixture,sha(here/"steps.py"))
            for k in ("size","scale","project_sha256","renderer","gpu","editor_args","steps_sha256"):
                assert b.get(k)==c.get(k),(size,scale,k,b.get(k),c.get(k))
            summaries+=[bs,cs]
    print(json.dumps({"result":"mechanical receipts pass; visual verdict still required",
                      "runs":summaries},indent=2))
if __name__=="__main__":
    main()
