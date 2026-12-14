"""#95 R1b: python3 -IB witness.py PATH_TO_2026-12-14-i95-contact, BEND_HOME set."""
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

kit = Path(sys.argv[1])
sys.path.insert(0, str(kit/'tests'))
from contract import LOCAL, EXTERNAL, verify
from parity import replay, nat

home = Path(os.environ['BEND_HOME'])
model = kit / 'unsigned'
files = {key:(model/key).read_bytes() for key in LOCAL}
files.update({key:(home/key).read_bytes() for key in EXTERNAL})
manifest = (model/'UNSIGNED.sha256').read_bytes()
verify(manifest, files)

# h=2, H=3; first solid grazes x=2. Other two meet the descending foot
# simultaneously at y=4. Lower tag loses. Change only the vertical scale.
def descent(k, final):
    row = (f"    IO.write(row(M.Body{{1n,{3*k-1}n}}, "
           f"M.Solid{{3n,M.Point{{2n,0n,0n}},0n,{20*k}n,0n}} <> "
           f"M.Solid{{4294967295n,M.Point{{0n,{3*k}n,0n}},0n,{k}n,0n}} <> "
           f"M.Solid{{0n,M.Point{{1n,{4*k}n,1n}},0n,0n,0n}} <> Nil{{}}, "
           f"M.Route{{M.Point{{0n,{11*k}n,0n}}, M.Z{{0n}} <> M.Y{{{final*k}n}} <> Nil{{}}}}))\n")
    return row, "." if final == 4 else f"1:{7*k}:1:4294967295"

rows = [descent(k, final) for k in (1,3,7) for final in (2,4)]
replay(model, home, rows)
print("Descent after pause, Y scales 1, 3, 7:", [v for _,v in rows])
assert nat(2**32 - 1) == '4294967295n'
try:
    nat(2**32)
except ValueError as err:
    assert err.args == ('unsupported natural literal', 2**32)
else:
    raise AssertionError('over-limit literal accepted')

# Change the high-face distance, not the Boolean verdict.
bad = dict(files)
name = 'contact.bend'
bad[name] = bad[name].replace(b'Nat.sub(p, end)', b'Nat.sub(p, 1n+end)')
with TemporaryDirectory() as tmp:
    work = Path(tmp)
    for i in (1,2):
        if i == 2:
            # Make the specification merely call the candidate. Both now lie identically.
            name = 'contact_spec.bend'
            bad[name] = files[name].split(b'  match q:\n')[0] + b'  M.first(body, scene, q)\n'
        assert files['contact_law.bend'] == bad['contact_law.bend']
        try:
            verify(manifest, bad)
        except ValueError as err:
            assert err.args == (name,)
            print("Drift rejected:", name)
        else:
            raise AssertionError('lost helper')
        for helper in ('contact.bend','contact_spec.bend'):
            (work/helper).write_bytes(bad[helper])
        query, target = rows[0]
        wrong = "1:6:1:4294967295"
        try:
            replay(work, home, rows[:1])
        except ValueError as err:
            actual = wrong+' '+(target if i == 1 else wrong)
            assert err.args == ((0,query,target,actual),)
            print("External expected",target,"rejected",actual)
        else:
            raise AssertionError('bad distance accepted')
