import time
def run(check):
    def double(y):
        check.move(80,y)
        for i in range(2):
            check.record('click',at=[80,y],button='left')
            check.seat.button('left',True)
            time.sleep(.07)
            check.seat.button('left',False)
            time.sleep(.08)
        check.settle()
    check.key('Ctrl+F')
    check.move(586,382)
    check.capture('before')
    double(121)
    check.capture('opened')
    check.move(564,393)
    check.capture('other')
    double(100)
    check.capture('return')
    check.move(586,393)
    check.capture('restored')
    assert (check.project/'project.json').read_bytes()==(check.options.project/'project.json').read_bytes()
