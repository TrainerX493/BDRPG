#!/usr/bin/env python3
"""Check the package with the pinned kernel directly, and show that the kernel says no.

    python3 -IB replay.py BEND KERNEL

BEND and KERNEL are the pinned bend and the bendtt that `bend proof.bend --verdict` built.
See ../toolchains/bend-2.0.41/README.md. Prints one line for each check.
"""
import hashlib
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
KERNEL = "da51d56caf013a84caa49188b1f73027a176e1c5939b3176761c040fbf98e0fe"
BEND = "35aed5ddaea34dafe308a1d8a4e8afef00707719d8a5faff3a0fcc293507e028"
BASE = "bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a"
# entry: (SHA-256 of its emitted book, number of definitions in it)
BOOKS = {
    "proof": ("a100066e5ac7208fb809b5d801183c3c66adbf5bcef4527fb039e72bc8b69869", 250),
    "examples": ("04690d08d44f95ffa9cebd60189c78958a7332bc1df3a226cdad578f71446ac3", 354),
}
ONE, TWO, THREE = (f"statements_3a_{name}" for name in (
    "a__number__is__never__given__twice", "the__next__numbers__work", "a__thing__keeps__its__number"))
# Wrong proofs, with the right kinds of arguments: the law, what its proof uses, and what replaces it.
WRONG = {
    "only one of the two things had the number": (ONE, "+x5 +x6)", "+x5 +x5)"),
    "the first thing is itself": (ONE, "+x3 +x4 +x5 +x6)", "+x3 +x3 +x5 +x5)"),
    "it is so for the next kind": (TWO, "+x1 +x2)", "+x1 +(.Succ, (x2, ())))"),
    "it is so for a new map": (TWO, "+x0 +x1", "+(.Nil, ()) +x1"),
    "it is so for the next number": (THREE, "+x1 +x2 +x3)", "+x1 +(.Succ, (x2, ())) +x3)"),
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    bend, kernel = map(pathlib.Path, sys.argv[1:])
    failed = []

    def report(good, line):
        print(f"{'ok ' if good else 'BAD'} {line}")
        if not good:
            failed.append(line)

    base = bend.resolve().parent.parent / "bend2" / "base.bend"
    for path, want in (bend, BEND), (base, BASE), (kernel, KERNEL):
        report(sha(path.read_bytes()) == want, f"{path.name} is the pinned one")
    env = {**os.environ, "BEND_NO_TELEMETRY": "1", "LEAN_STACK_SIZE_KB": "4194304"}

    def judge(book):
        run = subprocess.run([kernel, book], capture_output=True, text=True, env=env)
        return run.returncode, (run.stdout + run.stderr).strip()

    with tempfile.TemporaryDirectory() as scratch:
        for entry, (want, count) in BOOKS.items():
            book = pathlib.Path(scratch, f"{entry}.bendtt")
            subprocess.run([bend, HERE / f"{entry}.bend", "-o", book], check=True, env=env, stdout=subprocess.DEVNULL)
            text = book.read_text()
            found = (sha(book.read_bytes()), len(re.findall(r"(?m)^\S+ : .*=$", text)))
            report(found == (want, count), f"{entry}: {found[1]} definitions, book {found[0]}")
            code, out = judge(book)
            report((code, out) == (0, "ALL PROOFS CHECK"), f"{entry}: the kernel says {out}")
            if entry != "proof":
                continue
            for what, (law, right, wrong) in WRONG.items():
                head, body = re.search(rf"(?m)^({law} : .*=\n)(.*)$", text).groups()
                if body.count(right) != 1:
                    sys.exit(f"the proof of {law} looks different")
                bad = pathlib.Path(scratch, "wrong.bendtt")
                bad.write_text(text.replace(head + body, head + body.replace(right, wrong)))
                code, out = judge(bad)
                report(code != 0 and law in out, f"a wrong proof, {what}: exit {code}, {out.splitlines()[0]}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
