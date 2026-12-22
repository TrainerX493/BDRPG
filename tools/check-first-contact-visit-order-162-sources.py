"""Verify the reviewed FC-MIN1 / FC-SET1 source package; never run Bend."""

from hashlib import sha256
from pathlib import Path
import re
from stat import S_ISDIR, S_ISREG
import sys


PACKAGE_DIR = "verification/first-contact-visit-order-162"
PACKAGE = "PACKAGE.sha256"
METADATA = {
    "DECLARATION-SOURCES.sha256", "PROOF-SOURCES.sha256", "README.md",
    "subject.bend", "statements.bend", "order_proof.bend", "proof.bend",
    "REPLAY-RECEIPTS.json", "laws/FC-MIN1.lock.tsv", "laws/FC-MIN1.md",
    "laws/FC-MIN1.root-type.bendtt.txt", "laws/FC-SET1.lock.tsv",
    "laws/FC-SET1.md", "laws/FC-SET1.root-type.bendtt.txt",
    "laws/FORMAT.md", "laws/LOCKS.sha256",
}
DECLARATIONS = {"subject.bend", "statements.bend"}
SOURCES = DECLARATIONS | {"order_proof.bend", "proof.bend"}
PROOF_MANIFEST_SHA256 = "d126fda6191ee3df5534b71b29cb0104cb1db348f8c884674d8d7c15a7e3a597"
DECLARATION_MANIFEST_SHA256 = "c531b8ab227c10c38d5c40d7e6dccfeeea01abf866041c4ee7edf7dc2dff2c57"
TOOLCHAIN = "verification/toolchains/bend-2.0.41/evidence.json"
TOOLCHAIN_SHA256 = "2f56f0e954f0645e7c11c4998719db9262c5a92335688786ad7cb45f7be600a6"
LOCKS = {
    "FC-MIN1": (
        "3c542204e5c16f71476b48db6b9c75e509332e021ffd4c862a4dde1bfe659e5e",
        "7b0ea6abd0e53c9d12c8ee0aa04ffd7d8eb51398ddadcd94b38ab0b44ed0bfd4",
        "fd8383839f530fb011ec0a2cffd08c63505e53a7d2c994549985057805dd3d80",
    ),
    "FC-SET1": (
        "6e056a1faef6d8b1922bbe913a193d9a24cd6b390c595a5921a1b1e014b64a22",
        "7ecb1229e301e91941f227fedba2a00422ef0d891369819103528510a2d695c6",
        "868d3800913bfe8bca67f1f48698bb7c0e7f82f4c28d129d81e1612bf3ced87e",
    ),
}
MAX_BYTES = 64 * 1024
SHA256 = re.compile(r"[0-9a-f]{64}")
PIN_ROW = re.compile(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)")


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: FC-MIN1/FC-SET1: {message}")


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
    expected = METADATA | {PACKAGE}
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
                require(name in expected and name not in files,
                        f"{name}: unexpected or duplicate package member")
                files.add(name)
    require(files == expected, "unexpected or missing package members")


def verify(digest):
    require(SHA256.fullmatch(digest), "expected the reviewed package SHA-256 from Verify")
    root = Path(__file__).absolute().parents[1]
    package = root / PACKAGE_DIR
    for rel in (".", "verification", PACKAGE_DIR, f"{PACKAGE_DIR}/laws",
                "verification/toolchains", "verification/toolchains/bend-2.0.41"):
        directory(root / rel, rel)
    inventory(package)
    manifest = pins(checked(package / PACKAGE, digest, PACKAGE), PACKAGE, METADATA)
    data = {name: checked(package / name, manifest[name], name) for name in sorted(METADATA)}

    proof = "PROOF-SOURCES.sha256"
    decl = "DECLARATION-SOURCES.sha256"
    require(manifest[proof] == PROOF_MANIFEST_SHA256, "reviewed proof manifest differs")
    require(manifest[decl] == DECLARATION_MANIFEST_SHA256, "reviewed declaration manifest differs")
    sources = pins(data[proof], proof, {f"{PACKAGE_DIR}/{name}" for name in SOURCES})
    declarations = pins(data[decl], decl, {f"{PACKAGE_DIR}/{name}" for name in DECLARATIONS})
    for name in sorted(SOURCES):
        require(sources[f"{PACKAGE_DIR}/{name}"] == manifest[name],
                f"{name}: package and proof source pins disagree")
    for name in sorted(DECLARATIONS):
        require(declarations[f"{PACKAGE_DIR}/{name}"] == sources[f"{PACKAGE_DIR}/{name}"],
                f"{name}: declaration and proof source pins disagree")

    locks = pins(data["laws/LOCKS.sha256"], "laws/LOCKS.sha256",
                 {f"{name}.lock.tsv" for name in LOCKS})
    for name, (lock_hash, raw_type_hash, type_file_hash) in LOCKS.items():
        lock = f"{name}.lock.tsv"
        require(locks[lock] == manifest[f"laws/{lock}"] == lock_hash,
                f"{name}: exact reviewed semantic lock pin differs")
        type_file = f"laws/{name}.root-type.bendtt.txt"
        type_bytes = data[type_file]
        require(manifest[type_file] == type_file_hash
                and type_bytes.endswith(b"\n")
                and sha256(type_bytes[:-1]).hexdigest() == raw_type_hash,
                f"{name}: exact reviewed emitted Type differs")
    checked(root / TOOLCHAIN, TOOLCHAIN_SHA256, TOOLCHAIN)
    print("FC-MIN1/FC-SET1: exact package, source closures, locks, Types and toolchain pins match (source only)")


if __name__ == "__main__":
    require(len(sys.argv) == 2, "supply only the package SHA-256 from Verify")
    try:
        verify(sys.argv[1])
    except (OSError, UnicodeError) as error:
        raise SystemExit(f"FAIL: FC-MIN1/FC-SET1: {error}") from None
