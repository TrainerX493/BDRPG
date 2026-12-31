"""Private native-check.py --steps controller; operator calibrates from real screenshots."""
import hashlib
import json
import math
import time
from pathlib import Path

def run(c):
    directory = c.out
    project = c.project/'project.json'
    original = (c.options.project/'project.json').read_bytes()
    digest = hashlib.sha256(original).hexdigest()
    calibration = None
    held = None
    names = set()

    def verify():
        assert project.read_bytes() == original, 'copied project.json changed'
        assert c.drawn(), 'blank native window'

    def shot(name):
        assert name not in names and name.replace('-', '').replace('_', '').isalnum(), name
        names.add(name)
        time.sleep(.53)
        c.settle()
        verify()
        c.capture(name)
        c.record('model-at-capture', capture=name, sha256=digest)

    def point(x,z):
        assert calibration is not None, 'calibrate first'
        ox,oz = calibration['origin_px']
        zoom = calibration['cell_px']
        p = [round(ox+x*zoom), round(oz+z*zoom)]
        l,t,r,b = calibration['frame_px']
        assert l < p[0] < r and t < p[1] < b, f'world point is outside calibrated Map View: {p}'
        return p

    def dispatch(cmd):
        nonlocal calibration, held
        action,*args = cmd
        if action == 'calibrate':
            new = args[0]
            assert set(new) == {'origin_px','cell_px','frame_px','source_capture'}
            assert new['source_capture'] in names, 'calibration needs real capture'
            assert all(isinstance(v,(int,float)) and math.isfinite(v) for v in [*new['origin_px'],new['cell_px'],*new['frame_px']])
            l,t,r,b = new['frame_px']; w,h = c.size
            assert 0 <= l < r <= w and 0 <= t < b <= h and new['cell_px'] > 0
            calibration = new
            c.record('physical-calibration', **new)
        elif action == 'invalidate':
            calibration = None
        elif action == 'world':
            x,z,*rest = args
            p = point(x,z)
            if rest == ['right']:
                # Roundtrip ACKs are compositor acknowledgements, not proof
                # that the application processed the event at that instant.
                c.record('short-right',at=p)
                c.seat.move(p); time.sleep(.1)
                start = time.monotonic_ns()
                c.seat.button('right',True)
                c.record('short-right-down-ack',at=p)
                try:
                    time.sleep(.07)
                finally:
                    c.seat.button('right',False)
                duration = (time.monotonic_ns()-start)/1_000_000
                c.record('short-right-up-ack',at=p,elapsed_ms=duration)
                assert duration < 250, 'short right exceeded bounded press/ACK window; keep raw evidence'
                c.settle()
            else:
                c.click(*p,*rest)
        elif action == 'world-drag':
            assert held is None
            x,z,u,v,*rest = args
            p,q = point(x,z),point(u,v)
            c.drag(*p,q[0]-p[0],q[1]-p[1],*rest)
        elif action == 'world-down':
            assert held is None
            x,z,button = args
            assert button in ('left','right')
            p = point(x,z)
            c.record('mouse-down', at=p, button=button)
            c.seat.move(p); time.sleep(.1); c.seat.button(button,True); time.sleep(.1)
            held = button
        elif action == 'mouse-up':
            assert held is not None
            c.record('mouse-up',button=held)
            c.seat.button(held,False); held = None
            c.settle()
        elif action == 'shot':
            shot(*args)
        elif action in ('click','move','drag','wheel','key'):
            assert held is None or action == 'key' or action == 'move', 'nested pointer gesture'
            getattr(c,action)(*args)
            if action == 'wheel' or (action == 'drag' and len(args)>4 and args[4]=='middle'):
                calibration = None
        else:
            raise AssertionError(f'unknown native plan action {action}')
        c.record('plan-ack', action=action, args=args)
        assert project.read_bytes() == original

    c.step('physical calibration')
    shot('calibration')
    try:
        for n in range(80):
            path = directory/f'input-{n:02d}.json'
            c.until(path.is_file, 300, 'next operator packet')
            packet = json.loads(path.read_text())
            assert set(packet) == {'step','actions'} and isinstance(packet['step'],str)
            c.step(packet['step'])
            c.record('plan-packet', packet=n, sha256=hashlib.sha256(path.read_bytes()).hexdigest())
            actions = packet['actions']
            assert actions and isinstance(actions,list)
            for index,cmd in enumerate(actions):
                if cmd == ['done']:
                    assert held is None and index == len(actions)-1
                    verify()
                    c.record('final-model',sha256=digest)
                    (directory/f'ack-{n:02d}').touch(exist_ok=False)
                    return
                dispatch(cmd)
            (directory/f'ack-{n:02d}').touch(exist_ok=False)
        raise AssertionError('operator packet limit')
    finally:
        if held is not None:
            c.seat.button(held,False)
