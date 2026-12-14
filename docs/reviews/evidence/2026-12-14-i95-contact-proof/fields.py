"""#109 R1: python3 -IB fields.py KERNEL witnesses.bendtt proof.bendtt"""
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


def terms(text):
    prefixes = ("contact_3a_", "contact__spec_3a_", "List", "Maybe", "Bool", "Nat", "Cmp")
    return {block for block in text.strip().split("\n\n") if block.startswith(prefixes)}


def nat(i):
    return "(.Zero, ())" if i == 0 else f"(.Succ, ({nat(i - 1)}, ()))"


def blocked(fields):
    out = "()"
    for i in reversed(fields):
        out = f"({nat(i)}, {out})"
    return f"(.contact_3a_Blocked, {out})"


def check(path, site=None):
    run = subprocess.run([kernel, path], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         text=True, timeout=120)
    wanted = f"In {site}:" if site else "ALL PROOFS CHECK"
    assert run.returncode == int(bool(site)) and wanted in run.stdout.splitlines(), run.stdout
    print(f"Rejected at {site}" if site else f"Accepted {path.name}")


if not __debug__:
    raise SystemExit("Assertions required")
kernel, witnesses, proof = map(Path, sys.argv[1:])
text = witnesses.read_text()
assert sha256(witnesses.read_bytes()).hexdigest() == "85b17f61333b48b855c51ae8fe934dbf22072d432d024fa3245c1342281d1c48"
assert sha256(proof.read_bytes()).hexdigest() == "0ecbf614639afa4873fcfb353f24d15184c7d5c25620acfc6c2c03fe53c1b969"
assert len(terms(text)) == 59 and terms(text) == terms(proof.read_text())
print("59 common geometry and Base definitions identical")
check(proof)
check(witnesses)
with TemporaryDirectory() as tmp:
    bad = Path(tmp) / "wrong.bendtt"
    for site, want, wrong in [
        ("pauses", (4, 0, 1, 7), (3, 0, 1, 7)),
        ("up", (0, 2, 1, 7), (0, 1, 1, 7)),
        ("ascent", (0, 0, 1, 7), (0, 0, 3, 7)),
        ("inward", (0, 0, 0, 8), (0, 0, 0, 7)),
    ]:
        line, = [row for row in text.splitlines() if row.startswith(site + " : ")]
        assert line.count(blocked(want)) == 1
        bad.write_text(text.replace(line, line.replace(blocked(want), blocked(wrong))))
        check(bad, site)
