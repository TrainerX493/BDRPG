#!/bin/bash
set -euo pipefail
umask 077
test "$(git rev-parse HEAD)" = 73958d1ac9c7d2cc64c04b100cf22e28165a8de9
proof=$(realpath "$(dirname "$0")")
test ! -e "$proof/../native"
mkdir "$proof/../native"
work=$(realpath "$proof/../native")
bin="$PWD/desktop/target/release/bdrpg-editor"
sha256sum "$bin" | cut -d ' ' -f1
cd "$work"
python3 -I - <<'PY'
import pathlib,json
def lane(name,perch=False,smooth=True):
    path=pathlib.Path(name)
    path.mkdir()
    dims=dict(cell_mm=2000,wall_height_mm=3000,wall_thickness_mm=200,elevation_mm=250,door_width_mm=1200,door_height_mm=2200,step_mm=250,eye_mm=1650,body_height_mm=1800,body_width_mm=500,tread_min_mm=150)
    floors=[[n,dict(x=-2,z=n-6,level_tenths=-9+10*max(0,min(4,n-3)))] for n in range(1,10)]
    if perch:floors.append([10,dict(x=-5,z=-1,level_tenths=92)])
    boundaries=[dict(floor=10,side="east",boundary=dict(id=1,kind="opening"))] if perch else []
    layout=dict(subdivisions=4,last_surface_id=0,last_anchor_id=0,surfaces=[],anchors=[])
    alloc=dict(nodes=len(floors),boundaries=len(boundaries),transitions=0)
    spatial=dict(allocations=alloc,dimensions=dims,exterior_walls=True,stair_runs=[],layout=layout,smooth_uphill=[3,4,5,6] if smooth else [])
    records=dict(floors=floors,boundaries=boundaries,transitions=[],start=10 if perch else 1,spatial=spatial)
    data=dict(format="bendy-dungeon-project",project_version=1,last_map_id=1,maps=[dict(id=1,name="South slope",cardinal_version=3,records=records,metadata=None)],metadata=None)
    (path/"project.json").write_text(json.dumps(data,indent=2)+"\n")
    steps=["right"] if perch else (["right","right","right","left"]+list(range(2,10))+["right","right","right","left"]+list(range(8,0,-1)) if smooth else ["right","right",2,3,4,5])
    pathlib.Path(name+".json").write_text(json.dumps(dict(seed=348,steps=steps))+"\n")
lane("slope")
lane("steps",smooth=False)
lane("side",perch=True)
PY
sha256sum */project.json *.json > fixture.sha
rt=$(mktemp -d "$HOME/.cache/bdrpg/probe-r1d-g-XXXXXX")
export XDG_RUNTIME_DIR="$rt" HOME="$rt" WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 WLR_RENDERER=gles2 WLR_LIBINPUT_NO_DEVICES=1 WLR_NO_HARDWARE_CURSORS=1 XDG_SESSION_TYPE=wayland
unset SWAYSOCK DISPLAY WAYLAND_DISPLAY I3SOCK DBUS_SESSION_BUS_ADDRESS XAUTHORITY
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/intel_icd.json WGPU_BACKEND=vulkan
printf 'output * mode 1366x768\ndefault_border none\nxwayland disable\n' > "$rt/sw.conf"
sway -c "$rt/sw.conf" >sw.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true' EXIT
for i in {1..120}; do if test -S "$rt/wayland-1";then break;fi; sleep .05;done
test -S "$rt/wayland-1"
export WAYLAND_DISPLAY=wayland-1
for case in side steps slope; do
    timeout 120s "$bin" "$case" --size 1366x768 --scale 1.5 --color-elevations on --tour "$case.json" "$case-run" >"$case.log" 2>&1 || { tail -20 "$case.log";exit 1; }
done
sha256sum -c fixture.sha
sha256sum *-run/trace.jsonl side-run/0009.png steps-run/0018.png slope-run/{0015,0018,0021,0108,0126,0144}.png
python3 -I - <<'PY'
import pathlib,json,zlib
for name in ["slope","steps","side"]:
    frames=pathlib.Path(name+"-run")
    trace=[json.loads(x) for x in (frames/"trace.jsonl").read_text().splitlines()]
    tape=json.loads(pathlib.Path(name+".json").read_text())
    assert len(trace)==1+9*len(tape["steps"])
    support=lambda z: -.225+.125*min(8.,max(0.,z+5.+.25))
    count=0
    for i,f in enumerate(trace):
        node=f['actor']['node']
        assert f["frame"]==i and f["seed"]==348
        p=frames/f"{i:04}"
        sidecar=json.loads(p.with_suffix(".json").read_text())
        checksum=zlib.crc32(p.with_suffix(".png").read_bytes())
        assert str(sidecar["png_crc32"]) in [str(checksum),f"{checksum:08x}"],(sidecar.keys(),sidecar["png_crc32"],checksum)
        if type(f["input"])==int:
            assert node==f["input"] and f["verdict"]=="moved" and f["collision"]=="walk" and f["permission"]
            count+=1
        if name=="slope":
            x,y,z=f["camera"]["eye_m"]
            assert abs(y-1.65-support(z))<1e-10 and abs(x+3)<1e-12
            assert abs(f["actor"]["center_m"][1]-support(2*node-11))<1e-10
    print(name,len(trace),"frames verified,",count//9,"walks")
PY
