"""#225 native scenarios. Usage: scenes.py SIDE SCENE [follow-up click x,y ...]"""
import json, sys, time
from drive225 import Run, HERE

PAINT, SAVE, CREATE = (620, 381), (426, 384), (448, 414)


def main(side, scene, *clicks):
    out = HERE / "runs" / f"{scene}-{side}"
    r = Run(out)
    seed = "seed-v3.json" if scene.startswith("copy") else "seed-legacy.json"
    result = {"side": side, "scene": scene, "seed": seed}
    try:
        r.open(HERE / f"editor-{side}", seed)
        r.frame("0-start")
        r.click(PAINT, "paint a floor")
        if scene.startswith("save-only"):
            r.key("s", ctrl=True)
        else:
            r.key("q", ctrl=True)
            r.frame("1-unsaved-prompt")
            r.click(SAVE, "Save")
            if scene.startswith("copy"):
                r.frame("2-copy-form")
                r.type("copy")
                r.click(CREATE, "Create copy")
        time.sleep(0.5)
        result["running_after_save"] = r.editor.poll() is None
        if result["running_after_save"]:
            r.frame("3-after-save")
        for i, at in enumerate(clicks, 4):
            x, y = map(int, at.split(","))
            r.click((x, y), f"follow-up {i}")
            time.sleep(0.5)
            result[f"running_after_click_{i}"] = r.editor.poll() is None
            if result[f"running_after_click_{i}"]:
                r.frame(f"{i}-after-click")
        result["running_at_end"] = r.alive()
        saved = out / "project" / "project.json"
        copy = out / "copy" / "project.json"
        result["project_floors"] = len(json.loads(saved.read_bytes())["maps"][0]["records"]["floors"])
        result["copy_exists"] = copy.is_file()
        if copy.is_file():
            result["copy_floors"] = len(json.loads(copy.read_bytes())["maps"][0]["records"]["floors"])
    finally:
        r.close()
    log = (out / f"editor-{side}.log").read_text(errors="replace")
    result["editor_log_mentions_sync"] = "could not confirm" in log
    (out / "result.json").write_text(json.dumps(result, indent=2))
    print(json.dumps(result))


if __name__ == "__main__":
    main(*sys.argv[1:])
