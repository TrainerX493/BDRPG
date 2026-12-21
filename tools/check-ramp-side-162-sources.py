"""Verify exact unsigned ramp side-landing proof source bytes; never run Bend."""
from hashlib import sha256
from pathlib import Path
import re
from stat import S_ISDIR, S_ISREG
import sys


RAMP = "verification/ramp-side-162"
COPLANAR = "verification/coplanar-162/statements"
SIBLINGS = {f"{COPLANAR}/coplanar_{name}.bend" for name in ("exact", "types")}
ROOT_SOURCE = f"{RAMP}/fixed-projected-trace-t5r2.bend"
STATEMENT_SHA256 = "9aca613d598a981631b2d926d3cf2674d118c479f16c7f71b6698a37e84a0e59"
MAX_SOURCE_BYTES = 64 * 1024
ENTRY = re.compile(
    rb"([0-9a-f]{64})  (verification/(?:ramp-side-162/[a-z][a-z0-9-]*"
    rb"|coplanar-162/statements/coplanar_(?:exact|types))\.bend)"
)

# Exact REPO-SOURCES.sha256 bytes, pinned separately in tools/verify.sh.
# Keep the existing sibling imports at their original repository paths.
PINS = b"""c4527068f5b2dc910c8ab9e697e6822ab5ef156313dfad72379380e2415efdd9  verification/coplanar-162/statements/coplanar_exact.bend
c43aa9410f99a895bb166e7866158b2ef656ec2a9c0e97d598c452d398b2c18f  verification/coplanar-162/statements/coplanar_types.bend
ec0893375adca4a12d362cc0ae12b9e973ec23bc67b62ded3f6b5ca2a26228e7  verification/ramp-side-162/admission-a.bend
5ee6002509a04df47dde2b6aee09449584899bf7521fbb5482a5f6a204aa1260  verification/ramp-side-162/api.bend
2ec419eb4b15f0561c0b82b697685f2c42392719035d7353f689d9761d424b26  verification/ramp-side-162/atom-transport-t1.bend
0c30ddb578498edd5433425d304120db7312d99eb213bb0c39715d9eb10d317b  verification/ramp-side-162/exact-guard-t2.bend
04ce8ce7ca94c74a8b69ac8cbef8cdade2c2553f79f09f8319447d80e01ee477  verification/ramp-side-162/expected-gate-bool-t4r2.bend
dbc46eabccc6e2bc1ab81c3808edd22dea7e37ca570231804e9497de980a4c19  verification/ramp-side-162/expected-shape-id-transport.bend
106f34611b7ee22e51e271e3d5bb5748f2996218f1f6e042219eda6c9847982b  verification/ramp-side-162/expected-side-actual-id-t4r2.bend
d3e48c63c5b7526641aa630d2ffdc8b493acf1c11acb4116ecca5e1b26111756  verification/ramp-side-162/fixed-projected-trace-t5r2.bend
1e2fa04372e128f722c9b82b724f8811d15efae5a8dbf62d555e9e09af60b1be  verification/ramp-side-162/gate-shape-projection.bend
dc72e1003a0820d5e2ab7036bbb62a69b121d45e1ed2b34e1b5e9d8eafbe7abf  verification/ramp-side-162/input.bend
3d558cf20d795403cfe3362737fbbaa4fa95c53426e021121483a471af51ee4f  verification/ramp-side-162/model.bend
3a1f9487fa9388444a19e66e2d00667ac6a2c80b5811b9a802f7a97982f239cf  verification/ramp-side-162/ordered-guard-c1.bend
732c7ed213fb6f93768d0b5e5ba94c43afb4cdff61718aec6bf1391237321b7f  verification/ramp-side-162/projected-run-bridge-t3.bend
bcb1ee6cc14cbc796218b864fddca2ebcdd589bfd69adaf855ba2bd6dd359d3c  verification/ramp-side-162/run-rows-gate-bridge.bend
647d431bc11f46a45c5f84845dd9200c740e0f492ff423dd82c80d17a39a5c94  verification/ramp-side-162/specialization-data-d0.bend
"""


class GateError(ValueError):
    """The fixed source inventory or bytes differ."""


def require(condition, message):
    if not condition:
        raise GateError(message)


def read_pins(expected):
    require(sha256(PINS).hexdigest() == expected, "embedded source manifest differs from reviewed bytes")
    pins = {}
    for line in PINS.splitlines():
        parts = ENTRY.fullmatch(line)
        require(parts is not None, "invalid relative source manifest entry")
        digest, path = (part.decode("ascii") for part in parts.groups())
        require(path not in pins, f"duplicate pinned source: {path}")
        pins[path] = digest
    require(len(pins) == 17 and {p for p in pins if p.startswith(COPLANAR + "/")} == SIBLINGS,
            "expected 15 ramp sources and 2 exact existing coplanar siblings")
    require(ROOT_SOURCE in pins, "missing fixed projected trace entry pin")
    return pins


def mode(path, name):
    try:
        return path.lstat().st_mode
    except FileNotFoundError:
        raise GateError(f"missing: {name}") from None


def verify(root, expected):
    pins = read_pins(expected)
    require(S_ISDIR(mode(root, "repository root")), "expected a regular repository directory")
    for directory in ("verification", "verification/coplanar-162", COPLANAR, RAMP):
        require(S_ISDIR(mode(root / directory, directory)), f"not a regular directory: {directory}")

    allowed = {name[len(RAMP) + 1:] for name in pins if name.startswith(RAMP + "/")}
    actual = {path.name for path in (root / RAMP).iterdir()}
    require(actual == allowed,
            f"ramp source inventory differs: missing {sorted(allowed - actual)}, extra {sorted(actual - allowed)}")

    for name, digest in pins.items():
        path = root / name
        require(S_ISREG(mode(path, name)), f"not a regular source file: {name}")
        with path.open("rb") as source:
            data = source.read(MAX_SOURCE_BYTES + 1)
        require(len(data) <= MAX_SOURCE_BYTES, f"source exceeds byte limit: {name}")
        if name == ROOT_SOURCE:
            statement = b"".join(data.splitlines(keepends=True)[12:18])
            require(sha256(statement).hexdigest() == STATEMENT_SHA256,
                    "projected trace statement bytes differ (lines 13–18)")
        require(sha256(data).hexdigest() == digest, f"source bytes differ: {name}")
    print("Ramp side-landing: 17 proof source files and exact statement bytes match (source only)")


if __name__ == "__main__":
    try:
        require(len(sys.argv) == 2 and re.fullmatch("[0-9a-f]{64}", sys.argv[1]),
                "expected the complete reviewed source manifest SHA-256")
        verify(Path(__file__).absolute().parents[1], sys.argv[1])
    except GateError as error:
        raise SystemExit(f"FAIL: {error}") from None
    except OSError as error:
        raise SystemExit(f"FAIL: cannot read ramp proof source inventory ({error.strerror})") from None
