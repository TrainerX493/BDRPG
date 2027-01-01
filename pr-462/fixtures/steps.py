"""Exact #458 real-input matched cases, with observed coordinate packets."""
import copy, hashlib, json, re, time

def sha(data): return hashlib.sha256(data).hexdigest()
def document(data):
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

def actions(case,role,size,scale):
    names=["play","step"]
    if case=="mixed":
        if role=="after":
            names+=["routes-playing","close-playing"]
        names+=["pause"]
        if role=="after":
            names+=["routes-paused","dismiss-map"]
        names+=["save-unchanged"]
        if size=="1280x720" and scale=="1.5":
            names+=["focus-elevation","type-elevation","erase-tool","erase-high","save-edit"]
            if role=="after":
                names+=["routes-stale","close-stale"]
            names+=["reload","fresh-step","save-after-reload"]
    elif case=="long-blocked":
        if role=="after":
            names+=["routes-long","page-down-1","page-down-2","page-down-3","page-down-4",
                     "page-up-1","page-up-2","page-up-3","page-up-4","close-long"]
        names+=["pause","save-unchanged"]
    elif case=="sole-door":
        names+=["pause","save-unchanged"]
    else: raise AssertionError(case)
    return names+["finish"]

CLICKS={"routes-playing","routes-paused","dismiss-map","focus-elevation","erase-tool","erase-high",
        "routes-stale","reload","routes-long"}
SAVES={"save-unchanged","save-edit","save-after-reload"}
KEYS={"play":"Space","step":"Up","pause":"Space","close-playing":"Escape","close-stale":"Escape",
      "close-long":"Escape","fresh-step":"Up",**{s:"Ctrl+S" for s in SAVES}}
PAGE={"down":109,"up":104}  # exact normal linux/input-event-codes.h; same Sway virtual seat

def expected_at(initial,action):
    market=copy.deepcopy(initial)
    if action in {"save-edit","save-after-reload"}:
        r=market["maps"][0]["records"]
        r["floors"]=[row for row in r["floors"] if row[0]!=2]
    return market

def run(c):
    match=re.fullmatch(r"(mixed|long-blocked|sole-door)-(before|after)-(1280x720|1366x768)-(1|1\.5)",c.out.name)
    assert match
    case,role,size,scale=match.groups()
    assert size==c.options.size and float(scale)==c.options.scale
    names=actions(case,role,size,scale)
    assert len(names)==len(set(names))
    initial_path=c.options.project/"project.json"
    target_path=c.project/"project.json"
    initial_bytes=initial_path.read_bytes()
    initial=document(initial_bytes)
    initial_sha=sha(initial_bytes)
    assert target_path.read_bytes()==initial_bytes
    records=initial["maps"][0]["records"]
    assert records["start"]=={"floor":1,"facing":"north"} and not records["exterior_walls"]
    if case=="mixed":
        assert [f[0] for f in records["floors"]]==[1,2,100,101] and records["boundaries"]==[]
    elif case=="long-blocked":
        assert [f[0] for f in records["floors"]]==list(range(1,27))
    else:
        assert [f[0] for f in records["floors"]]==[1,2,3,4]
    latest="0-start"
    requests=c.out/"requests";requests.mkdir()
    evidence=c.out/"model-evidence.jsonl"
    persisted=initial;last_bytes=initial_bytes

    def check_model(action,captured):
        nonlocal persisted,last_bytes
        assert sha(initial_path.read_bytes())==initial_sha
        data=target_path.read_bytes()
        if action in SAVES:
            persisted=expected_at(initial,action)
        else:
            assert data==last_bytes,f"{action}: unauthorized disk write"
        actual=document(data)
        assert canonical(actual)==canonical(persisted),f"{action}: expected {sha(canonical(persisted))}, actual {sha(canonical(actual))}"
        if action in SAVES:
            with (c.out/f"saved-{action}.json").open("xb") as f:f.write(data)
        rr=actual["maps"][0]["records"]
        row={"action":action,"capture":captured,"fixture_sha256":initial_sha,"file_sha256":sha(data),
             "canonical_sha256":sha(canonical(actual)),"expected_sha256":sha(canonical(persisted)),
             "floors":rr["floors"],"boundaries":rr["boundaries"],"allocations":rr["allocations"]}
        with evidence.open("a") as f:f.write(json.dumps(row,sort_keys=True)+"\n")
        c.record("saved-model-asserted",action=action,capture=captured,canonical_sha256=row["canonical_sha256"])
        last_bytes=data

    def point(value):
        assert isinstance(value,list) and len(value)==2 and all(type(v) is int for v in value)
        x,y=value;assert 0<=x<c.size[0] and 0<=y<c.size[1]
        return x,y

    def page(direction):
        # Page keys are not in the stock helper's convenience dictionary.
        # Deliver exactly the verified evdev key on its own existing virtual
        # keyboard, with the same tracked held/release lifecycle as c.press.
        code=PAGE[direction]
        c.record("key",key="PageDown" if direction=="down" else "PageUp",evdev_code=code)
        c.seat.key(code,True)
        c.held.append(code)
        time.sleep(.03)
        c.release()
        c.settle()

    check_model("start",latest)
    for sequence,action in enumerate(names,1):
        capture_path=c.out/f"{latest}.png"
        state={"sequence":sequence,"expected":action,"latest":latest,
               "latest_sha256":sha(capture_path.read_bytes()),"case":case,"role":role,"size":size,"scale":scale}
        atomic_json(c.out/"stage.json",state)
        path=requests/f"{sequence:03}.json"
        c.step(f"await {action}")
        c.until(path.is_file,180,f"operator command {sequence} ({action})")
        packet=document(path.read_bytes())
        exact={"sequence","source","source_sha256","action","seen"}|({"point"} if action in CLICKS else set())
        assert packet.keys()==exact
        assert packet["sequence"]==sequence and packet["source"]==latest and packet["source_sha256"]==state["latest_sha256"] and packet["action"]==action
        seen=packet["seen"];assert isinstance(seen,str) and 1<=len(seen)<=400
        at=point(packet["point"]) if action in CLICKS else None
        if action=="dismiss-map":
            assert "routes open" in seen.lower() and "empty map" in seen.lower(),"require actual open popup and empty map point"
        if action=="type-elevation":
            assert "focus: elevation" in seen.lower(),"require actual observed elevation text focus before input"
        if action=="erase-high":
            assert "elevation: 0.40" in seen.lower() and "auto wall: off" in seen.lower(),"require actual observed exact elevation and Auto Wall off"
        c.record("operator-packet",sequence=sequence,action=action,source=latest,seen=seen,packet_sha256=sha(path.read_bytes()))
        if action=="finish":
            check_model(action,latest)
            atomic_json(requests/f"{sequence:03}.ack",{"sequence":sequence,"capture":latest,"action":action,"latest_sha256":state["latest_sha256"],"terminal":True})
            return
        c.step(action)
        if action in CLICKS:
            c.click(*at)
        elif action=="type-elevation":
            for key in ["Ctrl+A","0",".","4","0","Enter"]:c.key(key)
        elif action.startswith("page-down-"):
            page("down")
        elif action.startswith("page-up-"):
            page("up")
        else:
            c.key(KEYS[action])
        time.sleep(.55)
        c.settle()
        assert c.drawn(),"blank settled editor picture (not a Preview-only pixel claim)"
        captured=f"{sequence:03}-{action}"
        c.capture(captured)
        check_model(action,captured)
        atomic_json(requests/f"{sequence:03}.ack",{"sequence":sequence,"capture":captured,"action":action,
                    "latest_sha256":sha((c.out/f"{captured}.png").read_bytes()),"terminal":False})
        latest=captured
    raise AssertionError("operator packet limit reached")
