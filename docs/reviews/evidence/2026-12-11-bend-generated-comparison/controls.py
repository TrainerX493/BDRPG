import os
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[4]
RUST = ["cargo", "run", "--quiet", "--locked", "--offline", "--example", "bend_connections", "--", "--generated", "11", "60"]
HASH = ["sha256sum", "--strict", "--check", "verification/connection-definitions.sha256"]
PROBES = {
    "upper-door": "DISAGREE M generated/60/3/doors-both-faces ",
    "heading-33": "DISAGREE H generated/60/10/heading-33 ",
    "exclusive-reach": "DISAGREE M generated/60/5/exact-reach ",
    "duplicate-portal": "DISAGREE M generated/60/7/repeated-portals ",
}


def run(command, cwd):
    return subprocess.run(command, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)


def mutate(directory, side, name, filename, original, replacement):
    path = directory / filename
    source = path.read_text()
    if source.count(original) != 1:
        raise ValueError(f"{side}/{name}: mutation needs exactly one match")
    path.write_text(source.replace(original, replacement))
    try:
        if side == "Bend" and name == "heading-33":
            digest = run(HASH, directory)
            if digest.returncode != 1 or "verification/connections.bend: FAILED" not in digest.stdout:
                raise RuntimeError(f"hash accepted changed heading validation\n{digest.stdout}")
            print("Bend heading-33 hash control: verification/connections.bend: FAILED")
        cmd = RUST if side == "Bend" else RUST + ["--rust-only"]
        got = run(cmd, directory)
        if got.returncode != 1 or "parity failed" not in got.stdout:
            raise RuntimeError(f"{side}/{name}: expected parity failure, got {got.returncode}\n{got.stdout}")
        matches = [line for line in got.stdout.splitlines() if line.startswith(PROBES[name])]
        if len(matches) != 1:
            raise RuntimeError(f"{side}/{name}: expected {PROBES[name]}\n{got.stdout}")
        print(f"{side} {name}: {matches[0]}")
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


def main():
    cache = Path.home() / ".cache/bdrpg"
    with tempfile.TemporaryDirectory(prefix="probe-b3-controls-", dir=cache) as scratch:
        directory = Path(scratch)
        os.environ["CARGO_TARGET_DIR"] = str(directory / "target")
        for name in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
            shutil.copy(ROOT / name, directory)
        for name in ["src", "crates", "examples", "fixtures", "verification"]:
            shutil.copytree(ROOT / name, directory / name)
        for command in [HASH, RUST]:
            baseline = run(command, directory)
            if baseline.returncode != 0:
                raise RuntimeError(f"baseline failed\n{baseline.stdout}")
            print(baseline.stdout.rstrip())
        controls(directory)


if __name__ == "__main__":
    main()
