"""Check the #160 Wall Height Apply proof package without Bend or Lean."""
import argparse
import hashlib
from pathlib import Path
import re


PROOF_MANIFEST = "PROOF-SOURCES.sha256"
PROOF_PIN = "27a14247df76760d368c8c1e40aaf5b12e0aa2b32bb0428dd344e2ebaf6478d1"
APPROVAL_MANIFEST = "approved/dependency-manifest.txt"
APPROVAL_PIN = "ebef929cba2a66ec6ddc694aee6c8c02a5a955ab19216167f61368dd67049a76"
PROOF_FILES = {
    "PROOF.bend", "decision.bend", "history.bend", "outcomes.bend",
    "approved/wall_height_apply_160.bend", "approved/apply_port.bend",
    "approved/apply_subject.bend", "approved/apply_contract.bend",
}
APPROVED_ROLES = {
    "wall_height_apply_160.bend": "NORMATIVE-TYPE",
    "apply_port.bend": "NORMATIVE-TRANSITIVE",
    "apply_subject.bend": "NORMATIVE-TRANSITIVE",
    "apply_contract.bend": "NORMATIVE-TRANSITIVE",
    "MEANING.md": "NORMATIVE-INTERPRETATION",
    "SOURCE-AUDIT.md": "REVIEW-AID",
    "declaration-check.log": "DECLARATION-CHECK",
}
CONTEXT_ROLES = {"STDLIB-PIN", "TOOLCHAIN-PIN", "PROVENANCE"}
SHA256 = re.compile(r"[0-9a-f]{64}")
PROOF_ROW = re.compile(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)")


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: {message}")


def checked(path, digest):
    data = path.read_bytes()
    require(hashlib.sha256(data).hexdigest() == digest, f"{path.name}: wrong bytes")
    return data


def check_inventory(package, expected_files):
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
    require(directories == {"approved"}, "unexpected package directories")
    require(
        files == expected_files,
        f"inventory differs: missing {sorted(expected_files - files)}, extra {sorted(files - expected_files)}",
    )


def proof_pins(data):
    pins = {}
    for line in data.decode("ascii").splitlines():
        match = PROOF_ROW.fullmatch(line)
        require(match is not None, f"{PROOF_MANIFEST}: invalid entry")
        digest, name = match.groups()
        require(name in PROOF_FILES and name not in pins, f"{name}: unexpected or duplicate proof entry")
        pins[name] = digest
    require(pins.keys() == PROOF_FILES, f"{PROOF_MANIFEST}: incomplete source list")
    return pins


def approved_pins(data):
    pins = {}
    for line in data.decode("utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        fields = line.split("\t")
        require(
            len(fields) == 3 and SHA256.fullmatch(fields[1]) is not None,
            f"{APPROVAL_MANIFEST}: invalid entry",
        )
        role, digest, name = fields
        if role in CONTEXT_ROLES:
            # The manifest root pins these descriptions; they are not local paths.
            continue
        require(
            APPROVED_ROLES.get(name) == role and name not in pins,
            f"{name}: unexpected or duplicate approved entry",
        )
        pins[name] = digest
    require(pins.keys() == APPROVED_ROLES.keys(), f"{APPROVAL_MANIFEST}: incomplete local list")
    return {f"approved/{name}": digest for name, digest in pins.items()}


def verify(package):
    approved_files = {f"approved/{name}" for name in APPROVED_ROLES}
    check_inventory(package, PROOF_FILES | approved_files | {PROOF_MANIFEST, APPROVAL_MANIFEST, "README.md"})
    proof = proof_pins(checked(package / PROOF_MANIFEST, PROOF_PIN))
    approved = approved_pins(checked(package / APPROVAL_MANIFEST, APPROVAL_PIN))
    for name in sorted(proof.keys() & approved.keys()):
        require(proof[name] == approved[name], f"{name}: manifests disagree")
    pinned = {**proof, **approved}
    for name, digest in sorted(pinned.items()):
        checked(package / name, digest)
    print(f"Wall Height Apply #160: {len(pinned)} pinned members plus two manifest roots; exact inventory and bytes match")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    verify(parser.parse_args().package)
