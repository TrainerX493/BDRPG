def run(check):
    check.key('Ctrl+F')
    check.move(564,430)
    check.capture('reopened')
    check.move(564,417)
    check.capture('north')
    check.move(564,384)
    check.capture('south')
    assert (check.project/'project.json').read_bytes()==(check.options.project/'project.json').read_bytes()
