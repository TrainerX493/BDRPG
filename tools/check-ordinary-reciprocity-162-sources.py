"""Verify the exact OR-RC1 source candidate and receipt pins; never run Bend."""

from hashlib import sha256
from pathlib import Path
import re
from stat import S_ISDIR, S_ISREG
import sys


PACKAGE_DIR = "verification/ordinary-reciprocity-162"
PACKAGE = "PACKAGE.sha256"
METADATA = {
    "PROOF-SOURCES.sha256", "README.md", "proof.bend", "statements.bend",
    "REPLAY-RECEIPTS.json", "laws/LOCKS.sha256", "laws/OR-RC1.lock.tsv",
    "laws/OR-RC1.root-type.bendtt.txt", "laws/SPEC.md",
}
SIBLINGS = {
    "verification/connections.bend", "verification/ordinary-default-162/policy.bend",
}
SOURCES = SIBLINGS | {f"{PACKAGE_DIR}/{name}" for name in ("proof.bend", "statements.bend")}
TOOLCHAIN = "verification/toolchains/bend-2.0.41/evidence.json"
TOOLCHAIN_SHA256 = "2f56f0e954f0645e7c11c4998719db9262c5a92335688786ad7cb45f7be600a6"
LOCK_SHA256 = "4fc3d555290d25275597b738b54b8ee6115ac811fe117d63d3c117841c705da2"
TYPE_SHA256 = "ea6ebe929480ac51f37c72b42a2cd74a3340aa0bf513076580a22cac7dac7126"
MAX_BYTES = 64 * 1024
SHA256 = re.compile(r"[0-9a-f]{64}")
PIN_ROW = re.compile(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)")


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: OR-RC1: {message}")


def directory(path, label):
    require(S_ISDIR(path.lstat().st_mode), f"{label}: expected a regular directory")


def checked(path, digest, label):
    require(S_ISREG(path.lstat().st_mode), f"{label}: expected a regular file")
    with path.open("rb") as source:
        data = source.read(MAX_BYTES + 1)
    require(len(data) <= MAX_BYTES, f"{label}: file too large")
    require(sha256(data).hexdigest() == digest, f"{label}: wrong bytes")
    return data


def pins(data, label, expected):
    require(data.endswith(b"\n"), f"{label}: missing terminal LF")
    rows = {}
    for line in data[:-1].decode("ascii").split("\n"):
        match = PIN_ROW.fullmatch(line)
        require(match is not None, f"{label}: invalid pin row")
        digest, name = match.groups()
        require(name in expected and name not in rows,
                f"{label}: unexpected or duplicate pin {name}")
        rows[name] = digest
    require(rows.keys() == expected, f"{label}: missing pins")
    return rows


def inventory(package):
    files = set()
    pending = [package]
    while pending:
        for path in pending.pop().iterdir():
            name = path.relative_to(package).as_posix()
            mode = path.lstat().st_mode
            if S_ISDIR(mode):
                require(name == "laws", f"{name}: unexpected directory")
                pending.append(path)
            else:
                require(S_ISREG(mode), f"{name}: expected a regular file (no symlinks)")
                files.add(name)
    require(files == METADATA | {PACKAGE}, "unexpected or missing package members")


def verify(digest):
    require(SHA256.fullmatch(digest), "expected the reviewed package SHA-256 from Verify")
    root = Path(__file__).absolute().parents[1]
    package = root / PACKAGE_DIR
    for rel in (".", "verification", PACKAGE_DIR, f"{PACKAGE_DIR}/laws",
                "verification/ordinary-default-162", "verification/toolchains",
                "verification/toolchains/bend-2.0.41"):
        directory(root / rel, rel)
    inventory(package)

    manifest = pins(checked(package / PACKAGE, digest, PACKAGE), PACKAGE, METADATA)
    data = {name: checked(package / name, manifest[name], name) for name in sorted(METADATA)}
    sources = pins(data["PROOF-SOURCES.sha256"], "PROOF-SOURCES.sha256", SOURCES)
    for name in ("proof.bend", "statements.bend"):
        require(sources[f"{PACKAGE_DIR}/{name}"] == manifest[name],
                f"{name}: package and proof source pins disagree")
    for name in sorted(SIBLINGS):
        checked(root / name, sources[name], name)
    checked(root / TOOLCHAIN, TOOLCHAIN_SHA256, TOOLCHAIN)

    locks = pins(data["laws/LOCKS.sha256"], "laws/LOCKS.sha256", {"OR-RC1.lock.tsv"})
    require(locks["OR-RC1.lock.tsv"] == manifest["laws/OR-RC1.lock.tsv"] == LOCK_SHA256,
            "exact reviewed semantic lock pin differs")
    emitted_type = data["laws/OR-RC1.root-type.bendtt.txt"]
    require(emitted_type.endswith(b"\n") and sha256(emitted_type[:-1]).hexdigest() == TYPE_SHA256,
            "exact reviewed emitted Type differs")
    print("OR-RC1: exact source, closure, package, lock, Type and toolchain pins match (source only)")


if __name__ == "__main__":
    require(len(sys.argv) == 2, "supply only the package SHA-256 from Verify")
    try:
        verify(sys.argv[1])
    except (OSError, UnicodeError) as error:
        raise SystemExit(f"FAIL: OR-RC1: {error}") from None
