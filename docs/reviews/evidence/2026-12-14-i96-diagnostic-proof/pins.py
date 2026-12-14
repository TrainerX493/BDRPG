"""Mutate one disposable copy at a time against the normal offline check."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory


def main():
    engine = Path("tools/check-bend-law.py").resolve(strict=True)
    _, contract, digest = sys.argv
    root = Path(contract)
    record = json.loads(root.read_text())
    source = Path(record["inputs"])

    with TemporaryDirectory() as scratch:
        folder = Path(scratch)
        for group in (root.parent, source):
            shutil.copytree(group, folder / group)

        def run(expected=""):
            result = subprocess.run([sys.executable, "-IB", engine, root, digest], cwd=folder,
                                    capture_output=True, text=True, timeout=15)
            if result.returncode != int(bool(expected)) or expected not in result.stderr:
                raise SystemExit(f"expected {expected or 'success'}; got {result}")

        run()
        files = [root, *(root.parent / name for name in record["proof"]),
                 source / "UNSIGNED.sha256", source / "README.md", *sorted(source.glob("*.bend"))]
        approved = (source / "UNSIGNED.sha256").read_text().splitlines()
        listed = {line.split("  ", 1)[1] for line in approved}
        for name in files:
            local = folder / name
            data = local.read_bytes()
            local.write_bytes(data + b"\n")
            if name.parent == source and name.suffix == ".bend" and name.name not in listed:
                run()
                print("Outside manifest (not staged):", name.name)
            else:
                run(f"FAIL: {name.name}: wrong bytes")
                print("Rejected", name.name)
            local.write_bytes(data)
        run()
        (folder / root.parent / "extra.bend").write_text("import Base\n")
        run("FAIL: proof module list")
        print("Rejected unlisted module")


if __name__ == "__main__":
    main()
