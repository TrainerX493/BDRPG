"""Check the exact #161 proof manifest and directory inventory, without Bend."""
import argparse
import hashlib
from pathlib import Path
import re


MANIFEST = "PROOF-SOURCES.sha256"
PROOF_PIN = "84a7395b85323f65ac9b0e7bc79c93a1556d0255ef044a325f2d8401e3a87795"
ENTRY = re.compile(r"([0-9a-f]{64})  ([a-zA-Z0-9_./-]+)")
SUPPORT_FILES = {MANIFEST, "README.md"}
DIRECTORIES = {"approved", "approved/sources"}


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: {message}")


def checked(path, digest):
    data = path.read_bytes()
    require(hashlib.sha256(data).hexdigest() == digest, f"{path.name}: wrong bytes")
    return data


def verify(package):
    require(package.is_dir() and not package.is_symlink(), "expected a regular package directory")
    files, directories = set(), set()
    for path in package.rglob("*"):
        name = path.relative_to(package).as_posix()
        require(not path.is_symlink(), f"{name}: symlinks are not allowed")
        if path.is_dir():
            directories.add(name)
        else:
            require(path.is_file(), f"{name}: expected a regular file")
            files.add(name)
    require(directories == DIRECTORIES, "unexpected package directories")
    require(MANIFEST in files, f"{MANIFEST}: missing file")

    pins = {}
    for line in checked(package / MANIFEST, PROOF_PIN).decode("ascii").splitlines():
        match = ENTRY.fullmatch(line)
        require(match is not None, f"{MANIFEST}: invalid entry")
        digest, name = match.groups()
        require(not {"", ".", ".."}.intersection(name.split("/")), f"{name}: invalid path")
        require(name not in pins, f"{name}: duplicate entry")
        pins[name] = digest
    require(len(pins) == 26, "expected 26 frozen input and proof files")

    expected = pins.keys() | SUPPORT_FILES
    require(files == expected, f"inventory differs: missing {sorted(expected - files)}, extra {sorted(files - expected)}")
    for name, digest in pins.items():
        checked(package / name, digest)
    print("Ordinary history #161: 26 pinned files; exact inventory and bytes match")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    verify(parser.parse_args().package)
