"""Check the frozen coplanar proof package's file inventory and bytes, not its theorems."""
import argparse
import hashlib
from pathlib import Path
import re


MANIFESTS = {
    "APPROVAL-MANIFEST.sha256",
    "GENERATORS.sha256",
    "PROOF-CLOSURE.sha256",
    "PROOF-UNION.sha256",
    "PYTHON-REGEN-PIN.txt",
    "SUPPORT-162S-CANDIDATE.sha256",
}
ENTRY = re.compile(r"([0-9a-f]{64})  ([a-zA-Z0-9_./-]+)")


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: {message}")


def checked(path, expected):
    require(path.is_file(), f"{path.name}: missing file")
    data = path.read_bytes()
    require(hashlib.sha256(data).hexdigest() == expected, f"{path.name}: wrong bytes")
    return data


def manifest(path, expected):
    entries = {}
    for line in checked(path, expected).decode("ascii").splitlines():
        match = ENTRY.fullmatch(line)
        require(match is not None, f"{path.name}: invalid manifest entry")
        digest, name = match.groups()
        require(not {"", ".", ".."}.intersection(name.split("/")), f"{path.name}: invalid path {name}")
        require(name not in entries, f"{path.name}: duplicate path {name}")
        entries[name] = digest
    return entries


def combine(*manifests):
    result = {}
    for entries in manifests:
        for name, digest in entries.items():
            require(result.get(name, digest) == digest, f"{name}: conflicting pins")
            result[name] = digest
    return result


def verify(folder, expected):
    require(folder.is_dir() and not folder.is_symlink(), "expected a regular package directory")
    actual = set()
    for path in folder.rglob("*"):
        name = path.relative_to(folder).as_posix()
        require(not path.is_symlink(), f"{name}: symlinks are not allowed")
        if not path.is_dir():
            require(path.is_file(), f"{name}: expected a regular file")
            actual.add(name)

    package = manifest(folder / "PACKAGE.sha256", expected)
    require(package.keys() == MANIFESTS, "unexpected package manifest scope")
    approved = manifest(folder / "APPROVAL-MANIFEST.sha256", package["APPROVAL-MANIFEST.sha256"])
    support = manifest(folder / "SUPPORT-162S-CANDIDATE.sha256", package["SUPPORT-162S-CANDIDATE.sha256"])
    canonical = manifest(folder / "PROOF-CLOSURE.sha256", package["PROOF-CLOSURE.sha256"])
    union = manifest(folder / "PROOF-UNION.sha256", package["PROOF-UNION.sha256"])
    generators = manifest(folder / "GENERATORS.sha256", package["GENERATORS.sha256"])
    require((len(support), len(canonical), len(support.keys() & canonical.keys()), len(union))
            == (71, 74, 47, 98), "unexpected Bend source counts")
    require(union == combine(support, canonical), "union must match both root closures")
    statements = {name for name in approved if re.fullmatch(r"statements/[a-z0-9_]+[.]bend", name)}
    require(len(statements) == 11 and approved.keys() == statements | {"REVIEW.md", "TOOLCHAIN.sha256"},
            "unexpected R7 approval scope")
    require(statements <= union.keys(), "approved Bend source missing from proof union")

    pins = combine(package, approved, union, generators)
    allowed = pins.keys() | {"PACKAGE.sha256", "README.md"}
    require(actual == allowed, f"inventory differs: missing {sorted(allowed - actual)}, extra {sorted(actual - allowed)}")
    for name, digest in pins.items():
        checked(folder / name, digest)
    print("Coplanar R7: 11 approved Bend sources; 71 support / 74 canonical (98 unique); bytes match")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("digest", help="PACKAGE.sha256 digest pinned in tools/verify.sh")
    args = parser.parse_args()
    verify(args.package, args.digest)
