"""Check the exact #161 mixed-history source package without Bend or Lean."""
import argparse
import hashlib
from pathlib import Path
import re


APPROVAL_MANIFEST = "approval/PACKET.sha256"
APPROVAL_PIN = "7f68cf767dfc198a4eb92e1f84a217bd278e8475f5e1cd39f071de90039326a4"
PROOF_MANIFEST = "PROOF-SOURCES.sha256"
PROOF_PIN = "06d514f736c3177db5217320520c620bf50b1fb7dfed9244ab4ff36841f99582"
IMPORTS = "PROOF-IMPORTS.txt"
IMPORTS_PIN = "3f85ea074e77970a777811d97910824799cd7abf48ee7e6ee1f719bd7b447b33"

APPROVED_SOURCES = {
    "source/admission.bend", "source/declaration.bend", "source/port.bend",
    "source/reference.bend", "source/subject.bend",
}
PROOF_SOURCES = APPROVED_SOURCES | {
    "proof_logic.bend", "proof_words.bend", "proof_views.bend", "proof_carrier.bend",
    "proof_moves.bend", "proof_edit_bridge.bend", "proof_edit_values.bend", "proof_local.bend",
    "proof_world.bend", "proof_episode.bend", "verdict_entry.bend",
}
D2_MEMBERS = {
    "SOURCE.sha256": "SOURCE.sha256",
    "SOURCE-IMPORTS.txt": "SOURCE-IMPORTS.txt",
    "MEANING.md": "MEANING.md",
    "EXTERNAL-TOOLCHAIN.sha256": "EXTERNAL-TOOLCHAIN.sha256",
    "BASE-FOREIGN.sha256": "BASE-FOREIGN.sha256",
    "BEND-GUIDE.sha256": "BEND-GUIDE.sha256",
    "LEAN-INSTALL.tsv": "LEAN-INSTALL.tsv",
    "M4-STATEMENT.md": "approved/M4-STATEMENT.md",
}
ENTRY = re.compile(r"([0-9a-f]{64})  ([a-zA-Z0-9_./-]+)")


def require(condition, message):
    if not condition:
        raise SystemExit(f"FAIL: {message}")


def check_digest(path, expected):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    require(digest == expected, f"{path.name}: wrong bytes")


def read_pins(path, expected):
    with path.open("rb") as stream:
        data = stream.read(4097)
    require(len(data) <= 4096, f"{path.name}: manifest too large")
    require(hashlib.sha256(data).hexdigest() == expected, f"{path.name}: wrong bytes")
    pins = {}
    for line in data.decode("ascii").splitlines():
        match = ENTRY.fullmatch(line)
        require(match is not None, f"{path.name}: invalid manifest entry")
        digest, name = match.groups()
        require(not {"", ".", ".."}.intersection(name.split("/")), f"{path.name}: invalid path {name}")
        require(name not in pins, f"{path.name}: duplicate path {name}")
        pins[name] = digest
    return pins


def check_directory(folder, files, directories=frozenset()):
    actual = {path.name: path for path in folder.iterdir()}
    expected = files | directories
    require(
        actual.keys() == expected,
        f"{folder.name}: inventory differs: missing {sorted(expected - actual.keys())}, "
        f"extra {sorted(actual.keys() - expected)}",
    )
    for name, path in sorted(actual.items()):
        require(not path.is_symlink(), f"{folder.name}/{name}: symlinks are not allowed")
        regular = path.is_dir() if name in directories else path.is_file()
        require(regular, f"{folder.name}/{name}: wrong file type")


def verify(package):
    require(
        package.is_dir() and not any(path.is_symlink() for path in (package, *package.parents)),
        "expected a package directory without symlinks",
    )
    root_sources = PROOF_SOURCES - APPROVED_SOURCES
    check_directory(package, root_sources | {PROOF_MANIFEST, IMPORTS, "README.md"}, {"approval", "source"})
    check_directory(package / "source", {Path(name).name for name in APPROVED_SOURCES})
    check_directory(package / "approval", D2_MEMBERS.keys() | {"PACKET.sha256"})

    packet = read_pins(package / APPROVAL_MANIFEST, APPROVAL_PIN)
    require(set(D2_MEMBERS.values()) <= packet.keys(), "D2 packet is missing a published approval member")
    require({name for name in packet if name.endswith(".bend")} == APPROVED_SOURCES, "wrong approved source scope")
    proof = read_pins(package / PROOF_MANIFEST, PROOF_PIN)
    require(proof.keys() == PROOF_SOURCES, "wrong proof source scope")
    approved = read_pins(package / "approval/SOURCE.sha256", packet["SOURCE.sha256"])
    require(
        approved == {name: packet[name] for name in APPROVED_SOURCES}
        and approved == {name: proof[name] for name in APPROVED_SOURCES},
        "approved and checked source pins disagree",
    )

    check_digest(package / IMPORTS, IMPORTS_PIN)
    for name, original in sorted(D2_MEMBERS.items()):
        if name != "SOURCE.sha256":
            check_digest(package / "approval" / name, packet[original])
    for name, digest in sorted(proof.items()):
        check_digest(package / name, digest)
    print("Mixed two-map history #161: 16 exact Bend sources, D2 approval pins and package inventory match")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    verify(parser.parse_args().package)
