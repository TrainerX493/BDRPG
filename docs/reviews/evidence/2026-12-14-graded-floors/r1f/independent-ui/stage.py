"""Run at a clean checkout root. Supply the archived review-evidence folder and a fresh scratch path."""
from pathlib import Path
import sys
import subprocess
import hashlib
archive, scratch = (Path(item).resolve() for item in sys.argv[1:])
frozen = archive / "r1e/input"
old = archive / "r1e/independent-ui"
new = archive / "r1f/keyboard"
for folder in (frozen, old, new):
    for line in (folder / "SHA256SUMS").read_text().splitlines():
        sha, name = line.split("  ")
        assert hashlib.sha256((folder / name).read_bytes()).hexdigest() == sha
subprocess.run([sys.executable, "-I", new / "stage.py", frozen, old, scratch], check=True)
for item in ("Cargo.toml", "Cargo.lock"):
    file = scratch / "desktop" / item
    file.write_text(file.read_text().replace('name = "grade-keyboard-f1"', 'name = "grade-f1-reinspection-ui"'))
ws = scratch / "desktop/src/workspace.rs"
original = ws.read_text()
start = original.index("fn drive(h:")
controls = Path(__file__).with_name("independent.rs").read_text()
ws.write_text(original[:start] + controls + "\n" + original[start:])
