def run(check):
    check.step("inspect the middle floor after reopening")
    check.click(113, 63)
    check.move(200, 210)
    check.capture("outliner")
    check.click(581, 404)
    check.move(200, 210)
    check.capture("middle")
