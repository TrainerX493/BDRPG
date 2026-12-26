import json, time
def run(check):
    check.step("repaint three exact Floor targets as one drag")
    check.click(608,34)
    check.move(511,406)
    check.capture("before")
    check.seat.button("left",True)
    time.sleep(0.2)
    for x in range(511,656,12):
        check.seat.move((x,406))
        time.sleep(0.05)
    check.settle()
    check.capture("during")
    check.seat.button("left",False)
    check.settle()
    check.key("Ctrl+S")
    check.capture("after")
    print(json.loads((check.project/"project.json").read_text())["maps"][0]["records"].get("finishes"))
