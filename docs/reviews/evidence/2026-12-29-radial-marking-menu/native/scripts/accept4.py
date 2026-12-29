"""Planning scaffold. Run only through the exact reviewed tools/native-check.py in private Sway.

Requires actual binary hashes and observed UI geometry in settings.json. No desktop/Cargo run
was performed when this file was authored. Numeric timings below are native margins, not
exact event-time threshold tests. Nothing here substitutes for primary independent review.
"""
from pathlib import Path
import copy, hashlib, json, math, re, subprocess, time
from collections import Counter

HERE = Path(__file__).resolve().parent
ORACLE = json.loads((HERE / "oracle.json").read_text())
FIXTURE = json.loads((HERE / "fixture/project.json").read_text())
FLOOR = (74,70,62)
BACKGROUND = (24,26,31)
BRUSH_KEYS = dict(Floor="Ctrl+F", Erase="Ctrl+E", Wall="Ctrl+W", Fill="Ctrl+B",
                  Select="Ctrl+M", Door="Ctrl+Shift+D", Clear="Ctrl+Shift+C")
# Decimal seconds and actual dispatch/ack bounds; thresholds are exactly .25 and 1.2 in spec.
SHORT = .15
LONG = .38
PASTE_QUICK = .10
PASTE_EXTENDED = 1.05
PASTE_LONG = 1.32

def sha(raw):
    return hashlib.sha256(raw).hexdigest()

def ms():
    return time.monotonic_ns()/1e6

def setup(c):
    cfg = json.loads((HERE/"settings.json").read_text())
    roles=[role for role,h in cfg["binary_sha256"].items() if c.result["editor_sha256"]==h]
    assert len(roles)==1,"Pin both actual release executable hashes"
    role=roles[0]
    key=f"{c.options.size}-s{c.options.scale:g}"
    assert c.size in [(1280,720),(1366,768)] and c.options.scale in (1,1.5)
    assert c.result["project_sha256"]==ORACLE["fixture_sha256"]
    args=c.options.editor_args
    for flag, val in {"--map":"1","--elevation":"0","--view":"8.5,5,11",
                      "--grid":"on","--generated-walls":"off","--color-elevations":"off"}.items():
        assert args.count(flag)==1 and args[args.index(flag)+1]==val,(flag,val,args)
    ui=cfg["ui"][key][role]
    assert set(ui["brush_sample_px"])==set(BRUSH_KEYS)
    assert len(ui["map_rect_px"])==4
    if role=="trial":
        for field in ("ring_center_px","ring_edge_center_px","ring_outer_px","ring_inner_px",
                      "p_ring_center_px","inspector_rect_px"):
            assert field in ui,f"Observe actual {field} first"
    c.record("case",role=role,size=c.options.size,scale=c.options.scale,ui=ui,
             executable_sha256=c.result["editor_sha256"],fixture_sha256=c.result["project_sha256"],
             fixed_camera=ORACLE["camera"])
    return role,ui

def rgb(c,pic,x,y):
    assert 0<=x<c.size[0] and 0<=y<c.size[1], (x,y,c.size)
    i=3*(y*c.size[0]+x)
    return tuple(pic[i:i+3])

def sample(c,pic,p,radius=1):
    x,y=map(round,p)
    return Counter(rgb(c,pic,i,j) for i in range(x-radius,x+radius+1)
                   for j in range(y-radius,y+radius+1)).most_common(1)[0][0]

def center_of_rect(rect):
    l,t,r,b=rect
    return round((l+r)/2),round((t+b)/2)

def world(c,ui,x,z):
    # Actual anchor (verified below) and explicit fixed zoom; x/z are world points.
    ax,az=ORACLE["anchor"]["cell"]
    px,py=ui["anchor_px"]
    zoom=ORACLE["camera"][2]*c.options.scale
    return round(px+(x-ax-.5)*zoom),round(py+(z-az-.5)*zoom)

def cell(c,ui,x,z):
    return world(c,ui,x+.5,z+.5)

def check_geometry(c,ui):
    l,t,r,b=ui["map_rect_px"]; x,y=center_of_rect(ui["map_rect_px"])
    assert 0<=l<r<=c.size[0] and 0<=t<b<=c.size[1]
    a=ORACLE["anchor"]["cell"]; cx,cz,zoom=ORACLE["camera"]
    p=(x+(a[0]+.5-cx)*zoom*c.options.scale,y+(a[1]+.5-cz)*zoom*c.options.scale)
    assert math.dist(p,ui["anchor_px"])<=3,("camera/anchor calibration disagrees",p,ui["anchor_px"])
    c.move(c.size[0]//2,c.size[1]-4)
    pic=c.pixels()
    actual=sample(c,pic,ui["anchor_px"])
    assert actual==FLOOR,("anchor color",actual)
    ordinary=cell(c,ui,*ORACLE["ordinary"]["cell"]); empty=cell(c,ui,*ORACLE["empty"])
    assert sample(c,pic,ordinary)==FLOOR and sample(c,pic,empty)==BACKGROUND
    for name,p in [("copy-start",cell(c,ui,*ORACLE["copy"]["start"])),
                   ("copy-end",cell(c,ui,*ORACLE["copy"]["end"])),
                   ("sentinel",cell(c,ui,*ORACLE["sentinel"]["cell"])),("paste",cell(c,ui,*ORACLE["paste_target"]))]:
        assert l<p[0]<r and t<p[1]<b,(name,p,ui["map_rect_px"])
    c.record("calibrated",anchor_px=ui["anchor_px"],camera=ORACLE["camera"],ordinary=ordinary,empty=empty)
    c.capture("calibrated-dense")

def normalized(model):
    # JSON ordering of authored records is immaterial; retain every ID, field, allocation,
    # map, metadata, layout and exact height. Only sort the identified record lists.
    result=copy.deepcopy(model)
    result["maps"].sort(key=lambda m:m["id"])
    for m in result["maps"]:
        r=m["records"]
        r["floors"].sort(key=lambda row:row[0])
        r["boundaries"].sort(key=lambda row:row["boundary"]["id"])
    return result

def model(c,name,expected,save=True):
    if save:
        c.key("Ctrl+S")
    raw=(c.project/"project.json").read_bytes()
    (c.out/f"model-{name}.json").write_bytes(raw)
    got=json.loads(raw)
    equal=normalized(got)==normalized(expected)
    c.record("whole-model",name=name,sha256=sha(raw),equal=equal,
             floors=len(got["maps"][0]["records"]["floors"]),
             boundaries=len(got["maps"][0]["records"]["boundaries"]),
             allocations=got["maps"][0]["records"]["allocations"])
    assert equal,f"{name}: whole saved project differs; inspect model-{name}.json"

def park(c):
    c.move(c.size[0]//2,c.size[1]-4)

def signature(c,ui):
    pic=c.pixels()
    return [sample(c,pic,ui["brush_sample_px"][name]) for name in BRUSH_KEYS]

def calibrate_brushes(c,ui):
    signatures={}
    for name,key in BRUSH_KEYS.items():
        c.key(key); park(c)
        signatures[name]=signature(c,ui)
    assert len({tuple(s) for s in signatures.values()})==7,("choose distinct uniform row interior samples",signatures)
    # Each selected brush must have a distinguishable row own signature, not simply toolbar drift.
    for i,name in enumerate(BRUSH_KEYS):
        assert len({signatures[n][i] for n in BRUSH_KEYS if n!=name})==1
        assert signatures[name][i]!=next(signatures[n][i] for n in BRUSH_KEYS if n!=name)
    c.record("brush-signatures",signatures=signatures,samples=ui["brush_sample_px"])
    return signatures

def brush(c,ui,sigs,expected):
    park(c); actual=signature(c,ui)
    c.record("brush-observed",expected=expected,actual=actual)
    assert actual==sigs[expected],("brush row state",expected,actual)

def frame(c,name):
    # Real compositor screenshot including actual cursor, not an overlay or reconstructed pointer.
    out=c.out/"pointer-frames"
    out.mkdir(exist_ok=True)
    path=out/f"{name}.png"
    start=ms(); c.grim("-c",str(path)); finish=ms()
    data=dict(file=f"pointer-frames/{path.name}",start_ms=start,end_ms=finish,sha256=sha(path.read_bytes()))
    c.record("real-pointer-frame",**data)
    with (c.out/"pointer-frames.jsonl").open("a") as f:
        print(json.dumps(data),file=f)
    return data

def move_raw(c,at):
    t=ms();c.seat.move(tuple(map(int,at)))
    c.record("pointer-move",at=list(at),dispatch_ms=t,ack_ms=ms())

def button_raw(c,button,down):
    start=ms(); c.seat.button(button,down); end=ms()
    c.record("pointer-button",button=button,down=down,dispatch_ms=start,ack_ms=end)
    return start,end

def hold(c,at):
    c.move(*at)
    time.sleep(.04)
    p=button_raw(c,"right",True)
    return p

def wait_after(press,seconds):
    time.sleep(max(0,(press[1]+seconds*1000-ms())/1000))

def release(c,press,above=None,below=None):
    r=button_raw(c,"right",False)
    minimum=r[0]-press[1]; maximum=r[1]-press[0]
    c.record("right-dispatch-duration",lower_ms=minimum,upper_ms=maximum,
             expected_at_least_ms=above,expected_below_ms=below,
             scope="tool send/ack bound, not internal Bevy event timestamp")
    if above is not None:
        assert minimum>=above,("native timing bracket invalid",minimum,above)
    if below is not None:
        assert maximum<below,("native timing bracket invalid",maximum,below)
    c.settle()
    return minimum,maximum

def menu_diff(c,before,after,center,radius):
    # The ring is visually substantial, unlike a pointer hover. Inspect the captured wheel
    # separately for 7 sectors, labels, shape, radius and bounds; count is a presence check.
    x,y=center
    total=changed=0
    for j in range(max(0,round(y-radius)),min(c.size[1],round(y+radius))):
        for i in range(max(0,round(x-radius)),min(c.size[0],round(x+radius))):
            if math.hypot(i-x,j-y)>radius:
                continue
            total+=1
            changed+=rgb(c,before,i,j)!=rgb(c,after,i,j)
    return changed/max(1,total)

def sector_point(ui,center,name):
    idx=ORACLE["sector_order"].index(name)
    a=idx*2*math.pi/7
    r=(ui["ring_outer_px"]+ui["ring_inner_px"])/2
    return round(center[0]+r*math.sin(a)),round(center[1]-r*math.cos(a))

def assert_ring_inside(ui,xy):
    l,t,r,b=ui["map_rect_px"]; rad=ui["ring_outer_px"]; x,y=xy
    # One pixel tolerance for antialiasing.
    assert l-1<=x-rad and x+rad<=r+1 and t-1<=y-rad and y+rad<=b+1,("observed menu clipped",xy,rad,ui["map_rect_px"])

def radial_choice(c,ui,sigs,at,center,name,label,record=False):
    before_name=next(n for n in BRUSH_KEYS if n!=name)
    c.key(BRUSH_KEYS[before_name]);brush(c,ui,sigs,before_name)
    # Layout is expected stable across tools; use observed values for this case.
    c.move(*at); before=c.pixels()
    press=hold(c,at)
    if record: frame(c,f"{label}-press")
    wait_after(press,LONG)
    c.capture(f"{label}-held")
    fraction=menu_diff(c,before,c.pixels(),center,ui["ring_outer_px"])
    c.record("menu-pixel-witness",name=label,changed_fraction=fraction)
    assert fraction>.05,("no substantial visible held menu",label,fraction)
    p=sector_point(ui,center,name)
    assert math.dist(p,at)>7*c.options.scale,("choice did not move from original press",p,at)
    if record:
        frame(c,f"{label}-held")
        # Actual intermediate pointer motions/captures; do not fake a cursor.
        for k in (1,2,3):
            q=tuple(round(a+(b-a)*k/4) for a,b in zip(at,p))
            move_raw(c,q);time.sleep(.04);frame(c,f"{label}-drag-{k}")
    move_raw(c,p);time.sleep(.07)
    c.capture(f"{label}-hot")
    if record: frame(c,f"{label}-drag-end")
    release(c,press,above=250)
    if record: frame(c,f"{label}-release")
    brush(c,ui,sigs,name); c.capture(f"{label}-chosen")

def radial_cancel(c,ui,sigs,at,center,label,escape=False):
    c.key("Ctrl+F");brush(c,ui,sigs,"Floor")
    press=hold(c,at); wait_after(press,LONG)
    c.capture(f"{label}-held")
    if escape:
        move_raw(c,sector_point(ui,center,"Door"));time.sleep(.05);c.key("Escape")
        c.capture(f"{label}-esc-held")
    release(c,press,above=250)
    brush(c,ui,sigs,"Floor");c.capture(f"{label}-inert-release")

def inspector_ocr(c,ui):
    # Crop only the observed Inspector rectangle, exclude Preview (which also names Start).
    # Enlarge the original pixels for OCR. The original unmodified screenshot is the evidence;
    # OCR is an assertion helper, never a substitute for inspecting the exact captured labels.
    l,t,r,b=map(round,ui["inspector_rect_px"])
    assert 0<=l<r<=c.size[0] and 0<=t<b<=c.size[1]
    pic=c.pixels(); data=bytearray()
    for y in range(t,b):
        start=3*(y*c.size[0]+l)
        row=pic[start:start+3*(r-l)]
        wide=b"".join(row[i:i+3]*2 for i in range(0,len(row),3))
        data.extend(wide*2)
    ppm=f"P6\n{2*(r-l)} {2*(b-t)}\n255\n".encode()+data
    response=subprocess.run(["tesseract","stdin","stdout","--psm","6"],input=ppm,capture_output=True,check=True,timeout=15)
    return " ".join(response.stdout.decode(errors="replace").split())

def quick_pick(c,ui,sigs,name,p,expected):
    press=hold(c,p);wait_after(press,SHORT);release(c,press,below=250)
    c.capture(f"quick-{name}")
    observed=inspector_ocr(c,ui)
    c.record("native-inspector-observed",name=name,expected=expected,ocr_text=observed,
             capture=f"quick-{name}.png",manual_confirmation_required=True)
    if expected is None:
        assert "Tile Spaces" in observed and "Boundaries" in observed,("empty clears to map Inspector",observed)
        assert not re.search(r"Tile Space\s*#\s*\d+",observed),observed
    elif expected.startswith("Start"):
        assert re.search(r"Start.{0,8}Tile Space\s*#?\s*"+expected.split("#")[-1]+r"\b",observed),("verify original Start capture if OCR differs",observed,expected)
    else:
        label,n=expected.split("#")
        assert re.search(re.escape(label.strip())+r"\s*#?\s*"+n+r"\b",observed,re.IGNORECASE),("verify original Inspector crop if OCR differs",observed,expected)
    # Owner A: short right-click reveals existing native target, not a switch to
    # persistent Inspect or another brush. Park pointer only after Inspector witness.
    brush(c,ui,sigs,"Floor")

def paste_pixels(c,ui,pic=None):
    """Observe five stable interior points; avoid preview label below frame/crosshair."""
    if pic is None:
        pic=c.pixels()
    entries={}
    # Probe both common and exclusive cells, not z=11 where the 0-degree readout
    # legitimately sits under the copy. Interior quarter-cell avoids the anchor crosshair.
    for dx,dz in ((0,0),(1,0),(2,0),(0,1),(1,1)):
        # The cursor tip rests on 1,1 at .25,.25. Sample its far interior.
        offset=(.72,.45) if (dx,dz)==(1,1) else (.25,.25)
        p=world(c,ui,13+dx+offset[0],9+dz+offset[1])
        entries[f"{dx},{dz}"]=sample(c,pic,p,0)
    return entries

def paste_shape(c,ui,stage,wanted,pic=None):
    colors=paste_pixels(c,ui,pic)
    colored={k for k,v in colors.items() if v!=BACKGROUND}
    c.record("paste-pixel-witness",stage=stage,colors=colors,expected=sorted(wanted),
             changed=sorted(colored),requires_visual_readout=True)
    # Crosshair/dashed outline can occupy individual pixels; if raster/calibration differs,
    # preserve failure and inspect PNG. Never infer a rotation solely from a color mismatch.
    assert colored==wanted,(stage,colored,wanted)

def paste_run(c,ui,role):
    c.key("Ctrl+M")
    x,y=cell(c,ui,*ORACLE["copy"]["start"]);u,v=cell(c,ui,*ORACLE["copy"]["end"])
    c.drag(x,y,u-x,v-y,moves=6);park(c);c.capture("copy-selection")
    c.key("Ctrl+C");c.key("Ctrl+V")
    # Quarter-cell pointer avoids snap ties at half cells. Source clipboard formulas give (13,9)
    # as the origin at both the 3×2 and rotated 2×3 frames.
    p=world(c,ui,14.25,10.25);c.move(*p);c.capture("paste-0")
    zero={"0,0","1,0","2,0","0,1"}
    ninety={"1,0","1,1","0,0"}
    # Rotating the source L by 180° still has a 3×2 frame and origin (13,9).
    # Its fourth occupied cell "2,1" is outside the deliberately sampled five points.
    half_turn={"2,0","0,1","1,1"}
    paste_shape(c,ui,"0-degrees",zero)
    # Common legacy/new clearly-short click: cap the measured send/ack upper bound
    # below 150 ms, comfortably below the baseline egui 800 ms click limit.
    press=hold(c,p);wait_after(press,PASTE_QUICK);release(c,press,below=150)
    c.capture("paste-90");paste_shape(c,ui,"90-degrees-clearly-short",ninety)
    # At about 1050 ms, the existing baseline's response.secondary_clicked()
    # cannot be a click (egui 0.36.2 max_click_duration=0.8). New paste rotation
    # instead accepts the release up to (but excluding) the 1200 ms deadline.
    # This is a distinct measured comparison, not the identical short-click case.
    press=hold(c,p);wait_after(press,PASTE_EXTENDED);release(c,press,above=1000,below=1200)
    c.capture("paste-extended-release")
    expected_extended=half_turn if role=="trial" else ninety
    paste_shape(c,ui,"1050ms-release",expected_extended)
    if role=="base":
        # Use the documented R shortcut (not another arbitrary gesture) to put the
        # baseline at the same 180° orientation as the trial before the long hold.
        c.key("R");c.move(*p)
        c.record("paste-orientation-control",method="R",from_degrees=90,to_degrees=180)
    c.capture("paste-180-controlled")
    paste_shape(c,ui,"matched-180-before-long-hold",half_turn)
    press=hold(c,p);frame(c,"paste-long-press")
    wait_after(press,.45)
    # A pending secondary hold must NOT hide the existing paste ghost. Observe the
    # original 180° shape on both sides before the deadline and while still held.
    # Bound the actual pixels capture separately from the cursor-inclusive frame.
    t0=ms();pic=c.pixels();t1=ms()
    assert t1-press[0]<1200,("before-threshold pixels captured too late",t0,t1,press)
    c.record("pre-deadline-paste-visible-interval",start_ms=t0,end_ms=t1,
             press_dispatch_ms=press[0],remaining_ms=1200-(t1-press[0]))
    paste_shape(c,ui,"visible-180-before-deadline-while-held",half_turn,pic)
    witness=frame(c,"paste-long-before-threshold")
    assert witness["end_ms"]-press[0]<1200,("before-threshold pointer frame was too late",witness)
    c.capture("paste-long-before-threshold")
    assert ms()-press[0]<1200,"non-cursor pre-deadline capture too late"
    wait_after(press,PASTE_LONG);frame(c,"paste-long-after-threshold-while-held")
    c.capture("paste-long-held")
    if role=="trial":
        paste_shape(c,ui,"cancelled-while-still-held",set())
    else:
        paste_shape(c,ui,"legacy-paste-still-visible-while-held",half_turn)
    release(c,press,above=1200);frame(c,"paste-long-release");c.capture("paste-long-released")
    if role=="trial":
        paste_shape(c,ui,"late-release-inert",set())
        c.key("Ctrl+V");c.move(*p);c.capture("paste-restart-180")
        paste_shape(c,ui,"retained-copy-180",half_turn)
        press=hold(c,p);wait_after(press,.35);c.key("Escape")
        c.capture("paste-esc-held");paste_shape(c,ui,"escape-while-held",set())
        release(c,press);c.capture("paste-esc-release")
        paste_shape(c,ui,"escape-release-inert",set())
    else:
        # At >1200 ms legacy click qualification has expired; no cancellation
        # existed, and no rotation should occur on the release. Verify actual pixels.
        paste_shape(c,ui,"legacy-paste-180-after-long-release",half_turn)
        c.key("Escape")
    c.key("Ctrl+F");park(c)

def focus_loss(c,ui,sigs,at,center):
    # Exactly the private compositor started by Check, never the owner's SWAYSOCK.
    import os
    runtime=c.runtime.resolve()
    assert runtime==Path(os.environ["XDG_RUNTIME_DIR"]).resolve()
    sockets=list(runtime.glob("sway-ipc.*.sock"))
    assert len(sockets)==1 and sockets[0].is_socket()
    def sway(*args):
        result=subprocess.run(["swaymsg","-s",str(sockets[0]),*args],capture_output=True,text=True,check=True,timeout=5)
        c.record("private-sway-ipc",args=list(args),result=result.stdout)
        return json.loads(result.stdout)
    workspaces=sway("-t","get_workspaces"); current=next(w["name"] for w in workspaces if w["focused"])
    assert current!="radial-focus-test"
    c.key("Ctrl+F");brush(c,ui,sigs,"Floor")
    press=hold(c,at);wait_after(press,LONG);move_raw(c,sector_point(ui,center,"Wall"));time.sleep(.06)
    c.capture("focus-loss-held")
    sway("workspace","radial-focus-test");time.sleep(.15)
    assert next(w["name"] for w in sway("-t","get_workspaces") if w["focused"])=="radial-focus-test"
    # Return before releasing: a stale release at a would-be choice must be inert.
    sway("workspace",current);time.sleep(.15)
    assert next(w["name"] for w in sway("-t","get_workspaces") if w["focused"])==current
    release(c,press,above=250)
    brush(c,ui,sigs,"Floor");c.capture("focus-loss-recovered")

def run(c):
    role,ui=setup(c)
    c.step("fixture-and-ui-calibration");check_geometry(c,ui)
    sigs=calibrate_brushes(c,ui)
    c.key("Ctrl+F")
    # Deliberate single history sentinel: one later Undo must remove this, not a hidden
    # gesture transaction. No-op model probes before/after retain exact whole records.
    s=ORACLE["sentinel"];sentinel=copy.deepcopy(FIXTURE)
    rec=sentinel["maps"][0]["records"]
    rec["floors"].append([s["id"],dict(x=s["cell"][0],z=s["cell"][1],level_tenths=s["ticks"])])
    rec["allocations"]["nodes"]=s["id"]
    # Undo restores geometry but never reissues a used identity (ADR 0007,
    # Dungeon::restore unions allocation high-water marks). The sole expected
    # difference from the original fixture after undo is sentinel ID retirement.
    undone=copy.deepcopy(FIXTURE)
    undone["maps"][0]["records"]["allocations"]["nodes"]=s["id"]
    c.step("one-deliberate-history-sentinel")
    model(c,"initial",FIXTURE)
    c.click(*cell(c,ui,*s["cell"]));model(c,"sentinel",sentinel)

    rect=ui["map_rect_px"]; at=center_of_rect(rect)
    edge=(round(rect[2]-8*c.options.scale),round(rect[3]-8*c.options.scale))
    if role=="trial":
        center=tuple(ui["ring_center_px"]);edge_center=tuple(ui["ring_edge_center_px"])
        assert_ring_inside(ui,center);assert_ring_inside(ui,edge_center)
        c.step("quick-pick-native-inspector-witness")
        ordinary=ORACLE["ordinary"]; stack=ORACLE["stacked"]
        start_id=FIXTURE["maps"][0]["records"]["start"]["floor"]
        start_cell=next(row for n,row in FIXTURE["maps"][0]["records"]["floors"] if n==start_id)
        start_p=cell(c,ui,start_cell["x"],start_cell["z"])
        for name,p,expected in [
            ("ordinary",cell(c,ui,*ordinary["cell"]),f"Tile Space #{ordinary['id']}"),
            ("stack1",cell(c,ui,*stack["cell"]),f"Tile Space #{stack['active_id']}"),
            ("stack2",cell(c,ui,*stack["cell"]),f"Tile Space #{stack['upper_id']}"),
            ("start-floor",start_p,f"Tile Space #{start_id}"),
            ("start-marker",start_p,f"Start · Tile Space #{start_id}"),
            ("wall",world(c,ui,2,2.5),"Wall #17"),
            ("empty",cell(c,ui,*ORACLE["empty"]),None)]:
            quick_pick(c,ui,sigs,name,p,expected)
        model(c,"short-picks",sentinel)
        c.step("all-seven-held-choice")
        for name in ORACLE["sector_order"]:
            radial_choice(c,ui,sigs,at,center,name,f"center-{name.lower()}",record=name=="Wall")
        c.step("edge-choice-and-cancel")
        for name in ORACLE["sector_order"]:
            radial_choice(c,ui,sigs,edge,edge_center,name,"edge-"+name.lower(),record=name=="Fill")
        c.key("Ctrl+B"); brush(c,ui,sigs,"Fill")
        press=hold(c,at); wait_after(press,LONG)
        move_raw(c,(at[0],round(at[1]-125*c.options.scale)))
        time.sleep(.07); c.capture("outer-cancel")
        release(c,press,above=250); brush(c,ui,sigs,"Fill")
        radial_cancel(c,ui,sigs,at,center,"center-stationary")
        radial_cancel(c,ui,sigs,edge,edge_center,"edge-stationary")
        radial_cancel(c,ui,sigs,at,center,"escape",escape=True)
        c.step("private-compositor-focus-loss");focus_loss(c,ui,sigs,at,center)
        c.step("keyboard-p-access")
        c.key("Ctrl+F"); c.move(*at);c.key("P");c.capture("p-menu")
        c.click(*sector_point(ui,tuple(ui["p_ring_center_px"]),"Door"))
        brush(c,ui,sigs,"Door");c.capture("p-chosen")
    else:
        c.step("baseline-right-click-and-held-reference")
        press=hold(c,cell(c,ui,*ORACLE["ordinary"]["cell"]));wait_after(press,SHORT);release(c,press,below=250)
        c.capture("baseline-short-release");c.key("Escape")
        press=hold(c,at);wait_after(press,LONG);frame(c,"baseline-held")
        c.capture("baseline-held");move_raw(c,(at[0],round(at[1]-50*c.options.scale)))
        time.sleep(.06);release(c,press,above=250);c.capture("baseline-held-release");c.key("Escape")
        press=hold(c,edge);wait_after(press,LONG);c.capture("baseline-edge-held")
        release(c,press,above=250);c.capture("baseline-edge-release");c.key("Escape")
        c.move(*at);c.key("P");c.capture("baseline-p-center");c.key("Escape")
    model(c,"after-menu",sentinel)
    c.step("real-paste-rotation-and-cancel")
    paste_run(c,ui,role)
    model(c,"after-paste",sentinel)
    c.step("single-history-undo-redo")
    c.key("Ctrl+Z");model(c,"undo-sentinel",undone)
    if role=="trial":
        quick_pick(c,ui,sigs,"redo-ordinary",cell(c,ui,4,5),"Tile Space #92")
        radial_cancel(c,ui,sigs,at,center,"redo-stationary")
        model(c,"redo-pending",undone)
    c.key("Ctrl+Y");model(c,"redo-sentinel",sentinel)
    c.key("Ctrl+Z");model(c,"final",undone)
    park(c);c.capture("final-dense")
