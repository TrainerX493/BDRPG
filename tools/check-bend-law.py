"""Check an approved Bend contract offline; --kernel also replays its proof from scratch."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


TOOLS = ("bend2/base.bend", "bend2/bendtt.lean", "bin/bend")


def require(test, detail):
    if not test:
        raise SystemExit(f"FAIL: {detail}")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(path, expected):
    require(not path.is_symlink() and path.is_file() and sha(path) == expected, f"{path.name}: wrong bytes")


def approved(directory, contract, tools):
    manifest = directory / "UNSIGNED.sha256"
    check(manifest, contract["approved"])
    entries = [line.split("  ", 1) for line in manifest.read_text().splitlines()]
    model = contract["model"]
    names = [model + suffix for suffix in ("_law.bend", "_spec.bend", ".bend")]
    local = names + ["README.md"] + contract["extra"]
    require([f for _, f in entries] == local + list(TOOLS), "manifest scope")
    require(entries[0][0] == contract["declaration"], "declaration is not the approved root")
    for digest, name in entries:
        if name not in TOOLS:
            check(directory / name, digest)
        elif tools is not None:
            check(tools / name, digest)
    return names


def modules(folder, contract):
    proof = contract["proof"]
    require("proof.bend" in proof, "missing proof entry")
    require(set(proof) == {f.name for f in folder.glob("*.bend")}, "proof module list")
    for name, digest in proof.items():
        require(re.fullmatch("[a-z][a-z0-9_]*[.]bend", name), "non-module path")
        check(folder / name, digest)


def stage(work, src, folder, contract, tools):
    home = work / ".bend"
    for name in TOOLS:
        (home / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(tools / name, home / name)
    names = approved(src, contract, tools)
    require(not set(names).intersection(contract["proof"]), "approved name shadowed")
    for name in names + ["README.md", "UNSIGNED.sha256"] + contract["extra"]:
        shutil.copyfile(src / name, work / name)
    for name in contract["proof"]:
        shutil.copyfile(folder / name, work / name)
        check(work / name, contract["proof"][name])
    approved(work, contract, home)
    return home


def replace(text, before, after):
    require(text.count(before) == 1 and before != after, "expected one mutation site")
    return text.replace(before, after)


def replay(work, home, contract):
    bend = home / "bin/bend"
    env = dict(os.environ, HOME=str(work), TMPDIR=str(work), BEND_HOME=str(home),
               BEND_NO_TELEMETRY="1", PATH=str(home / "bin") + os.pathsep + os.environ["PATH"])

    def run(label, command, message, status=0, *, failed_at=None):
        proc = subprocess.run(command, cwd=work, env=env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, timeout=420)
        if proc.returncode != status or message not in proc.stdout:
            raise SystemExit(f"FAIL: {label}: {proc.returncode}\n{proc.stdout}")
        if failed_at is not None:
            location = "Location: " + failed_at
            require(location in proc.stdout.splitlines(), f"{label}: expected {location}\n{proc.stdout}")
            message += " " + location
        print(f"{label}: {status} {message}".rstrip())

    run("Lean", ["lean", "--version"], "Lean (version 4.34.0,")
    run("Declaration alone", [bend, contract["model"] + "_law.bend", "--verdict"], "1 TODO found", 1)
    verdict = [bend, "proof.bend", "--verdict"]
    run("Proof", verdict, "ALL PROOFS CHECK")
    emitted = work / "proof.bendtt"
    run("Translation", [bend, "proof.bend", "-o", emitted], "")
    check(emitted, contract["translation"])
    text = emitted.read_text()
    require(not re.search(r"\?|@unsafe|\b(unsafe|admit|sorry|axiom|postulate|TODO|foreign)\b", text),
            "unexpected proof term")
    terms = {}
    for block in text.strip().split("\n\n"):
        header, body = block.split(" =\n", 1)
        name, ty = header.split(" : ", 1)
        require(name not in terms and body.strip(), "duplicate or empty definition")
        terms[name] = (ty, body)
    root = contract["theorem"]
    require(root in terms and terms[root][0] == contract["type"], "unexpected theorem type")
    print(len(terms), "definitions; translation SHA-256", sha(emitted))
    print(root, ":", terms[root][0])
    kernels = list((home / "bendtt").glob("*/bendtt"))
    require(len(kernels) == 1, "expected one fresh kernel")
    run("Direct kernel", [kernels[0], emitted], "ALL PROOFS CHECK")
    original = root + " : " + terms[root][0] + " =\n"
    bad = work / "reflexivity.bendtt"
    bad.write_text(replace(text, original + terms[root][1].rstrip(),
                           original + "  " + contract["reflexivity"]))
    run("Reflexivity rejected", [kernels[0], bad], "In " + root + ":", 1)
    for key in ("proof_control", "model_control"):
        module, before, after, site = contract[key]
        allowed = contract["proof"] if key == "proof_control" else [contract["model"] + ".bend"]
        require(module in allowed, "mutation target")
        helper = work / module
        good = helper.read_text()
        helper.write_text(replace(good, before, after))
        run(key + " rejected", verdict, "SOME PROOFS FAIL", 1, failed_at=site)
        helper.write_text(good)
    run("Restored", verdict, "ALL PROOFS CHECK")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("contract", type=Path)
    p.add_argument("digest", help="contract SHA-256 pinned in tools/verify.sh")
    p.add_argument("--kernel", action="store_true", help="requires BEND_HOME and Lean 4.34.0")
    args = p.parse_args()
    check(args.contract, args.digest)
    contract = json.loads(args.contract.read_text())
    source = Path(contract["inputs"])
    folder = args.contract.parent
    tools = Path(os.environ["BEND_HOME"]).resolve() if args.kernel else None
    approved(source, contract, tools)
    modules(folder, contract)
    print(contract["model"], "approved inputs and proof sources match", contract["approved"])
    if not args.kernel:
        return
    with tempfile.TemporaryDirectory(prefix="bend-check-") as scratch:
        workspace = Path(scratch).resolve()
        home = stage(workspace, source, folder, contract, tools)
        replay(workspace, home, contract)
        approved(workspace, contract, home)
        for name, digest in contract["proof"].items():
            check(workspace / name, digest)
    approved(source, contract, tools)
    modules(folder, contract)


if __name__ == "__main__":
    main()
