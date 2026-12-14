"""R1 #95 front-end literal limits: python3 -IB literals.py PATH_TO_2026-12-14-i95-contact."""
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

kit = Path(sys.argv[1])
sys.path.insert(0, str(kit / 'tests'))
import parity

def evaluate(x):
    # A wall spans [x,x+1] and a foot stands at x after translation by 0.
    # h=1 fixes the scale; adding a remote second box prevents translation.
    boxes = [(1,((x,x+1),(0,2),(0,1))), (2,((0,1),(0,2),(0,1)))]
    row, want = parity.case(boxes,[(x,0,0)],1,2,stand=True)
    assert want == '0:0:0:41' and f'{x}n' in row
    with TemporaryDirectory() as tmp:
        base = Path(tmp)
        for name in ('contact.bend','contact_spec.bend'):
            (base/name).write_bytes((kit/'unsigned'/name).read_bytes())
        (base/'input.bend').write_text(parity.DRIVER + row)
        proc = subprocess.run([Path(os.environ['BEND_HOME'])/'bin/bend','input.bend'],
                              cwd=base, capture_output=True, text=True, timeout=10)
        if not proc.returncode:
            assert proc.stdout == f'{want} {want}\n'
            return 'ok'
        return ' | '.join((proc.stderr or proc.stdout).splitlines()[:3])
for x in (2**31-1,2**31,2**32-2,2**32-1,2**32,2**32+1,2**44-1):
    print(x, evaluate(x), flush=True)
