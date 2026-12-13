"""Run using the pinned Bend binary from a clean checkout. These are NOT Rust-adapter queries."""
from pathlib import Path
import subprocess, tempfile, shutil
with tempfile.TemporaryDirectory() as tmp:
    p=Path(tmp)
    for f in ('connections.bend','connection_parity.bend','heading_spec.bend'):
        shutil.copyfile(Path('verification') / f,p/f)
    original=(p/'connection_parity.bend').read_text()
    spec='import ./heading_spec.bend as H\n'+original.replace('C.request_heading(', 'H.heading_spec(')
    (p/'spec.bend').write_text(spec)
    for h,turn,expected in [(0,2**48-1,'31 -'),(1,2**48-2,'31 -'),(1,2**48-1,'0 0'),(1,1-2**48,'2 -')]:
        q=f'H edge {h} {turn} 0 0'
        (p/'query').write_text(q+'\n')
        for mode in ('connection_parity','spec'):
            got=subprocess.run(['bend',mode+'.bend','query'],cwd=tmp,text=True,capture_output=True,timeout=15)
            output=got.stdout+got.stderr
            if got.returncode!=0 and 'largest immediate' in output: result='overflows'
            elif got.returncode==0 and output.strip()=='edge '+expected: result=expected
            else: raise ValueError(q,output[-360:])
            print(q,mode,result)
