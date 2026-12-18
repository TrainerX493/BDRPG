"""Check the frozen #162 four-way source package, not its Bend theorems."""
import argparse
import hashlib
from pathlib import Path
import re
from stat import S_ISREG


PACKAGE = "PACKAGE.sha256"
SOURCES = "BEND-SOURCES.sha256"
TOOLCHAIN = "TOOLCHAIN.sha256"
BEND_FILES = {
    "axis_bridge.bend", "commit_from_bucket.bend", "emit_bucket.bend",
    "full_proof.bend", "identity_helpers.bend", "index_link.bend",
    "nat_cardinal.bend", "port.bend", "reference.bend", "row_table.bend",
    "site_offers.bend", "source_head.bend", "statements.bend", "subject.bend",
    "table_exact.bend", "witnesses.bend",
}
ENTRY = re.compile(r"([0-9a-f]{64})  ([a-zA-Z0-9_./-]+)")
SHA256 = re.compile(r"[0-9a-f]{64}")
MAX_PINNED_BYTES = 64 * 1024


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: {message}")


def checked(path, digest):
    with path.open("rb") as source:
        data = source.read(MAX_PINNED_BYTES + 1)
    require(len(data) <= MAX_PINNED_BYTES, f"{path.name}: file too large")
    require(hashlib.sha256(data).hexdigest() == digest, f"{path.name}: wrong bytes")
    return data


def pins(data, label, allowed):
    entries = {}
    for line in data.decode("ascii").splitlines():
        match = ENTRY.fullmatch(line)
        require(match is not None, f"{label}: invalid row")
        digest, name = match.groups()
        require(name in allowed, f"{label}: unexpected path {name}")
        require(name not in entries, f"{label}: duplicate path {name}")
        entries[name] = digest
    require(entries.keys() == allowed, f"{label}: incomplete path set")
    return entries


def verify(package, digest):
    require(SHA256.fullmatch(digest) is not None, "expected a lowercase SHA-256 package pin")
    require(not package.is_symlink() and package.is_dir(), "expected a regular package directory")
    expected = BEND_FILES | {PACKAGE, SOURCES, TOOLCHAIN, "README.md"}
    actual = set()
    for member in package.iterdir():
        require(S_ISREG(member.lstat().st_mode), f"{member.name}: expected a regular file (no symlinks)")
        actual.add(member.name)
    require(
        actual == expected,
        f"inventory differs: missing {sorted(expected - actual)}, extra {sorted(actual - expected)}",
    )

    package_pins = pins(checked(package / PACKAGE, digest), PACKAGE, {SOURCES, TOOLCHAIN})
    # Keep the original source rows with their literal "./" spelling. Only
    # allowed flat basenames can get through this check or be opened below.
    source_pins = pins(
        checked(package / SOURCES, package_pins[SOURCES]),
        SOURCES,
        {"./" + name for name in BEND_FILES},
    )
    for name, source_digest in source_pins.items():
        checked(package / name[2:], source_digest)
    checked(package / TOOLCHAIN, package_pins[TOOLCHAIN])
    print(
        "Ordinary four-way #162: exact package path inventory; "
        "pinned source and lock bytes match (16 Bend sources)"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("digest", help="SHA-256 of PACKAGE.sha256 pinned in tools/verify.sh")
    args = parser.parse_args()
    try:
        verify(args.package, args.digest)
    except (OSError, UnicodeError) as error:
        raise SystemExit(f"FAIL: {error}") from None
