"""Check the frozen shared typed history sources without running Bend or Lean."""

import argparse
import hashlib
from pathlib import Path
import re
import stat


PACKAGE = "verification/typed-height-history-r2"
PACKET = "PACKET.sha256"
PROOF = "PROOF-SOURCES.sha256"
APPROVAL_PIN = "800ddbd6e4b4fcb9f5f113002243ed663cce70c9c8a75e7caace55203f63398a"
APPROVAL_MEMBERS = {
    "APPROVED-SCOPE.md",
    "APPROVED-SCOPE-DEPS.tsv",
    "DECLARATION-REVIEW.md",
    "NON-VACUITY.md",
    "SOURCE-PINS.tsv",
}
APPROVED_MODELS = {
    f"{PACKAGE}/{name}.bend"
    for name in ("admission", "books", "common", "composition", "declaration", "reference")
}
APPROVED_MODELS |= {
    f"verification/ordinary-history-161/approved/sources/{name}.bend"
    for name in ("bound_cursor_candidate", "component_contract", "ordered_cursor_prefix", "reference_boundary")
}
APPROVED_MODELS |= {
    "verification/wall-height-160/approved/apply_port.bend",
    "verification/wall-height-160/approved/apply_subject.bend",
}
ENTRY = f"{PACKAGE}/proof-shared-episode-entry.bend"
SHA256 = re.compile(r"[0-9a-f]{64}")
ROW = re.compile(r"([0-9a-f]{64})  ([A-Za-z0-9_./-]+)")
MAX_MANIFEST_BYTES = 8192


def require(condition, message):
    if not condition:
        raise ValueError(message)


def inventory(directory, regular, directories=frozenset()):
    require(stat.S_ISDIR(directory.lstat().st_mode), f"{directory.name}: expected a regular directory")
    actual = {path.name: path.lstat().st_mode for path in directory.iterdir()}
    expected = regular | directories
    require(
        actual.keys() == expected,
        f"{directory.name}: inventory differs: missing {sorted(expected - actual.keys())}, "
        f"extra {sorted(actual.keys() - expected)}",
    )
    for name, mode in sorted(actual.items()):
        right_kind = stat.S_ISDIR if name in directories else stat.S_ISREG
        require(right_kind(mode), f"{directory.name}/{name}: wrong member type")


def pins(path, expected_digest):
    require(stat.S_ISREG(path.lstat().st_mode), f"{path.name}: expected a regular manifest")
    with path.open("rb") as source:
        data = source.read(MAX_MANIFEST_BYTES + 1)
    require(len(data) <= MAX_MANIFEST_BYTES, f"{path.name}: manifest too large")
    require(hashlib.sha256(data).hexdigest() == expected_digest, f"{path.name}: wrong bytes")
    entries = {}
    for line in data.decode("ascii").splitlines():
        match = ROW.fullmatch(line)
        require(match is not None, f"{path.name}: invalid hash row")
        digest, name = match.groups()
        require(not {"", ".", ".."}.intersection(name.split("/")), f"{path.name}: invalid path")
        require(name not in entries, f"{path.name}: duplicate path {name}")
        entries[name] = digest
    return entries


def checked(root, name, expected_digest):
    # The only non-local files checked are the approved sibling model imports.
    path = root
    parts = name.split("/")
    for directory in parts[:-1]:
        path /= directory
        require(stat.S_ISDIR(path.lstat().st_mode), f"{name}: expected regular parent directories")
    path /= parts[-1]
    require(stat.S_ISREG(path.lstat().st_mode), f"{name}: expected a regular file")
    with path.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    require(digest == expected_digest, f"{name}: wrong bytes")


def verify(package, proof_digest):
    require(SHA256.fullmatch(proof_digest) is not None, "expected a lowercase SHA-256 source pin")
    package = package.absolute()
    require(
        ".." not in package.parts and package.parts[-2:] == tuple(PACKAGE.split("/")),
        "expected the shared typed history package",
    )
    require(
        all(stat.S_ISDIR(path.lstat().st_mode) for path in (package, *package.parents)),
        "expected regular package directories without symlinks",
    )
    approval = package / "approval"
    inventory(approval, APPROVAL_MEMBERS | {PACKET})
    approved = pins(approval / PACKET, APPROVAL_PIN)
    require(approved.keys() == APPROVAL_MEMBERS | APPROVED_MODELS, "wrong approved packet inventory")
    proof = pins(package / PROOF, proof_digest)
    extras = proof.keys() - APPROVED_MODELS
    require(
        len(proof) == 41 and APPROVED_MODELS <= proof.keys() and ENTRY in extras,
        "wrong frozen proof source inventory",
    )
    require(
        len(extras) == 29 and all(
            Path(name).parent.as_posix() == PACKAGE
            and Path(name).name.startswith("proof-")
            and Path(name).suffix == ".bend"
            for name in extras
        ),
        "unexpected proof module path",
    )
    require(all(approved[name] == proof[name] for name in APPROVED_MODELS), "model pins disagree")

    local_proof = {Path(name).name for name in proof if Path(name).parent.as_posix() == PACKAGE}
    inventory(package, local_proof | {PROOF, "README.md"}, {"approval"})
    repo = package.parent.parent
    for name, digest in sorted(proof.items()):
        checked(repo, name, digest)
    for name in sorted(APPROVAL_MEMBERS):
        checked(approval, name, approved[name])
    print("Shared typed height history: 41 exact Bend sources and original D2 approval bytes match")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("digest", help="SHA-256 of PROOF-SOURCES.sha256 pinned in tools/verify.sh")
    args = parser.parse_args()
    try:
        verify(args.package, args.digest)
    except (OSError, ValueError) as error:
        raise SystemExit(f"FAIL: {error}") from None
