"""Exercise the offline source pins using only disposable corruptions. Run from repo root."""
from pathlib import Path
import shutil
import subprocess
import tempfile


def verify(folder, file):
    target = folder / "verification" / file
    original = target.read_bytes()
    try:
        target.write_bytes(original + b"\n")
        test = subprocess.run(["bash", "tools/verify.sh"], cwd=folder, capture_output=True, text=True)
        message = test.stdout + test.stderr
        if test.returncode != 1 or file + ": FAILED" not in message.splitlines() or (
            "verify: FAILED at step: Bend connection proof sources" not in message.splitlines()
        ):
            raise SystemExit(f"unrecognized failure: {file}\n{message}")
        print(file, "rejected")
    finally:
        target.write_bytes(original)


def main():
    with tempfile.TemporaryDirectory(prefix="proof-pins-") as scratch:
        folder = Path(scratch)
        (folder / "tools").mkdir()
        shutil.copy("tools/verify.sh", folder / "tools")
        shutil.copy("rust-toolchain.toml", folder)
        shutil.copytree("verification", folder / "verification")
        names = ["plan.sha256", "heading.sha256", "connection-proofs.sha256"]
        names.extend(sorted(p.name for family in ["heading", "plan"]
                            for p in (folder / "verification").glob(family + "_*.bend")))
        if len(names) != 24:
            raise SystemExit("Unexpected proof file count")
        for name in names:
            verify(folder, name)


if __name__ == "__main__":
    main()
