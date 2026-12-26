import json
from pathlib import Path
import subprocess


def run(check):
    project = json.loads((check.project / "project.json").read_text())
    floors = project["maps"][0]["records"]["floors"]
    scene = {3: "row", 5: "cross"}[len(floors)]

    check.step("paint at the authored elevation")
    if scene == "row":
        check.click(511, 406)
    check.click(608, 34)
    check.click(655 if scene == "row" else 583, 406)
    check.move(200, 210)
    check.key("Ctrl+S")
    check.capture("paint")
    check.key("Space")
    check.capture("start-walk")
    for stop in ["center", "east"]:
        check.key("Up")
        check.capture(stop)

    check.step("record the saved walk")
    recorder = check.options.editor.parents[3] / "tools/record-tour.py"
    script = Path(__file__).with_name(scene + ".json")
    subprocess.run(
        ["python3", recorder, check.project, script, check.out / "tour"], check=True
    )
