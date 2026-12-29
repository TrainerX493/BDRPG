"""Unexecuted #329 native-check.py --steps scaffold; reviewer verifies settings/input coordinates."""
import json
import hashlib
import copy
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = json.loads((HERE / "oracle.json").read_text())
FLOOR = (74, 70, 62)
ABOVE = (41, 61, 78)
BELOW = (61, 44, 42)
BACKGROUND = (24, 26, 31)
WALL = (132, 146, 172)
ZOOM = 24
ANCHOR = next(f for f in ORACLE["active_floors"] if f["id"] == ORACLE["anchor_id"])
PAINT = ORACLE["paint"]
COLUMNS = defaultdict(list)
for f in ORACLE["active_floors"]:
    COLUMNS[(f["x"], f["z"])].append(f)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def settings(c):
    cfg = json.loads((HERE / "settings.json").read_text())
    matches = [role for role, digest in cfg["binary_sha256"].items()
               if digest == c.result["editor_sha256"]]
    assert len(matches) == 1, "Identify the actual reviewed baseline/trial binaries in settings.json."
    role = matches[0]
    key = f"{c.options.size}-s{c.options.scale:g}"
    assert key in cfg["ui"], f"Missing reviewed UI calibration for {key}"
    ui = cfg["ui"][key]
    c.record("review-case", role=role, size=c.options.size, scale=c.options.scale,
             binary_sha256=c.result["editor_sha256"], ui=ui,
             fixture_sha256=c.result["project_sha256"])
    assert c.size in [(1280, 720), (1366, 768)] and c.options.scale in [1, 1.5]
    return role, key, ui


def require_args(c, flags):
    args = c.options.editor_args
    for flag, val in flags.items():
        assert args.count(flag) == 1 and args[args.index(flag) + 1] == val, (flag, val, args)


def band(ticks, role):
    # Independent specification oracle by interval membership, limited to this fixture and brush.
    if role == "trial":
        found = [n for n in range(-5, 6) if 100*n-50 < ticks <= 100*n+50]
        assert len(found) == 1
        return found[0]
    assert role == "base"
    return (-1 if ticks < 0 else 1) * ((abs(ticks)+5)//10)


def selected(floors, ticks, role):
    # Explicitly rank exact heights within the view grouping, with deterministic lower tie.
    return min(floors, key=lambda f: (abs(band(f["ticks"], role)-band(ticks, role)),
                                      abs(f["ticks"]-ticks), f["ticks"]))


def color(pic, c, x, y):
    assert 0 <= x < c.size[0] and 0 <= y < c.size[1], (x,y,c.size)
    offset = 3*(y*c.size[0]+x)
    return tuple(pic[offset:offset+3])


def sample(pic, c, point, radius=2):
    x,y = point
    colors = Counter(color(pic,c,i,j) for j in range(y-radius,y+radius+1)
                     for i in range(x-radius,x+radius+1))
    return colors.most_common(1)[0][0]


def anchor_from_picture(c, pic, ui):
    """Use the isolated topmost 0.00 marker, not guessed world-to-screen coordinates."""
    if "anchor_px" in ui:
        p = tuple(ui["anchor_px"])
        assert sample(pic,c,p) == FLOOR, ("manual anchor",p,sample(pic,c,p))
        return p
    scale = c.options.scale
    span = round(ZOOM*scale)
    # Source layout bounds are only a coarse search ROI. The measured square must match
    # the explicit camera cell size and subsequent per-floor expectations before any edit.
    xlo, xhi = round(200*scale), c.size[0]-round(165*scale)
    ylo, yhi = round(65*scale), c.size[1]-round(30*scale)
    for y in range(ylo,yhi-span):
        start = None
        for x in range(xlo,xhi+1):
            matches = x < xhi and color(pic,c,x,y) == FLOOR
            if matches and start is None:
                start = x
            if not matches and start is not None:
                length = x-start
                if span-4 <= length <= span+2:
                    cx = (start+x-1)//2
                    if color(pic,c,cx,y-1) != FLOOR:
                        bottom = y
                        while bottom < yhi and color(pic,c,cx,bottom) == FLOOR:
                            bottom += 1
                        if span-4 <= bottom-y <= span+2:
                            return cx,(y+bottom-1)//2
                start = None
    raise AssertionError("Could not identify the isolated zero tile; inspect 0-start.png and set anchor_px using observed interior center.")


def point(anchor,c,x,z):
    zoom = ZOOM*c.options.scale
    return (round(anchor[0]+(x-ANCHOR["x"])*zoom),
            round(anchor[1]+(z-ANCHOR["z"])*zoom))


def wall_at(pic,c,p):
    # Sample a short vertical segment around North midpoint, allowing raster rounding.
    x,y=p
    edge_y = round(y-ZOOM*c.options.scale/2)
    return any(color(pic,c,x+j,edge_y+i)==WALL for j in [-2,0,2] for i in range(-3,4))


def model(c, name, expected, save=True):
    if save:
        c.key("Ctrl+S")
    raw=(c.project/"project.json").read_bytes()
    actual=json.loads(raw)
    (c.out/f"model-{name}.json").write_bytes(raw)
    c.record("whole-model", name=name, sha256=sha(raw), equal=actual==expected,
             active_nodes=actual["maps"][0]["records"]["allocations"]["nodes"],
             active_floors=actual["maps"][0]["records"]["floors"])
    assert actual==expected, f"{name}: full saved project differs (inspect model-{name}.json)"


def type_height(c,ui,ticks,enter=True):
    field=tuple(ui["field_px"])
    text=f"{ticks/100:.2f}"
    c.click(*field)
    c.key("Ctrl+A")
    for ch in text:
        c.key(ch)
    if enter:
        c.key("Enter")


def look(c,ui,name):
    c.move(c.size[0]//2,c.size[1]-3) # park on status bar, no hover outline
    c.capture(name)
    return c.pixels()


def observe(c,ui,anchor,role,ticks,name,colorized=False,extra=None):
    pic=look(c,ui,name)
    groups=defaultdict(set)
    details=[]
    wrong=[]
    cols={k:list(v) for k,v in COLUMNS.items()}
    if extra:
        cols[(extra["x"],extra["z"])]=[extra]
    active=band(ticks,role)
    for (x,z),floors in cols.items():
        f=selected(floors,ticks,role)
        fb=band(f["ticks"],role)
        center=point(anchor,c,x,z)
        actual=sample(pic,c,center)
        if colorized:
            expected="colored active" if fb==active else "colored ghost"
            groups[fb].add(actual)
            if actual == BACKGROUND:
                wrong.append((x,z,"floor absent in all-height mode",actual))
        else:
            expected=(FLOOR if fb==active else ABOVE if fb==active+1 else
                      BELOW if fb==active-1 else BACKGROUND)
            if actual!=expected:
                wrong.append((x,z,expected,actual))
        # The chosen visible column and authored North side are separate rules. Only
        # active-band authored sides are painted even in all-color mode.
        if not extra or (x,z)!=(extra["x"],extra["z"]):
            expected_wall=any(q["boundary_id"] is not None and band(q["ticks"],role)==active
                              for q in floors)
            actual_wall=wall_at(pic,c,center)
            if actual_wall!=expected_wall:
                wrong.append((x,z,"north-wall",expected_wall,actual_wall))
        details.append(dict(x=x,z=z,chosen_id=f["id"],level_ticks=f["ticks"],band=fb,
                            sample_px=center,expected=expected,actual_rgb=actual))
    if colorized:
        # Same band's palette colors must be equal across distinct levels. For trial's
        # five signed bands they also must not collapse into one color. We don't embed
        # or copy the production Hsva/color implementation.
        wrong.extend(("different colors in same band",n,sorted(v))
                     for n,v in groups.items() if len(v)!=1)
        if role=="trial" and len({next(iter(v)) for v in groups.values()})!=len(groups):
            wrong.append(("distinct whole bands collapsed", {n:list(v) for n,v in groups.items()}))
    c.record("pixels-observed",name=name,role=role,brush_ticks=ticks,
             expected_band=active,colorized=colorized,details=details,
             groups={n:list(v) for n,v in groups.items()},mismatches=wrong)
    assert not wrong, f"{name}: {wrong}; inspect PNG/trace, coordinate calibration, renderer; do not silently weaken or assume product failure."


def basis(c,role,key):
    loc=c.out.parent/f"normal-{role}-{key}"/"basis.json"
    if key=="1366x768-s1":
        loc=c.out.parent/f"grouped-{role}-{key}"/"basis.json"
    data=json.loads(loc.read_text())
    assert data["role"]==role and data["key"]==key and data["binary_sha256"]==c.result["editor_sha256"]
    return tuple(data["anchor_px"])


def run(c):
    role,key,ui=settings(c)
    require_args(c,{"--map":"1","--elevation":"0","--view":ORACLE["view"],
                    "--grid":"on","--generated-walls":"off","--color-elevations":"off"})
    assert c.result["project_sha256"]==ORACLE["fixture_sha256"]
    original=json.loads((c.project/"project.json").read_bytes())
    c.step("opening-map-calibration")
    pic=look(c,ui,"opening-band")
    anchor=anchor_from_picture(c,pic,ui)
    (c.out/"basis.json").write_text(json.dumps(
        dict(role=role,key=key,binary_sha256=c.result["editor_sha256"],anchor_px=anchor,
             paint_px=point(anchor,c,PAINT["x"],PAINT["z"]),view=ORACLE["view"]),indent=2)+"\n")
    c.record("calibrated-world",anchor_id=ANCHOR["id"],anchor_px=anchor,
             zoom_points=ZOOM,paint_px=point(anchor,c,PAINT["x"],PAINT["z"]))
    observe(c,ui,anchor,role,0,"zero-band")
    # Complete matched captures before save to avoid local path in status bar.
    for name,ticks in [("positive-half",50),("positive-after",51),("positive-six",60),
                       ("negative-after",-49),("negative-half",-50),("negative-before",-51)]:
        c.step("switch-"+name)
        type_height(c,ui,ticks)
        observe(c,ui,anchor,role,ticks,name)
    c.step("save-after-view-only-switches")
    model(c,"view-only",original)
    # Optional menu click path if reviewer verified the actual menu item pixels. Otherwise
    # use allcolors_steps.py on a separate real native window with --color-elevations on.
    if ui.get("verified_menu"):
        c.step("color-by-elevation-menu")
        c.click(*ui["view_menu_px"])
        c.capture("view-menu")
        c.click(*ui["color_menu_item_px"])
        c.key("Escape")
        observe(c,ui,anchor,role,-51,"color-all",True)
        c.click(*ui["view_menu_px"])
        c.click(*ui["color_menu_item_px"])
        c.key("Escape")
        observe(c,ui,anchor,role,-51,"color-restored")
        model(c,"view-only-color",original)
    c.step("type-.63-then-paint-first-press")
    c.key("Ctrl+F")
    type_height(c,ui,63,enter=False)
    observe(c,ui,anchor,role,63,"fine-draft")
    target=point(anchor,c,PAINT["x"],PAINT["z"])
    assert sample(c.pixels(),c,target)==BACKGROUND, ("paint target not empty",target)
    c.click(*target)
    extra=dict(id=PAINT["expected_id"],x=PAINT["x"],z=PAINT["z"],ticks=63)
    observe(c,ui,anchor,role,63,"painted",extra=extra)
    new=copy.deepcopy(original)
    records=new["maps"][0]["records"]
    records["allocations"]["nodes"]=PAINT["expected_id"]
    records["floors"].append([PAINT["expected_id"],dict(x=PAINT["x"],z=PAINT["z"],level_tenths=63)])
    model(c,"paint",new)
    c.step("undo-one-paint")
    c.key("Ctrl+Z")
    undo=copy.deepcopy(original)
    undo["maps"][0]["records"]["allocations"]["nodes"]=PAINT["expected_id"]
    model(c,"undo",undo)
    c.step("redo-same-id-and-exact-height")
    c.key("Ctrl+Y")
    model(c,"redo",new)
    c.record("reopen-input",relative_project="project",expected_id=PAINT["expected_id"],ticks=63)


def allcolors(c):
    role,key,ui=settings(c)
    require_args(c,{"--map":"1","--elevation":"6.3","--view":ORACLE["view"],
                    "--grid":"on","--generated-walls":"off","--color-elevations":"on"})
    assert c.result["project_sha256"]==ORACLE["fixture_sha256"]
    a=basis(c,role,key)
    c.step("color-all-independent-start")
    observe(c,ui,a,role,63,"all-height-precise",True)
    # Same groups under a different active band (ordinary input).
    type_height(c,ui,-50)
    observe(c,ui,a,role,-50,"all-height-negative",True)
    original=json.loads((HERE/"fixture"/"project.json").read_bytes())
    model(c,"all-color-no-edit",original)


def reopen(c):
    role,key,ui=settings(c)
    require_args(c,{"--map":"1","--elevation":"6.3","--view":ORACLE["view"],
                    "--grid":"on","--generated-walls":"off","--color-elevations":"off"})
    normal=c.out.parent/f"normal-{role}-{key}"
    expected=json.loads((normal/"model-redo.json").read_bytes())
    assert c.result["project_sha256"]==sha((normal/"project/project.json").read_bytes())
    c.step("new-process-reopens-precise-paint")
    model(c,"reopened",expected,save=False)
    a=basis(c,role,key)
    extra=dict(id=PAINT["expected_id"],x=PAINT["x"],z=PAINT["z"],ticks=63)
    observe(c,ui,a,role,63,"reopened",extra=extra)


def compare_case(c):
    """Optional native CLI fixed/Follow boundary witnesses; no UI-coordinate guessing."""
    role,key,ui=settings(c)
    require_args(c,{"--map":"1","--elevation":"0","--view":ORACLE["view"],
                    "--grid":"on","--generated-walls":"off","--color-elevations":"off",
                    "--compare":"2","--compare-opacity":"100","--compare-outline":"off"})
    args=c.options.editor_args
    offset=args[args.index("--compare-offset")+1]
    selected_band=args[args.index("--compare-band")+1]
    cases={
        ("0,0,0.1","follow"):(1,"offset_ticks_1"),
        ("0,0,-0.1","follow"):(-1,"offset_ticks_minus_1"),
        ("0,0,0.1","0"):(0,"fixed_band0"),
    }
    assert (offset,selected_band) in cases, (offset,selected_band)
    tick_shift,label=cases[offset,selected_band]
    assert c.result["project_sha256"]==ORACLE["fixture_sha256"]
    c.step("compare-visible-reference-at-exact-offset")
    picture=look(c,ui,"compare-"+label)
    anchor=anchor_from_picture(c,picture,ui)
    expected=(set(ORACLE["reference_follow_band0"][label]) if role=="trial" else
              {f["id"] for f in ORACLE["reference_floors"] if band(f["ticks"]+tick_shift,"base")==0})
    details=[]
    wrong=[]
    for f in ORACLE["reference_floors"]:
        pt=point(anchor,c,f["x"],f["z"])
        rgb=sample(picture,c,pt)
        visible=rgb!=BACKGROUND
        if visible!=(f["id"] in expected):
            wrong.append((f["id"],pt,rgb,f["id"] in expected))
        details.append(dict(id=f["id"],ticks=f["ticks"],px=pt,rgb=rgb,visible=visible,
                            expected=f["id"] in expected))
    c.record("reference-pixels",case=label,offset_legacy_levels=offset,role=role,
             expected_visible=sorted(expected),details=details,mismatches=wrong)
    assert not wrong, f"Reference {label} mismatched at {wrong}; inspect actual canvas / legend / coordinates."
    model(c,"compare-readonly",json.loads((HERE/"fixture/project.json").read_bytes()))
