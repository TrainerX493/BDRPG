"""Use outside the checkout with the frozen earlier UI receipts."""
from pathlib import Path
from hashlib import sha256
import sys, subprocess
a, w = map(lambda x: Path(x).resolve(), sys.argv[1:])
assert not w.exists() and not w.is_relative_to(Path.cwd())
assert subprocess.check_output(['git','rev-parse','HEAD']).strip()==b'93214a759533bf41c9a6a41634b189c5d354b4a8'
f = a / 'r1g/independent-ui'
for line in (f/'SHA256SUMS').read_text().splitlines():
    digest, name = line.split("  ")
    assert sha256((f/name).read_bytes()).hexdigest()==digest
subprocess.run([sys.executable, '-I', f/'stage.py', a, w], check=True)
for name in ['Cargo.toml','Cargo.lock']:
    item = w/'desktop'/name
    item.write_text(item.read_text().replace('grade-g-independent-ui','grade-h-independent-ui'))
source = w/'desktop/src/workspace.rs'
s = source.read_text()
place = s.index("fn g_app(")
source.write_text(s[:place]+Path(__file__).with_name('independent.rs').read_text()+'\n'+s[place:])
