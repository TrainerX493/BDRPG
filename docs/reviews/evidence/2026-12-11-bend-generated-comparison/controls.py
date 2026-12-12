import os
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[4]
EXAMPLE = ["cargo", "run", "--quiet", "--locked", "--offline", "--example", "bend_connections", "--"]
GENERATED = ["--generated", "11", "60"]
MANIFEST = "verification/connection-definitions.sha256"
VERIFY = ["bash", "tools/verify.sh"]
PROBES = {
    "upper-door": "DISAGREE M generated/60/3/doors-both-faces ",
    "heading-33": "DISAGREE H generated/60/10/invalid-start ",
    "exclusive-reach": "DISAGREE M generated/60/5/exact-reach ",
    "duplicate-portal": "DISAGREE M generated/60/7/repeated-portals ",
}


def run(command, cwd):
    return subprocess.run(command, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)


def expect_verify_failure(directory, expected):
    result = run(VERIFY, directory)
    if (result.returncode != 1 or expected not in result.stdout.splitlines()
            or "verify: FAILED at step: Bend connection definitions" not in result.stdout.splitlines()):
        raise RuntimeError(f"expected checksum step to fail with {expected}\n{result.stdout}")
    print(expected)


def expect_disagreement(directory, args, prefix):
    got = run(EXAMPLE + args, directory)
    matches = [line for line in got.stdout.splitlines() if line.startswith(prefix)]
    if got.returncode != 1 or "parity failed" not in got.stdout or len(matches) != 1:
        raise RuntimeError(f"expected one parity disagreement {prefix}\n{got.stdout}")
    return matches[0]


def mutate(directory, side, name, filename, original, replacement, cases=None):
    path = directory / filename
    source = path.read_text()
    if source.count(original) != 1:
        raise ValueError(f"{side}/{name}: mutation needs exactly one match")
    path.write_text(source.replace(original, replacement))
    try:
        if side == "Bend" and name == "heading-33":
            expect_verify_failure(directory, "verification/connections.bend: FAILED")
        if cases is None:
            cases = [(GENERATED, PROBES[name])]
        for args, prefix in cases:
            args = args if side == "Bend" else args + ["--rust-only"]
            print(f"{side} {name}: {expect_disagreement(directory, args, prefix)}")
    finally:
        path.write_text(source)


def controls(directory):
    model = "verification/connections.bend"
    reference = "fixtures/connection_cases.rs"

    mutate(directory, "kernel", "upper-door", "src/navigation.rs",
           "cell.level <= next.level", "cell.level >= next.level")
    mutate(directory, "kernel", "heading-33", "src/spatial.rs", "index < 32", "index != 32")
    mutate(directory, "kernel", "exclusive-reach", "src/dungeon.rs",
           ".range(bound(-reach)..=bound(reach))", ".range(bound(-reach)..bound(reach))")
    mutate(directory, "kernel", "duplicate-portal", "src/navigation.rs",
           "        for t in self.transitions().values() {\n            links.insert(",
           """        let mut portals = std::collections::BTreeSet::new();
        for t in self.transitions().values() {
            if t.kind == TransitionKind::Portal && !portals.insert((t.from, t.to)) {
                continue;
            }
            links.insert(""")

    mutate(directory, "reference", "upper-door", reference, ".min_by_key(", ".max_by_key(")
    mutate(directory, "reference", "heading-33", reference,
           "*heading >= 32 || exits.iter().any(|&e| e >= 32)",
           "*heading == 32 || exits.iter().any(|&e| e == 32)")
    mutate(directory, "reference", "exclusive-reach", reference, "> *reach as u16", ">= *reach as u16")
    mutate(directory, "reference", "duplicate-portal", reference,
           "            links.extend(portals.iter().map(|&(from, to)| (from, to, Via::Portal)));",
           """            let unique: BTreeSet<_> = portals.iter().copied().collect();
            links.extend(unique.into_iter().map(|(from, to)| (from, to, Via::Portal)));""")

    mutate(directory, "Bend", "upper-door", model, "Int.is_le(Floor.level(a), Floor.level(b)))",
           "Int.is_le(Floor.level(b), Floor.level(a)))")
    mutate(directory, "Bend", "heading-33", model, "  Nat.is_lt(h, 32n)", "  Bool.not(Nat.is_eq(h, 32n))")
    mutate(directory, "Bend", "last-exit-only", model,
           "    case Con{h, t}:\n      Bool.and(heading_ok(h), all_headings(t))",
           """    case Con{h, Nil{}}:
      heading_ok(h)
    case Con{_, Con{h, t}}:
      all_headings(h <> t)""",
           cases=[
               (["--generated", "13", "60"], "DISAGREE H generated/60/12/invalid-exit "),
               ([], "DISAGREE H malformed/interior-exit "),
           ])
    mutate(directory, "Bend", "exclusive-reach", model, "Nat.is_le(dist(a, b), reach)", "Nat.is_lt(dist(a, b), reach)")
    mutate(directory, "Bend", "duplicate-portal", model, """def jumps(js: List<&2, Jump>) -> List<&2, Connection>:
  match js:
    case Nil{}:
      Nil{}
    case Con{Jump{s, d}, t}:
      Connection{s, d, ViaPortal{}} <> jumps(t)""",
           """def has_jump(js: List<&2, Jump>, +s: Nat, +d: Nat) -> Bool:
  match js:
    case Nil{}:
      False{}
    case Con{Jump{a, b}, t}:
      Bool.or(Bool.and(Nat.is_eq(s, a), Nat.is_eq(d, b)), has_jump(t, s, d))

def jumps(js: List<&2, Jump>) -> List<&2, Connection>:
  match js:
    case Nil{}:
      Nil{}
    case Con{Jump{+s, +d}, +t}:
      keep(Connection, Bool.not(has_jump(t, s, d)), Connection{s, d, ViaPortal{}}, jumps(t))""")


def manifest_controls(directory):
    path = directory / MANIFEST
    source = path.read_text()
    try:
        for file in ["verification/connections.bend", "verification/connection_parity.bend"]:
            path.write_text("".join(line for line in source.splitlines(keepends=True) if line.split()[-1] != file))
            expect_verify_failure(directory, f"{MANIFEST}: missing hash for {file}")
    finally:
        path.write_text(source)


def main():
    cache = Path.home() / ".cache/bdrpg"
    with tempfile.TemporaryDirectory(prefix="probe-b3-controls-", dir=cache) as scratch:
        directory = Path(scratch)
        os.environ["CARGO_TARGET_DIR"] = str(directory / "target")
        for name in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
            shutil.copy(ROOT / name, directory)
        for name in ["src", "crates", "examples", "fixtures", "verification"]:
            shutil.copytree(ROOT / name, directory / name)
        (directory / "tools").mkdir()
        shutil.copy(ROOT / "tools/verify.sh", directory / "tools")
        for command in [["sha256sum", "--strict", "--check", MANIFEST], EXAMPLE + GENERATED]:
            baseline = run(command, directory)
            if baseline.returncode != 0:
                raise RuntimeError(f"baseline failed\n{baseline.stdout}")
            print(baseline.stdout.rstrip())
        controls(directory)
        manifest_controls(directory)


if __name__ == "__main__":
    main()
