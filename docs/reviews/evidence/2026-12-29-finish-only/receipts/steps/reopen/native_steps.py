"""Provisional actual-native test steps for #334, NOT executed by planner.

Reviewer copies this script plus model_assert.py into scratch, pairs each copy
of the script with its same-stem .json calibration config. See PLAN.md; adapt
only to final owner decision and actual UI, preserving assertions and reporting
changes. No remote control, no timing guess for save. Coordinates are PHYSICAL
pixels derived afresh from native captures, never copied between candidates.
"""
import hashlib
import json
from pathlib import Path
import runpy

M = runpy.run_path(str(Path(__file__).with_name("model_assert.py")))


def run(check):
    config = json.loads(Path(check.options.steps).with_suffix(".json").read_text())
    mode = config["scenario"]
    candidate = config["candidate"]
    world = config["world"]
    # center of world (0.5,0.5), and physical px per world cell. Each mode may
    # need a fresh calibration if toolbar reflows; world points are never on ties.
    def point(x,z):
        cx,cy=world["center"]
        px=world["cell_px"]
        return round(cx+(x-.5)*px), round(cy+(z-.5)*px)
    def control(name):
        check.click(*config["controls"][name])
    def set_height(value):
        control("height")
        check.key("Ctrl+A")
        for k in value:
            check.key(k)
        check.key("Enter")
    def side(label, x,z, dx=0, dz=0):
        check.step(label)
        at=point(x,z)
        check.move(*at)
        check.capture(label+"-hover")
        if dx or dz:
            to=point(x+dx,z+dz)
            check.drag(*at,to[0]-at[0],to[1]-at[1])
        else:
            check.click(*at)
    def signature(path):
        st=path.stat()
        return (st.st_ino,st.st_mtime_ns,st.st_size)
    path=check.project/"project.json"
    original=M["read"](path)
    # Reviewer must pin the fixture bytes to the selected original or the exact
    # previous native snapshot for reopen. Never rewrite fixture in-place.
    original_sha=hashlib.sha256(path.read_bytes()).hexdigest()
    assert original_sha==config["initial_project_sha256"], "wrong fixture bytes"
    def saved(label, expected):
        check.step(label+"-save")
        before=signature(path)
        check.key("Ctrl+S")
        # The normal save uses replacement even if no edit was made; waiting for
        # a new inode/mtime proves a save occurred even on a claimed no-op.
        check.until(lambda:signature(path)!=before, 10, "project file replaced by save")
        digest=M["expect"](M["read"](path),expected,label)
        data=path.read_bytes()
        (check.out/(label+"-project.json")).write_bytes(data)
        check.record("saved-model-assertion",label=label,normalized_sha256=digest,
                     file_sha256=hashlib.sha256(data).hexdigest())
        check.move(*config["controls"]["neutral"])
        check.capture(label+"-saved")
    def undo(label, expected):
        check.step(label+"-undo")
        check.key("Ctrl+Z")
        saved(label,expected)
    def redo(label, expected):
        check.step(label+"-redo")
        check.key("Ctrl+Shift+Z")
        saved(label,expected)
    def setup():
        check.key("Ctrl+F")
        check.capture("before-toggle")
        if candidate:
            control("finish_only") # new option starts off; confirm actual label/default
        # The existing unchecked Steps / checked Ramps toggle starts on Steps.
        control("steps_ramps")
        check.capture("setup-ramp-mode")
    f=M["finish"]
    # Save/compare before any authoring gestures, not a reconstructed project.
    saved("initial",original)
    if mode=="main":
        setup()
        # Centre's EAST side inside its own cell, short actual drag repeats
        # within the same edge; no ambiguity and no crossing onto neighbour.
        side("centre-east-ramp",.88,.38,dz=.24)
        ramp=f(original,1,(10,12),"ramp")
        if not candidate:
            # Baseline ordinary Floor on the same actual target cannot isolate
            # the east connection: also repaints centre-west by #326.
            ramp=f(ramp,1,(10,11),"ramp")
        saved("ramp",ramp)
        if candidate:
            set_height("0.20")
            # No exact anchor in this cell. Must not move, create, or add history.
            side("wrong-exact-height",.88,.5)
            saved("wrong-height-noop",ramp)
        undo("undo-ramp",original)
        redo("redo-ramp",ramp)
        if candidate:
            set_height("0.44")
            control("steps_ramps") # choose Step now
            side("upper-west-step",1.12,.38,dz=.24)
            saved("step",original)
            undo("undo-step",ramp)
            redo("redo-step",original)
            # Exercise both finishes from both endpoints, not just the pair
            # that happened to be the reverse of the first stroke.
            control("steps_ramps")
            side("upper-west-ramp",1.12,.5)
            saved("upper-ramp",ramp)
            set_height("0.03")
            control("steps_ramps")
            side("centre-east-step",.88,.5)
            saved("centre-step",original)
            control("finish_only")
            control("steps_ramps")
            check.capture("ordinary-after-disable")
            side("ordinary-centre-east",.88,.5)
            both=f(ramp,1,(10,11),"ramp")
            saved("ordinary-both",both)
            undo("ordinary-undo",original)
            redo("ordinary-redo",both)
        return
    if mode=="base_wrong_height":
        assert not candidate
        setup()
        set_height("0.20")
        side("ordinary-floor-wrong-height",.88,.5)
        # Document baseline's legitimate existing #124 relocation only in this
        # disposable copy. Existing wall and IDs retained. Verify this expected
        # behavior against actual result, do not accept a broad changed diff.
        shifted=M["moved"](original,1,10,20)
        shifted=f(f(shifted,1,(10,12),"ramp"),1,(10,11),"ramp")
        saved("ordinary-floor-moved",shifted)
        undo("undo-move",original)
        return
    if mode=="unsupported":
        assert candidate
        setup()
        # View map 2, anchor .03. There is a perfectly valid north pair; invalid
        # targets must not paint that or cause any other edits or history steps.
        for label,x,z in [("too-far-east",.88,.5),("ambiguous-south",.5,.88),
                          ("missing-west",.12,.5),("absent-anchor",-.5,.5)]:
            side(label,x,z)
            saved(label+"-noop",original)
        undo("undo-after-noops-still-original",original)
        side("valid-north",.5,.12)
        valid=f(original,2,(100,104),"ramp")
        saved("north-ramp",valid)
        # Same finish repeated is also a no-op: shouldn't consume Undo.
        side("repeat-north",.5,.12)
        saved("repeat-noop",valid)
        undo("undo-north",original)
        redo("redo-north",valid)
        return
    if mode=="reopen_ramp":
        assert candidate
        # Config's fixture SHA is one exact previous saved native ramp snapshot.
        assert next(row for row in M["records"](original,1)["finishes"] if row[:2]==[10,12])[2]=="ramp"
        # verify real load and no persisted brush selection, then author Step
        # from upper endpoint and check exact original-ish geometry remains.
        check.key("Ctrl+F")
        check.capture("reopened-defaults")
        control("finish_only")
        side("reopened-upper-west-step",1.12,.5)
        step=f(original,1,(10,12),"step")
        saved("reopen-step",step)
        undo("reopen-undo-step",original)
        redo("reopen-redo-step",step)
        return
    raise AssertionError(f"unknown scenario {mode}")
