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
    "proof": ("7ec95ad68e051f2252bffc4e529d09111b44843897d880cadfee9635a27ba7ef", 253),
    "examples": ("d48f379e45d24d84683510ede7f1a5dde353e475eee788bb4af5bf787f55810b", 320),
}
LAW = "statements_3a_every__map__keeps__its__own__work"
RIGHT = "(keeps +x0 x1 +x2)"
# Wrong proofs of the law, with the right kinds of arguments: what replaces its own one.
WRONG = {
    "from the proof for the next map": "(keeps +x0 x1 +(.Succ, (x2, ())))",
    "from the proof for a project that was just opened": "(keeps +x0 (.Nil, ()) +x2)",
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
            head, body = re.search(rf"(?m)^({LAW} : .*=\n)(.*)$", text).groups()
            if body.count(RIGHT) != 1:
                sys.exit("the proof of the law looks different")
            for what, wrong in WRONG.items():
                bad = pathlib.Path(scratch, "wrong.bendtt")
                bad.write_text(text.replace(head + body, head + body.replace(RIGHT, wrong)))
                code, out = judge(bad)
                report(code != 0 and LAW in out, f"a wrong proof of the law, {what}: exit {code}, {out.splitlines()[0]}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
