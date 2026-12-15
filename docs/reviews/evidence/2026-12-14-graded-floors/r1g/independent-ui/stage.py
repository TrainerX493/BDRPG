"""Stage disposable #111 R1g harness; never point at a real desktop or project."""
from pathlib import Path
from hashlib import sha256
import sys, subprocess
p = Path(__file__).resolve().parent
a, w = map(lambda x: Path(x).resolve(), sys.argv[1:])
assert not w.exists() and not w.is_relative_to(Path.cwd())
for line in (a/'r1f/independent-ui/SHA256SUMS').read_text().splitlines():
    digest, name = line.split("  ")
    assert sha256((a/'r1f/independent-ui'/name).read_bytes()).hexdigest()==digest
subprocess.run([sys.executable, '-I', a/'r1f/independent-ui/stage.py', a, w], check=True)
for name in ['Cargo.toml','Cargo.lock']:
    item = w/'desktop'/name
    item.write_text(item.read_text().replace('grade-f1-reinspection-ui','grade-g-independent-ui'))
source = w/'desktop/src/workspace.rs'
s = source.read_text()
place = s.index("fn drive(h:")
source.write_text(s[:place]+(p/'extra.rs').read_text()+'\n'+s[place:])
