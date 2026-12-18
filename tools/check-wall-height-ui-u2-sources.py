"""Check the #160 Wall Height Apply UI proof package without Bend or Lean."""

import argparse
import hashlib
from pathlib import Path
import re
import stat


OWNER_MANIFEST = "PACKET.sha256"
OWNER_PIN = "3cc9420477b1a7a388d0f396496bbdb0161fc1d25ba4081842843eb2aa859d65"
DEPENDENCY_PIN = "789a62d542cebaedf7e97787d9d38c7c453331edd420f907283881d47505bc43"
PROOF_MANIFEST = "PROOF-SOURCES.sha256"
PROOF_PIN = "e8493c11d5f832961ee6ea1556701d1dc1a7afaa3f6123b50e3ba022be0a3163"

DECLARATION_FILES = {
    "b3_projection.bend",
    "signed_b3/approved/apply_contract.bend",
    "signed_b3/approved/apply_port.bend",
    "signed_b3/approved/apply_subject.bend",
    "ui_contract.bend",
    "ui_port.bend",
    "ui_subject.bend",
    "ui_witnesses.bend",
    "wall_height_apply_ui_u2.bend",
}
OWNER_FILES = DECLARATION_FILES | {
    "DEPENDENCIES.tsv",
    "MEANING.md",
    "approved_u2/APPLY-BRIDGE-U2.md",
    "approved_u2/DEPENDENCIES.tsv",
    "approved_u2/PACKET.sha256",
}
PROOF_FILES = DECLARATION_FILES | {
    "PROOF.bend",
    "conforms.bend",
    "gate.bend",
    "seam.bend",
    "signed_b3/decision.bend",
    "signed_b3/history.bend",
    "signed_b3/outcomes.bend",
    "state.bend",
    "witness_proofs.bend",
}
DIRECTORIES = {"approved_u2", "signed_b3", "signed_b3/approved"}
FILES = OWNER_FILES | PROOF_FILES | {OWNER_MANIFEST, PROOF_MANIFEST, "README.md"}
ROW = re.compile(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check_inventory(package):
    require(stat.S_ISDIR(package.lstat().st_mode), "expected a regular package directory")
    pending = [package]
    files, directories = set(), set()
    while pending:
        for path in sorted(pending.pop().iterdir()):
            name = path.relative_to(package).as_posix()
            mode = path.lstat().st_mode
            if name in DIRECTORIES:
                require(stat.S_ISDIR(mode), f"{name}: expected a regular directory")
                pending.append(path)
                directories.add(name)
            elif name in FILES:
                require(stat.S_ISREG(mode), f"{name}: expected a regular file")
                files.add(name)
            else:
                raise ValueError(f"{name}: unexpected package entry")
    missing = sorted((FILES - files) | (DIRECTORIES - directories))
    require(not missing, f"missing package entries: {missing}")


def checked(package, name, digest):
    data = (package / name).read_bytes()
    require(hashlib.sha256(data).hexdigest() == digest, f"{name}: wrong bytes")
    return data


def manifest_pins(package, manifest, root_pin, expected, prefix):
    data = checked(package, manifest, root_pin)
    pins = {}
    for line in data.decode("ascii").splitlines():
        match = ROW.fullmatch(line)
        require(match is not None, f"{manifest}: invalid hash row")
        digest, raw_name = match.groups()
        require(raw_name.startswith(prefix), f"{manifest}: unexpected path form")
        name = raw_name[len(prefix):]
        require(name in expected and name not in pins, f"{manifest}: unexpected or duplicate {name}")
        pins[name] = digest
    require(set(pins) == expected, f"{manifest}: incomplete member list")
    return pins


def verify(package):
    check_inventory(package)
    # Root hashes are checked before interpreting manifest paths. The dependency
    # TSV and written-scope packet are frozen data, not instructions for the gate.
    owner = manifest_pins(package, OWNER_MANIFEST, OWNER_PIN, OWNER_FILES, "")
    proof = manifest_pins(package, PROOF_MANIFEST, PROOF_PIN, PROOF_FILES, "./")
    require(owner["DEPENDENCIES.tsv"] == DEPENDENCY_PIN, "wrong approved dependency pin")
    for name in sorted(owner.keys() & proof.keys()):
        require(owner[name] == proof[name], f"{name}: owner and proof manifests disagree")
    for name, digest in sorted((owner | proof).items()):
        checked(package, name, digest)
    print("Wall Height Apply UI U2: exact owner and proof inventory and bytes match")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    try:
        verify(parser.parse_args().package)
    except (OSError, ValueError) as error:
        raise SystemExit(f"FAIL: {error}")
