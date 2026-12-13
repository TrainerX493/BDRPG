"""Replay the approved connection laws in a clean kernel cache. Run from the repository root."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

# Exact roots approved in #55, comment 7668696491. Never derive them from a checkout.
APPROVED = {
    "heading": "362c3b9f3647d175601ced2e3557570d81ad54cf8e77533e0d05251d25c91bab",
    "plan": "5ff4591440d3014d613593ed7e9e1653dfd6bd8cf2d76f358e8f72029a531637",
}
TOOLS = ["bend2/base.bend", "bend2/bendtt.lean", "bin/bend"]
V = Path.cwd() / "verification"
BEND = Path(shutil.which("bend") or "missing").resolve().parent.parent


def require(ok, what):
    if not ok:
        raise SystemExit(f"FAIL: {what}")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def pins(topic, source, tools):
    manifest = source / (topic + ".sha256")
    require(sha(manifest) == APPROVED[topic], f"{topic} approval changed")
    names = [f"{topic}_law.bend", f"{topic}_spec.bend", "connections.bend", *TOOLS]
    check = "".join(f"{sha((tools if name in TOOLS else source) / name)}  {name}\n" for name in names)
    require(manifest.read_bytes() == check.encode("ascii"), f"{topic} transitive input changed")


def replace_once(value, old, new):
    require(value.count(old) == 1, f"expected one mutation site: {old}")
    return value.replace(old, new)


def review_translation(path, name, law):
    # Explicit references in emitted types and terms, not a proof of the front end.
    blocks = {}
    text = path.read_text()
    for block in text.strip().split("\n\n"):
        header, body = block.split(" =\n", 1)
        key, signature = header.split(" : ", 1)
        require(key not in blocks and body.strip(), f"duplicate or empty: {key}")
        blocks[key] = (signature, body.strip())
    require(not re.search(r"\?|@unsafe|\b(?:unsafe|admit|sorry|postulate|axiom|TODO|foreign)\b", text), "unexpected term")
    require(blocks[name][0] == law, "wrong theorem type")
    reachable = set()
    queue = [name]
    while queue:
        key = queue.pop()
        if key not in reachable:
            reachable.add(key)
            queue.extend(t for t in re.findall(r"[A-Za-z0-9_.]+", " ".join(blocks[key])) if t in blocks)
    print(f"{len(blocks)} definitions with bodies; {len(reachable)} explicitly reachable.")
    print(f"{name} : {blocks[name][0]}")
    return blocks[name][1]


def run(directory, env, label, command, expected=0, contains=""):
    result = subprocess.run(command, cwd=directory, env=env, text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=240)
    if result.returncode != expected or contains not in result.stdout:
        print(result.stdout)
        raise SystemExit(f"FAIL: {label} (exit {result.returncode})")
    print(f"{label}: exit {result.returncode} {contains}".rstrip())


def proof(topic, root, law, digest, replacement, part, old, new, site, work, home, env, bend):
    # The approved declaration is deliberately separate from the file that discharges it.
    declaration = topic + "_law.bend"
    source = topic + "_proof.bend"
    run(work, env, topic + " law alone", [bend, declaration, "--verdict"], 1, "1 TODO found")
    run(work, env, topic + " verdict", [bend, source, "--verdict"], 0, "ALL PROOFS CHECK")
    emitted = work / (topic + ".bendtt")
    run(work, env, topic + " translation", [bend, source, "-o", emitted])
    require(sha(emitted) == digest, "translated file changed: " + topic)
    print("translation sha256", digest)
    body = review_translation(emitted, root, law)
    kernels = list((home / "bendtt").glob("*/bendtt"))
    require(len(kernels) == 1, "a single freshly compiled kernel")
    kernel = kernels[0]
    run(work, env, topic + " direct kernel", [kernel, emitted], 0, "ALL PROOFS CHECK")
    wrong = work / "wrong.bendtt"
    target = f"{root} : {law} =\n  {body}"
    require(body != replacement, "proof cannot already be reflexivity")
    wrong.write_text(replace_once(emitted.read_text(), target, target.replace(body, replacement)))
    run(work, env, topic + " reflexivity rejected", [kernel, wrong], 1, f"In {root}:")
    helper = work / part
    original = helper.read_text()
    helper.write_text(replace_once(original, old, new))
    run(work, env, topic + " corruption rejected", [bend, source, "--verdict"], 1, "Location: " + site)
    helper.write_text(original)
    run(work, env, topic + " restored verdict", [bend, source, "--verdict"], 0, "ALL PROOFS CHECK")


def proofs(work, home, env, bend):
    proof(
        "heading", "heading__law_3a_heading__request__equivalence",
        "∀x0 : Nat -> ∀x1 : connections_3a_Int -> ∀x2 : Nat -> ∀x3 : (List -.Q2 -Nat) -> "
        "{(connections_3a_request__heading +x0 x1 +x2 +x3) == "
        "(heading__spec_3a_heading__spec +x0 x1 x2 +x3) : (Maybe -.Q2 -connections_3a_HeadingRequest)}",
        "8c201ca03c14c6c5ac1419d2a44161eaf89bfb05a4a4c71cc195a1dbef69aef6",
        "λx0 => λx1 => λx2 => λx3 => {==}",
        "heading_turns.bend", "wrap(32n+n) == wrap(n)", "wrap(32n+n) == wrap(1n+n)", "period",
        work, home, env, bend,
    )
    proof(
        "plan", "plan__law_3a_plan__compilation__equivalence",
        "∀x0 : connections_3a_Plan -> {(plan__law_3a_compile__plan +x0) == "
        "(plan__spec_3a_plan__spec x0) : (Maybe -.Q2 -(List -.Q2 -connections_3a_Connection))}",
        "716f86a52441237f6420afdece2a18ce8afe15b9db028246d982c82eefc14459",
        "λx0 => {==}",
        "plan_proof.bend",
        "S.prepend(C.Floor.id(a), C.Floor.id(b), pass, append(after, tail))",
        "S.prepend(C.Floor.id(b), C.Floor.id(a), pass, append(after, tail))", "prepend",
        work, home, env, bend,
    )


# Regenerate these files with the unmodified Rust correspondence harness first.
CORPUS = {
    "": ("adfea7e37291e57a2e83bcce323d4aed5310b8fc30eb15c152d2bf60921066f8",
         "61e29cd425913337fbe03f18e30b0b45c93fb92505832f588ca111408cf18e6f"),
    "generated-60-10000": ("b412b982687b48aadb8d06adf0b47cf0aa23295e3175f41959ced24e793077f1",
                           "a7794dd9cf2f5929cab9f87bf45703bbb2b364d914475edee5d941fd90ff3cff"),
    "generated-7-10000": ("2ac5f28bc807d891d2693c03343d036931d4027ef5eaaa74a39c03615a476816",
                          "086eb6cec3073a05e3d19185e3b5e54edaa88c31bf1afcaa7b68998e452edb04"),
}


def runtime(work, env, bend, corpus):
    # These five JS effects are needed only for the text adapter. The kernel run does not
    # receive them. These are reproducibility pins, not additions to either approved root.
    for name, expected in {
        "args": "4fa9772d438257793425d4f9516e1411ce58455fdaec402ab836e6a6cf8a7a82",
        "file_open": "6add56b4dc056b98fb1480aef5a72dfe6daa97e2595fd0307b238935eadec13e",
        "file_close": "be5e78c91145fe454187743f90a61f6ec73e17497a56881a2c31ae551b1b6455",
        "file_read": "185b26d8130b7d8035521e5e13103b86ef3feffaece8c84c2529a100156689b6",
        "write": "2ec354c0cdb2fde2d397999aa3753d80777737e3f917b4bc4d788698db0789c9",
    }.items():
        effect = Path("bend2/effs") / (name + ".js")
        target = Path(env["BEND_HOME"]) / effect
        target.parent.mkdir(exist_ok=True)
        shutil.copyfile(BEND / effect, target)
        require(sha(target) == expected, "JS effect changed: " + name)
    # Keep the adapter's parser, labels, ordering, multiplicity and pretty printer unchanged.
    adapter = V / "connection_parity.bend"
    require(sha(adapter) == "4ea623b264eb8e70b0a84725b4e26a0e89d678c8efae6b41126e258305a8af2a", "adapter")
    template = adapter.read_text()
    start = template.index("def plan.answer")
    tail = template.index("def query")
    show = """def plan.answer(answer: Maybe<&2, List<&2, C.Connection>>) -> String:
  match answer:
    case None{}:
      "invalid"
    case Some{ls}:
      field(show_links(ls))

"""
    wrapper = work / "wrapper.bend"
    original, sep, _ = (work / "plan_law.bend").read_text().partition("law plan_compilation_equivalence:")
    require(sep, "plan wrapper")
    wrapper.write_text(original)
    for mode, module, function, lookup in [
        ("model", "wrapper", "compile_plan", "C.request_heading"),
        ("spec", "plan_spec", "plan_spec", "H.heading_spec"),
    ]:
        prefix = f"import ./{module}.bend as P\n"
        if mode == "spec":
            prefix += "import ./heading_spec.bend as H\n"
        command = replace_once(template[tail:], "plan(C.Plan{reach, floors, boundaries, jumps})",
                               f"plan.answer(P.{function}(C.Plan{{reach, floors, boundaries, jumps}}))")
        (work / f"{mode}.bend").write_text(prefix + template[:start] + show +
                                          replace_once(command, "C.request_heading(", lookup + "("))

    def evaluate(mode, lines, overflow=False):
        # As in the Rust harness, split the input so the adapter does not recurse through a long file.
        files = []
        for i in range(0, len(lines), 160):
            chunk = work / f"query-{i}.txt"
            chunk.write_text("\n".join(lines[i:i+160]) + "\n")
            files.append(chunk.name)
        result = subprocess.run([bend, f"{mode}.bend", *files], cwd=work, env=env,
                                capture_output=True, timeout=120)
        if overflow:
            msg = result.stderr.decode(errors="replace") + result.stdout.decode(errors="replace")
            require(result.returncode != 0 and "largest immediate" in msg, f"wrong failure: {msg[-400:]}")
            return None
        require(result.returncode == 0, result.stderr[-400:])
        return result.stdout.decode().splitlines()

    def exceeds(q):
        fields = q.split()
        return fields[0] == "H" and int(fields[2]) + int(fields[3]) % 32 >= (1 << 48)

    for name, digests in CORPUS.items():
        folder = corpus / name
        files = [folder / "queries.txt", folder / "answers.txt"]
        require(tuple(map(sha, files)) == digests, f"wrong corpus: {name}")
        queries, answers = [f.read_text().splitlines() for f in files]
        require(len(queries) == len(answers) == (10000 if name else 68), "line count")
        require(evaluate("model", queries) == answers, "typed model, order or multiplicity changed")
        rows = list(zip(queries, answers))
        edge = [(q, a) for q, a in rows if exceeds(q)]
        rest = [(q, a) for q, a in rows if not exceeds(q)]
        require(len(edge) == (95 if name else 0), "unexpected overflow partition")
        for q, a in edge:
            require(a == q.split()[1] + " invalid", q)
            evaluate("spec", [q], overflow=True)
        require(evaluate("spec", [q for q, _ in rest]) == [a for _, a in rest], "spec disagreement")
        print(name or "fixture", "ordered model", len(rows), "spec", len(rest),
              "spec JS overflows reproduced individually", len(edge), flush=True)

    controls = ["H max 281474976710655 0 0 -", "H below 281474976710654 1 0 -",
                "H cycle 281474976710655 -32 255 -", "H exit 1 1 0 281474976710655"]
    for mode in ["spec", "model"]:
        require(evaluate(mode, controls) == [q.split()[1] + " invalid" for q in controls], "boundary")
    for q in ["H positive 281474976710655 1 0 -", "H negative 281474976710625 -1 0 -"]:
        require(evaluate("model", [q]) == [q.split()[1] + " invalid"], q)
        evaluate("spec", [q], overflow=True)
    print("JS ceiling: four invalid controls; both signs reproduced at 2^48.")

    # Only scratch copies change. A bad mutation must change its named output.
    original_rows = (corpus / "queries.txt").read_text().splitlines()
    original_answers = (corpus / "answers.txt").read_text().splitlines()
    for file, old, new, label, want in [
        ("wrapper", "C.valid(p)", "True{}", "malformed/shared-cell", "-"),
        ("plan_spec", "0n), j, i)", "0n), i, j)", "ordinary/doors-both-faces", "1>2:door:1,2>1:door:1"),
        ("plan_spec", "Nat.is_le(distance(l, h), reach)", "Nat.is_lt(distance(l, h), reach)", "ordinary/step-up", "-"),
        ("plan_spec", "C.Connection{s, d, C.ViaPortal{}} <> tail", "C.Connection{s, d, C.ViaPortal{}} <> Nil{}",
         "ordinary/repeated-portal", "2>1:portal"),
        ("plan_spec", "unique(fs, fs)", "True{}", "malformed/shared-cell", "-"),
        ("heading_spec", "Nat.is_le(h, 31n)", "Nat.is_le(h, 33n)", "malformed/interior-exit", "0 0"),
        ("heading_spec", "Nat.sub(31n, Nat.mod(n, 32n))", "Nat.sub(32n, Nat.mod(n, 32n))",
         "ordinary/turn-wraps-back", "31 -"),
        ("heading_spec", "case True{} _:", "case True{} Nil{}:", "ordinary/requested-beats-ambiguity", "8 -"),
    ]:
        source = work / (file + ".bend")
        prior = source.read_text()
        source.write_text(replace_once(prior, old, new))
        i, = (i for i, line in enumerate(original_rows) if line.split()[1] == label)
        mode = "model" if file == "wrapper" else "spec"
        result = evaluate(mode, [original_rows[i]])
        require(result == [label + " " + want] and result[0] != original_answers[i], f"mutation {label}")
        print(file, label, original_answers[i][len(label) + 1:], "->", want)
        source.write_text(prior)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--runtime", type=Path, help="run ordered model and spec correspondence on a Rust harness directory instead")
    args = parser.parse_args()
    for topic in APPROVED:
        pins(topic, V, BEND)
        print(topic, "manifest", APPROVED[topic])
    require(sha(V / "LAWS.bend") == "0532d89cb81c23513d0d2606ee5274cbd1898091dd421e66857e0bb7c327137a",
            "deletion signature changed")
    with tempfile.TemporaryDirectory(prefix="bend-check-") as scratch:
        work = Path(scratch)
        home = work / ".bend"
        for item in TOOLS:
            (home / item).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(BEND / item, home / item)
        for src in [V / "connections.bend", *(V.glob("heading_*.bend")), *(V.glob("plan_*.bend")),
                    V / "heading.sha256", V / "plan.sha256"]:
            shutil.copyfile(src, work / src.name)
        env = dict(os.environ, HOME=scratch, BEND_HOME=str(home), TMPDIR=scratch, BEND_NO_TELEMETRY="1",
                   PATH=str(home / "bin") + os.pathsep + os.environ["PATH"])
        for topic in APPROVED:
            pins(topic, work, home)
        run(work, env, "Lean", ["lean", "--version"], 0, "4.34.0")
        if args.runtime:
            runtime(work, env, home / "bin/bend", args.runtime.resolve(strict=True))
        else:
            proofs(work, home, env, home / "bin/bend")
        for topic in APPROVED:
            pins(topic, work, home)
            pins(topic, V, BEND)


if __name__ == "__main__":
    main()
