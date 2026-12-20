"""Check the fixed PW1 source package and its pins; do not run Bend."""

import hashlib
from pathlib import Path
import re
from stat import S_ISDIR, S_ISREG
import sys


PACKAGE = "PACKAGE.sha256"
SOURCES = "PROOF-SOURCES.sha256"
LOCKS = "laws/LOCKS.sha256"
METADATA = {
    "EMITTED-ROOTS.tsv", "IMPORT-GRAPH.tsv", SOURCES, "README.md",
    "ROOTS.tsv", "TOOLCHAIN.sha256", LOCKS, "laws/SPEC.md",
}
LOCK_NAMES = {"PW1-H.lock.tsv", "PW1-M.lock.tsv"}
SOURCE_DIRS = {"laws", "model", "model/prior_r3"}
SOURCE_PATH = re.compile(r"model/(?:prior_r3/)?[a-z][a-z0-9_]*\.bend")
SHA256 = re.compile(r"[0-9a-f]{64}")
PIN_ROW = re.compile(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)")
MAX_BYTES = 64 * 1024


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: PW1: {message}")


def inventory(package):
    files = set()
    pending = [package]
    while pending:
        for path in pending.pop().iterdir():
            name = path.relative_to(package).as_posix()
            mode = path.lstat().st_mode
            if S_ISDIR(mode):
                require(name in SOURCE_DIRS, f"{name}: unexpected directory")
                pending.append(path)
            else:
                require(S_ISREG(mode), f"{name}: expected a regular file (no symlinks)")
                files.add(name)
    return files


def checked(package, name, digest):
    path = package / name
    require(S_ISREG(path.lstat().st_mode), f"{name}: expected a regular file")
    with path.open("rb") as source:
        data = source.read(MAX_BYTES + 1)
    require(len(data) <= MAX_BYTES, f"{name}: file too large")
    require(hashlib.sha256(data).hexdigest() == digest, f"{name}: wrong bytes")
    return data


def pins(data, label):
    rows = {}
    require(data.endswith(b"\n"), f"{label}: missing terminal LF")
    for line in data[:-1].decode("ascii").split("\n"):
        match = PIN_ROW.fullmatch(line)
        require(match is not None, f"{label}: invalid pin row")
        digest, name = match.groups()
        require(name not in rows, f"{label}: duplicate pin for {name}")
        rows[name] = digest
    return rows


def verify(digest):
    require(SHA256.fullmatch(digest), "expected the lowercase SHA-256 pin from Verify")
    verification = Path(__file__).resolve().parents[1] / "verification"
    package = verification / "portal-walk-162"
    for path in (verification, package):
        require(S_ISDIR(path.lstat().st_mode), f"{path.name}: expected a regular directory")
    actual = inventory(package)

    metadata = pins(checked(package, PACKAGE, digest), PACKAGE)
    require(metadata.keys() == METADATA, "unexpected or missing package metadata pins")
    data = {name: checked(package, name, metadata[name]) for name in sorted(metadata)}

    sources = pins(data[SOURCES], SOURCES)
    require(len(sources) == 39 and all(SOURCE_PATH.fullmatch(name) for name in sources),
            "expected exactly 39 pinned Bend sources under model/")
    locks = pins(data[LOCKS], LOCKS)
    require(locks.keys() == LOCK_NAMES, "expected the two exact PW1 lock members")

    expected = METADATA | {PACKAGE} | set(sources) | {f"laws/{name}" for name in locks}
    require(actual == expected,
            f"inventory differs: missing {sorted(expected - actual)}, extra {sorted(actual - expected)}")
    for name, source_digest in sources.items():
        checked(package, name, source_digest)
    for name, lock_digest in locks.items():
        checked(package, f"laws/{name}", lock_digest)

    print("PW1: exact package inventory and pinned bytes (39 Bend sources, 2 meaning locks)")


if __name__ == "__main__":
    require(len(sys.argv) == 2, "supply only the SHA-256 pin from Verify (no path argument)")
    try:
        verify(sys.argv[1])
    except (OSError, UnicodeError) as error:
        raise SystemExit(f"FAIL: PW1: {error}") from None
