"""python3 -IB panel_replay.py /path/to/disposable-archive (4e4c877 or d8960d6)."""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
REVISIONS = {
    "30932605f54f75a273416d6e492063dadbdd9c4b81cac8a0d3e54b35e3ba4635": "4e4c877",
    "2e9289486248b6bda4f3c432348f4df95392c5e030488289f2460285847a772c": "d8960d6",
}


def check_rows(output, before):
    cases = ("map", "hover/map", "hover-map", "panel/map", "map-panel", "panel-map",
             "panel-map-held", "split-release", "split-release-held")
    expected = []
    for old, new, floors in (("Erase", "Floor", 0), ("Floor", "Erase", 2)):
        for case in cases:
            bad = before and case in {"panel-map", "panel-map-held", "split-release"}
            edit = case in {"map", "hover/map", "hover-map"} or bad
            tool = new if case in {"panel/map", "map-panel", "split-release-held"} else old
            expected.append(
                f"{old}->{new} {case}: tool={tool} rev={2 if edit else 1} dirty={str(edit).lower()}"
                f" floors={floors if edit else 1} armed={str(bad and case.endswith('-held')).lower()}"
                f" ok={str(not bad).lower()}"
            )
    rows = re.findall(r"(?:Erase->Floor|Floor->Erase) [^\n]*: tool=[^\n]*", output)
    if rows != expected:
        sys.exit("Unexpected panel case, result or order. Expected all 18 observations.")
    return rows


def replay(root):
    desktop = root / "desktop"
    target = Path(os.environ.get("CARGO_TARGET_DIR", desktop / "target"))
    for p in (desktop / "src", target):
        if p.resolve() != p or any(os.path.lexists(d / ".git") for d in (p, *p.parents)):
            sys.exit("Use a clean disposable archive and absolute scratch target, not a checkout.")
    if target in (root, desktop, *root.parents) or desktop / "src" in (target, *target.parents):
        sys.exit("Use a separate build directory.")
    files = [desktop / "Cargo.lock", desktop / "Cargo.toml", *sorted((desktop / "src").glob("*.rs"))]
    data = {p.relative_to(desktop): p.read_bytes() for p in files}
    revision = REVISIONS.get(hashlib.sha256(b"".join(data.values())).hexdigest())
    if revision is None:
        sys.exit("Expected unmodified desktop sources from 4e4c877 or d8960d6.")
    probe = (HERE / "panel_release.rs").read_bytes()
    if hashlib.sha256(probe).hexdigest() != "e785832cea828d75841f827611a499b18af8fc8c23b58da86f501bce4e9bb3fa":
        sys.exit("Unexpected panel_release.rs.")
    data[Path("src/shortcuts.rs")] += b"\n" + probe
    # A disposable sibling keeps the locked desktop crate's relative dependencies intact.
    with tempfile.TemporaryDirectory(dir=root) as work:
        stage = Path(work)
        (stage / "src").mkdir()
        for path, body in data.items():
            (stage / path).write_bytes(body)
        env = dict(os.environ, TMPDIR=work, XDG_CONFIG_HOME=work + "/config",
                   CARGO_TERM_COLOR="never", RUST_BACKTRACE="0")
        env["CARGO_TARGET_DIR"] = str(target)
        env["CARGO_BUILD_JOBS"] = "1" if env.get("CARGO_BUILD_JOBS") == "1" else "2"
        run = subprocess.run(
            ["cargo", "test", "--locked", "--offline", "--release",
             "--manifest-path", str(stage / "Cargo.toml"), "--", "--exact",
             "shortcuts::panel_release_orders", "--nocapture", "--test-threads=1"],
            cwd=root, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    out = run.stdout
    before = revision == "4e4c877"
    result = "FAILED. 0 passed; 1 failed;" if before else "ok. 1 passed; 0 failed;"
    if (run.returncode != (101 if before else 0) or f"test result: {result}" not in out
            or ("panel order failures:" in out) != before):
        sys.exit(out + "\nUnexpected test outcome.")
    print(*check_rows(out, before), sep="\n")
    print(revision, "verified: 6 stale edits, 12 controls" if before else "verified: 18/18 passed")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    replay(Path(sys.argv[1]).resolve(strict=True))
