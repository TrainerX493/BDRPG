from pathlib import Path
import sys,subprocess
folder=Path(__file__).resolve().parent
archive,where=(Path(s).resolve() for s in sys.argv[1:])
subprocess.run([sys.executable,'-I',folder/'stage.py',archive,where],check=True)
for file in ('Cargo.toml','Cargo.lock'):
    p=where/'desktop'/file
    p.write_text(p.read_text().replace('grade-f1-reinspection-ui','grade-f1-geometry-ui'))
w=where/'desktop/src/workspace.rs'
body=w.read_text()
pos=body.index('fn drive(h:')
w.write_text(body[:pos]+(folder/'geometry.rs').read_text()+'\n'+body[pos:])
