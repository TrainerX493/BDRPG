import json
def run(check):
    check.step("Legacy flag with two uphill candidates, click on and back off")
    check.click(113,63)
    check.click(581,404)
    check.move(200,210)
    check.capture("initial")
    for name in ["on","off"]:
        check.click(1097,211)
        check.move(200,210)
        check.key("Ctrl+S")
        check.capture(name)
        print(json.loads((check.project/"project.json").read_text())["maps"][0]["records"].get("finishes"))
