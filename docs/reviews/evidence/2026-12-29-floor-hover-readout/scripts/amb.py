def run(check):
    check.key('Ctrl+F')
    for label,x,y in [('near-step',564,359),('too-far',587,382),('ambiguous',564,405),('reverse',564,414),('stack',564,438),('missing',541,382)]:
        check.move(x,y)
        check.capture(label)
    check.click(659,34)
    check.move(564,405)
    check.capture('finish-ambiguous')
    check.move(564,414)
    check.capture('finish-opposite')
    check.move(587,382)
    check.capture('finish-too-far')
    assert (check.project/'project.json').read_bytes()==(check.options.project/'project.json').read_bytes()
