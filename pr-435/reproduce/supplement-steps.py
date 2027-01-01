"""Private #434 supplemental Map List diagnostic + remaining blocked witness only.
The two diagnostic arms read identical actual saved specimen data. The blocked
arm opens Map2 by context menu and changes only its existing east finish.
No ordinary Map1 finish edit, repeat, undo, redo or keyboard-Step is re-executed.
"""
import copy, hashlib, json, re, time
from pathlib import Path

def sha(data):
    return hashlib.sha256(data).hexdigest()

def document(data):
    def unique(items):
        result = {}
        for k, v in items:
            assert k not in result
            result[k] = v
        return result
    return json.loads(data, object_pairs_hook=unique)

def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()

def atomic_json(path, obj):
    temp=path.with_suffix(path.suffix+".partial")
    temp.write_text(json.dumps(obj, indent=2)+"\n")
    temp.replace(path)

def run(c):
    role=c.out.name
    assert role in ("diagnostic-before", "diagnostic-after", "blocked-only-after")
    assert c.options.size=="1280x720" and c.options.scale==1.5
    diagnostic=role.startswith("diagnostic-")
    stages=(["brush", "outliner", "upper", "map-list", "select-map2",
             "enter-map2", "finish"] if diagnostic else
            ["brush", "context-map2", "context-open", "blocked-outliner",
             "blocked-center", "blocked-ramp", "save-blocked", "finish"])
    clicks={"outliner","upper","map-list","select-map2","context-map2",
            "context-open","blocked-outliner","blocked-center","blocked-ramp"}
    keys={"brush":"Ctrl+Shift+D","enter-map2":"Enter","save-blocked":"Ctrl+S",
          "tab":"Tab","shift-tab":"Shift+Tab"}
    fixture=c.options.project/"project.json"
    saved=c.project/"project.json"
    original=fixture.read_bytes()
    expected=document(original)
    assert [(m["id"],m["records"]["finishes"]) for m in expected["maps"]]==[
        (1,[[10,20,"step"],[10,30,"step"]]),(2,[[10,20,"step"]])]
    assert expected["maps"][0]["records"]["boundaries"]==[]
    assert expected["maps"][1]["records"]["boundaries"]==[
        {"floor":10,"side":"east","boundary":{"id":1,"kind":"wall"}}]
    assert saved.read_bytes()==original
    fixture_hash=sha(original)
    last=original
    requests=c.out/"requests"
    requests.mkdir()
    def witness(action,cap):
        nonlocal last
        assert sha(fixture.read_bytes())==fixture_hash
        actual=saved.read_bytes()
        if action=="save-blocked":
            assert not diagnostic
            expected["maps"][1]["records"]["finishes"]=[[10,20,"step"],[10,30,"ramp"]]
        else:
            assert actual==last, f"{action}: unexpected disk change"
        assert canonical(document(actual))==canonical(expected),f"{action}: unexpected exact project content"
        if action=="save-blocked":
            with (c.out/"saved-save-blocked.json").open("xb") as f:f.write(actual)
        last=actual
        row=dict(action=action,capture=cap,fixture_sha256=fixture_hash,file_sha256=sha(actual),
                 canonical_sha256=sha(canonical(document(actual))),expected_sha256=sha(canonical(expected)))
        with (c.out/"model-evidence.jsonl").open("a") as f:f.write(json.dumps(row,sort_keys=True)+"\n")
        c.record("saved-model-asserted",capture=cap,file_sha256=row["file_sha256"],canonical_sha256=row["canonical_sha256"])
    def point(values):
        assert isinstance(values,list) and len(values)==2 and all(type(v) is int for v in values)
        x,y=values
        assert 0<=x<c.size[0] and 0<=y<c.size[1]
        return x,y
    latest="0-start";position=0;reveal_count=focus_count=0;last_action=None
    witness("start",latest)
    for sequence in range(1,65):
        wanted=stages[position]
        aux=["reveal"] if wanted in clicks or wanted=="finish" else []
        if wanted=="enter-map2":aux=["tab","shift-tab"]
        state=dict(sequence=sequence,expected=wanted,auxiliary=aux,latest=latest,
                   latest_sha256=sha((c.out/(latest+".png")).read_bytes()),role=role)
        atomic_json(c.out/"stage.json",state)
        path=requests/f"{sequence:03}.json"
        c.step("await "+wanted)
        c.until(path.is_file,180,f"operator command {sequence} ({wanted})")
        raw=path.read_bytes(); packet=document(raw)
        mandatory={"sequence","source","source_sha256","action","seen"}
        assert mandatory<=packet.keys()<=mandatory|{"point","neutral","wheel"}
        assert packet["sequence"]==sequence and packet["source"]==latest and packet["source_sha256"]==state["latest_sha256"]
        action=packet["action"];seen=packet["seen"]
        assert action==wanted or action in aux
        assert isinstance(seen,str) and 1<=len(seen)<=300
        needs_point=action in clicks or action=="reveal"
        assert ("point" in packet)==needs_point and ("wheel" in packet)==(action=="reveal")
        location=point(packet["point"]) if needs_point else None
        neutral=point(packet["neutral"]) if "neutral" in packet else None
        if action=="enter-map2":
            assert diagnostic and "focus: Map 2 Blocked rise" in seen and neutral is None
            assert last_action in ("tab","shift-tab"),"capture explicit keyboard traversal to exact row"
        if action=="context-open":
            assert not diagnostic and "Open" in seen
        if action=="blocked-ramp":
            assert not diagnostic and "active Map 2" in seen and "East to #30" in seen
        if action=="finish":
            assert neutral is None
            witness(action,latest)
            c.record("operator-packet",sequence=sequence,action=action,source=latest,seen=seen,packet_sha256=sha(raw))
            atomic_json(requests/f"{sequence:03}.ack",dict(sequence=sequence,capture=latest,action=action,
                       latest_sha256=state["latest_sha256"],terminal=True))
            return
        if action=="reveal":
            reveal_count+=1
            assert reveal_count<=16 and type(packet["wheel"]) is int and 1<=abs(packet["wheel"])<=8
        if action in ("tab","shift-tab"):
            focus_count+=1
            assert focus_count<=30
        c.record("operator-packet",sequence=sequence,action=action,source=latest,seen=seen,packet_sha256=sha(raw))
        c.step(action)
        if action in clicks:
            c.click(*location,button="right" if action=="context-map2" else "left")
        elif action=="reveal":
            c.wheel(*location,packet["wheel"])
        else:
            c.key(keys[action])
        if neutral is not None:c.move(*neutral)
        time.sleep(.53)
        c.settle()
        assert c.drawn(),"blank settled picture"
        latest=f"{sequence:03}-{action}"
        c.capture(latest)
        witness(action,latest)
        atomic_json(requests/f"{sequence:03}.ack",dict(sequence=sequence,capture=latest,action=action,
                    latest_sha256=sha((c.out/(latest+".png")).read_bytes()),terminal=False))
        last_action=action
        if action==wanted:position+=1
    raise AssertionError("operator packet limit reached")
