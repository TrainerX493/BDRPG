"""Reject changes to the unsigned input set. This is NOT proof verification."""

from fractions import Fraction
from hashlib import sha256
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parity import case, replay

# Compare this independently to the version submitted for review. A changed
# checker and changed constants in an untrusted checkout do not authenticate it.
ROOT = "f01e7e2220ac8d3710d14bf34af44730086f37f4ca7a805229887ed61f7363e2"
LOCAL = ("contact_law.bend", "contact_spec.bend", "contact.bend", "README.md")
EXTERNAL = ("bend2/base.bend", "bend2/bendtt.lean", "bin/bend")


def verify(manifest, files):
    if sha256(manifest).hexdigest() != ROOT:
        raise ValueError("manifest")
    if set(files) != set(LOCAL + EXTERNAL):
        raise ValueError("inventory")
    for name, line in zip(LOCAL + EXTERNAL, manifest.splitlines(), strict=True):
        if line != (sha256(files[name]).hexdigest() + "  " + name).encode():
            raise ValueError(name)


def change(files, name, old, new):
    assert files[name].count(old) == 1
    return dict(files, **{name: files[name].replace(old, new)})


def drift(model, tool):
    manifest = (model / "UNSIGNED.sha256").read_bytes()
    files = {k: (model if k in LOCAL else tool).joinpath(k).read_bytes()
             for k in LOCAL + EXTERNAL}
    verify(manifest, files)
    print("Verified seven entries, manifest", ROOT)
    for name in LOCAL + EXTERNAL:
        # Change the actual meaning for both helper controls, not the declaration.
        if name == "contact.bend":
            bad = change(files, name, b"Nat.is_le(d, e)", b"Nat.is_lt(d, e)")
        elif name == "contact_spec.bend":
            bad = change(files, name, b"Nat.is_lt(distance(nearest, centre), radius)",
                         b"Nat.is_le(distance(nearest, centre), radius)")
        elif name == "contact_law.bend":
            bad = change(files, name, b"S.exact(body, scene, q)", b"M.first(body, scene, q)")
        else:
            # In-memory drift, including external files. Do not alter the tools.
            bad = dict(files, **{name: files[name][1:]})
        try:
            verify(manifest, bad)
        except ValueError as err:
            assert err.args == (name,)
        else:
            raise AssertionError(name)
        if name != LOCAL[0]:
            assert bad[LOCAL[0]] == files[LOCAL[0]]
        if name == "contact.bend":
            # A helper weakened together with a newly computed line is still
            # rejected by the external manifest identity.
            revised = manifest.replace(sha256(files[name]).hexdigest().encode(),
                                        sha256(bad[name]).hexdigest().encode())
            assert revised != manifest
            try:
                verify(revised, bad)
            except ValueError as err:
                assert err.args == ("manifest",)
            else:
                raise AssertionError("accepted repinned helper")
    print("Rejected seven modified inputs and a recomputed manifest")
    return files


def boundaries(model, tool):
    for x in (2**32 - 2, 2**32 - 1, 2**32, 2**32 + 1, 2**44 - 1):
        boxes = [(1, ((x, x + 1), (0, 2), (0, 1))), (2, ((0, 1), (0, 2), (0, 1)))]
        try:
            line, answer = case(boxes, [(x, 0, 0)], 1, 2, stand=True)
        except ValueError as err:
            assert x >= 2**32 and err.args == ("unsupported natural literal", x)
            continue
        assert x < 2**32 and answer == "0:0:0:41" and f"{x}n" in line
        replay(model, tool, [(line, answer)])
    print("Literal adapter: two in range evaluated; three out of range rejected before emission")

    # Use raw terms so the case normalizer cannot silently undo our scaling.
    rows = []
    for k in (1, 2, 5):
        lo = 3 * k
        term = (f"    IO.write(row(M.Body{{{k-1}n, 1n}}, "
                f"M.Solid{{41n, M.Point{{{lo}n, 0n, 0n}}, {k-1}n, 2n, {k-1}n}} <> Nil{{}}, "
                f"M.Route{{M.Point{{0n, 0n, 0n}}, M.X{{{lo}n}} <> Nil{{}}}}))\n")
        distance = 2 * k
        assert Fraction(distance, lo) == Fraction(2, 3)
        rows.append((term, f"0:{distance}:0:41"))
    replay(model, tool, rows)
    print("Horizontal scales 1, 2, 5: distances 2, 4, 10; same winner and entry fraction 2/3")


def rejection(model, tool, files):
    # Run a true tie in the ordinary (not mutant-aware) replay driver.
    wall = ("wall", ((3, 4), (0, 2), (0, 1)))
    roof = ("roof", ((3, 4), (1, 1), (0, 1)))
    query = case([wall, roof], [(0, 0, 0), (3, 0, 0)], 1, 2)
    assert query[1] == "0:2:0:41"
    replay(model, tool, [query])
    with TemporaryDirectory(prefix="contact-order-") as d:
        work = Path(d)
        wrong = change(files, "contact.bend", b"Nat.is_le(d, e)", b"Nat.is_lt(d, e)")
        for name in ("contact.bend", "contact_spec.bend"):
            (work / name).write_bytes(wrong[name])
        try:
            replay(work, tool, [query])
        except ValueError as err:
            assert err.args == ((0, query[0], query[1], "0:2:1:58 0:2:0:41"),)
        else:
            raise AssertionError("missed wrong winner")
    print("Ordinary comparison rejected a typed last-wins helper: 0:2:1:58 vs 0:2:0:41")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    model = Path(sys.argv[1])
    tool = Path(os.environ["BEND_HOME"]).resolve()
    files = drift(model, tool)
    boundaries(model, tool)
    rejection(model, tool, files)
