"""#447 actual private Sway removal/clipboard stages and exact saved records."""
import copy, hashlib, json, re, time
from pathlib import Path

def sha(data): return hashlib.sha256(data).hexdigest()
def json_document(data):
    def unique(pairs):
        result={}
        for k,v in pairs:
            assert k not in result, f"duplicate JSON field {k}"
            result[k]=v
        return result
    return json.loads(data,object_pairs_hook=unique)
def canonical(value): return json.dumps(value,sort_keys=True,separators=(",",":"),allow_nan=False).encode()
def atomic_json(path,value):
    pending=path.with_suffix(path.suffix+".partial")
    pending.write_text(json.dumps(value,indent=2)+"\n")
    pending.replace(path)

# Explicit complete action lists, no packet-index reinterpretation.
def actions(role,size,scale):
    cut=scale=="1.5"
    representative=size=="1280x720" and scale=="1.5"
    stages=["select-tool","floors-only","select-one","copy","status-copy"]
    if representative: stages+=["edit-menu","turn-copy"]
    stages+=["first-removal"]
    if role=="after":
        stages+=["cancel"]
        if representative: stages+=["start-paste-check","move-paste-check","cancel-paste-check"]
        stages+=["save-cancel","second-removal","accept"]
    stages+=["status-removal","save-removed","undo","save-undo","redo","save-redo"]
    if representative:
        stages+=["range","focus-high","type-high","select-two","cut-internal","save-internal","paste-internal","move-paste","place-paste","end-paste","save-paste"]
    return stages+["finish"], cut, representative

CLICKS={"floors-only","edit-menu","turn-copy","cancel","accept","range","focus-high","place-paste"}
DRAGS={"select-one","select-two"}
MOVES={"status-copy","status-removal","move-paste-check","move-paste"}
SAVES={"save-cancel","save-removed","save-undo","save-redo","save-internal","save-paste"}
KEYS={"select-tool":"Ctrl+M","copy":"Ctrl+C","start-paste-check":"Ctrl+V",
      "cancel-paste-check":"Escape","undo":"Ctrl+Z","redo":"Ctrl+Y","cut-internal":"Ctrl+X",
      "paste-internal":"Ctrl+V","end-paste":"Escape",**{s:"Ctrl+S" for s in SAVES}}
def document_at(original,stage):
    result=copy.deepcopy(original)
    r=result["maps"][0]["records"]
    if stage in {"save-removed","save-redo","save-internal","save-paste"}:
        r["floors"]=[row for row in r["floors"] if row[0]!=1]
        r["finishes"]=[[5,6,"ramp"]]
    if stage in {"save-internal","save-paste"}:
        r["floors"]=[row for row in r["floors"] if row[0] not in (5,6)]
        del r["finishes"]
    if stage=="save-paste":
        r["floors"].extend([[7,{"x":3,"z":0,"level_tenths":0}],[8,{"x":4,"z":0,"level_tenths":30}]])
        r["finishes"]=[[7,8,"ramp"]]
        r["allocations"]["nodes"]=8
    assert stage in SAVES
    return result

def run(c):
    match=re.fullmatch(r"(before|after)-(1280x720|1366x768)-(1|1\.5)",c.out.name)
    assert match
    role,size,scale=match.groups()
    assert size==c.options.size and float(scale)==c.options.scale
    stages,cut,representative=actions(role,size,scale)
    assert len(stages)==len(set(stages))
    fixture=c.options.project/"project.json"; destination=c.project/"project.json"
    initial=fixture.read_bytes()
    original=json_document(initial)
    assert destination.read_bytes()==initial
    r=original["maps"][0]["records"]
    assert r["finishes"]==[[1,2,"step"],[1,3,"step"],[1,4,"ramp"],[5,6,"ramp"]]
    assert r["allocations"]["nodes"]==6 and r["start"] is None and not r["exterior_walls"]
    expected=original; initial_sha=sha(initial); last_bytes=initial; latest="0-start"
    requests=c.out/"requests"; requests.mkdir()
    evidence=c.out/"model-evidence.jsonl"

    def record_model(action,captured):
        nonlocal expected,last_bytes
        assert sha(fixture.read_bytes())==initial_sha, "original fixture changed"
        data=destination.read_bytes()
        if action not in SAVES: assert data==last_bytes, f"{action}: unauthorized disk write"
        else: expected=document_at(original,action)
        actual=json_document(data)
        assert canonical(actual)==canonical(expected), f"{action}: expected {sha(canonical(expected))}, actual {sha(canonical(actual))}"
        if action in SAVES:
            with (c.out/f"saved-{action}.json").open("xb") as receipt: receipt.write(data)
        last_bytes=data
        rr=actual["maps"][0]["records"]
        row={"action":action,"capture":captured,"file_sha256":sha(data),"fixture_sha256":initial_sha,
             "canonical_sha256":sha(canonical(actual)),"expected_sha256":sha(canonical(expected)),
             "floors":rr["floors"],"finishes":rr.get("finishes",[]),"allocations":rr["allocations"]}
        with evidence.open("a") as f: f.write(json.dumps(row,sort_keys=True)+"\n")
        c.record("saved-model-asserted",capture=captured,file_sha256=row["file_sha256"],canonical_sha256=row["canonical_sha256"])

    def point(value):
        assert isinstance(value,list) and len(value)==2 and all(type(v) is int for v in value)
        x,y=value
        assert 0<=x<c.size[0] and 0<=y<c.size[1]
        return x,y
    record_model("start",latest)
    for sequence,action in enumerate(stages,1):
        state=dict(sequence=sequence,expected=action,auxiliary=[],latest=latest,
                   latest_sha256=sha((c.out/f"{latest}.png").read_bytes()),role=role,cut=cut,representative=representative)
        atomic_json(c.out/"stage.json",state)
        path=requests/f"{sequence:03}.json"
        c.step(f"await {action}")
        c.until(path.is_file,180,f"operator command {sequence} ({action})")
        packet=json_document(path.read_bytes())
        required={"sequence","source","source_sha256","action","seen"}
        assert required<=packet.keys()<=required|{"point","end","neutral"}
        assert packet["sequence"]==sequence and packet["source"]==latest and packet["source_sha256"]==state["latest_sha256"] and packet["action"]==action
        seen=packet["seen"]; assert isinstance(seen,str) and 1<=len(seen)<=300
        needs_point=action in CLICKS|DRAGS|MOVES
        assert ("point" in packet)==needs_point and ("end" in packet)==(action in DRAGS)
        location=point(packet["point"]) if needs_point else None
        neutral=point(packet["neutral"]) if "neutral" in packet else None
        c.record("operator-packet",sequence=sequence,action=action,source=latest,seen=seen,packet_sha256=sha(path.read_bytes()))
        if action=="finish":
            assert neutral is None
            record_model(action,latest)
            atomic_json(requests/f"{sequence:03}.ack",dict(sequence=sequence,capture=latest,action=action,latest_sha256=state["latest_sha256"],terminal=True))
            return
        c.step(action)
        if action in DRAGS:
            end=point(packet["end"]); dx,dy=end[0]-location[0],end[1]-location[1]
            assert abs(dx)+abs(dy)>=8
            c.drag(*location,dx,dy)
        elif action in CLICKS:
            c.click(*location)
        elif action in MOVES:
            c.move(*location)
            if action.startswith("status-"): time.sleep(.8)
        elif action in {"first-removal","second-removal"}:
            c.key("Ctrl+X" if cut else "Delete")
        elif action=="type-high":
            assert "focus: high" in seen.lower(), "require actual observed numeric edit focus before input"
            for key in ["Ctrl+A","0",".","3","0","Enter"]: c.key(key)
        else:
            c.key(KEYS[action])
        if neutral is not None:
            assert not action.startswith("status-"),"hover witness must retain pointer"
            c.move(*neutral)
        time.sleep(.53)
        c.settle()
        assert c.drawn(),"blank settled picture"
        captured=f"{sequence:03}-{action}"
        c.capture(captured)
        record_model(action,captured)
        atomic_json(requests/f"{sequence:03}.ack",dict(sequence=sequence,capture=captured,action=action,
                    latest_sha256=sha((c.out/f"{captured}.png").read_bytes()),terminal=False))
        latest=captured
    raise AssertionError("operator packet limit reached")
