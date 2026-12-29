"""Postprocess actual --tour frames (not execute the editor or a simulator).
Checks the route's logical actor, complete per-sample physical walk verdicts,
both-direction eye path and sampled vertical-step versus ramp behavior of the
right edge. Use only for the supplied original fixture's right Step/Ramp.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path
import runpy

INPUTS=[None,"left",11,10,"right","right",12,10]
IDS=[10,10,11,10,10,10,12,10]
X={10:1.0,11:-1.0,12:3.0}
Y={10:.075,11:.775,12:1.1} # authored ground metres at 250 mm per original unit
TOL=1e-6

def close(a,b):
    return all(abs(x-y)<=TOL for x,y in zip(a,b))


def assert_take(path, tool, mode):
    # Existing canonical helper validates all frame PNG CRCs, dimensions,
    # exact trace sidecar equality and static capture settings across the take.
    read_take=runpy.run_path(str(tool))["read_take"]
    _capture_key,trace=read_take(path)
    assert len(trace)==64
    assert trace[0]["seed"]==334
    assert trace[0]["verdict"]=="start" and trace[0]["edge"] is None
    for step, value in enumerate(INPUTS):
        chunk=trace[:1] if step==0 else trace[1+(step-1)*9:1+step*9]
        for frame in chunk:
            assert frame["step"]==step and frame["input"]==value and frame["seed"]==334
            assert frame["actor"]["node"]==IDS[step]
            pos=frame["actor"]["center_m"]
            assert abs(pos[0]-X[IDS[step]])<=TOL and abs(pos[2]-1.0)<=TOL
            assert pos[1]>=Y[IDS[step]]-TOL, "standing support below authored floor"
            eye=frame["camera"]["eye_m"]
            assert all(math.isfinite(n) for n in (*pos,*eye))
            assert abs(eye[2]-1)<=TOL and frame["cause"] is None
            if isinstance(value,int):
                assert frame["edge"]=={"kind":"walk","from":IDS[step-1],"to":IDS[step]}
                assert frame["verdict"]=="moved" and frame["collision"]=="walk" and frame["permission"] is True
            elif step:
                assert frame["verdict"]=="turned" and frame["edge"] is None
                assert frame["collision"] is None and frame["permission"] is None
        end=chunk[-1]
        x,y,z=end["actor"]["center_m"]
        assert close(end["camera"]["eye_m"],[x,y+1.65,z]), "camera does not arrive over standing anchor"
    def path_points(step):
        return [f["camera"]["eye_m"] for f in trace[(step-1)*9:step*9+1]]
    left_up,left_down=path_points(2),path_points(3)
    right_up,right_down=path_points(6),path_points(7)
    for ascending,descending in [(left_up,left_down),(right_up,right_down)]:
        assert all(close(a,b) for a,b in zip(ascending,reversed(descending))), "reverse path disagrees"
    assert all(b[0]>=a[0]-TOL and b[1]>=a[1]-TOL for a,b in zip(right_up,right_up[1:])), "right rise not monotone"
    vertical=[(a,b) for a,b in zip(right_up,right_up[1:]) if abs(b[0]-a[0])<=TOL and abs(b[1]-a[1])>TOL]
    diagonal=[(a,b) for a,b in zip(right_up,right_up[1:]) if abs(b[0]-a[0])>TOL and abs(b[1]-a[1])>TOL]
    if mode=="step":
        # 1.025 m rise at a 2 m cell; checked step climbs vertically at the
        # face minus half body width, x=1.75 m. Sampling yields >1 point on lift.
        assert vertical and all(abs(a[0]-1.75)<=TOL for a,b in vertical), "no sampled step lift at expected face"
    elif mode=="ramp":
        assert not vertical and len(diagonal)>=2, "expected ramp traversal, not a vertical step lift"
    else:
        raise AssertionError(mode)
    return trace,dict(frames=len(trace),verdicts=[trace[i*9]["verdict"] for i in range(1,8)],
        right_vertical_segments=len(vertical), right_diagonal_segments=len(diagonal),
        right_eye_m=right_up, trace_sha256=hashlib.sha256((path/"trace.jsonl").read_bytes()).hexdigest())


def signature(trace):
    return [{k:f[k] for k in ("step","sample","input","edge","collision","cause","permission","verdict")} | {"node":f["actor"]["node"]} for f in trace]


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("take",type=Path)
    p.add_argument("--record-tour-tool",required=True,type=Path)
    p.add_argument("--mode",required=True,choices=("step","ramp"))
    p.add_argument("--compare-step",type=Path,help="step take: same logical route, distinct support trajectory")
    args=p.parse_args()
    trace,summary=assert_take(args.take,args.record_tour_tool,args.mode)
    if args.compare_step:
        assert args.mode=="ramp"
        old,_=assert_take(args.compare_step,args.record_tour_tool,"step")
        assert signature(old)==signature(trace), "logical route/link verdict changed"
        assert any(not close(a["camera"]["eye_m"],b["camera"]["eye_m"]) for a,b in zip(old,trace) if a["step"]==6)
        summary["step_comparison"]="same logical route and directional links, different sampled right support path"
    print(json.dumps(summary,indent=2))

if __name__=="__main__":
    main()
