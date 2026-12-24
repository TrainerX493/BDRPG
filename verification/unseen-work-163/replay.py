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
    "proof": ("f6edf2d419465302eed42c286d36fa31db1cd3cca7fbb9722b9ca2b2ce9aa7b0", 609),
    "supporting": ("cad1b0f3a426612c2c4e80d6bfaad4092b13049ddeadaabc221ae02bbcf7fff0", 745),
    "examples": ("2bae32263c456eed343c3680d350796392ef95ab3914056068505f73eb34c57c", 664),
}
# Wrong proofs with the right kinds of arguments. law: (its own proof, what replaces it)
WRONG = {
    # The first law, from its proof for the next folder.
    "statements_3a_no__unseen__work__is__replaced": (
        "(replaced_3a_respects +x0 +x1 +x2 +x3)", "(replaced_3a_respects +x0 +x1 +(.Succ, (x2, ())) +x3)"),
    # The second law, with the editor and the new file's number swapped.
    "statements_3a_a__healthy__save__goes__through": (
        "(healthy_3a_through +x0 +x1 +x2 +x3 -x4", "(healthy_3a_through +x0 +x3 +x2 +x1 -x4"),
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
            for law, (right, wrong) in WRONG.items():
                head, body = re.search(rf"(?m)^({law} : .*=\n)(.*)$", text).groups()
                if body.count(right) != 1:
                    sys.exit(f"the proof of {law} looks different")
                bad = pathlib.Path(scratch, "wrong.bendtt")
                bad.write_text(text.replace(head + body, head + body.replace(right, wrong)))
                code, out = judge(bad)
                report(code != 0 and law in out, f"a wrong proof of {law}: exit {code}, {out.splitlines()[0]}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
