"""Each change must fail a named test. Run from the root of a disposable worktree: mutate.py [M2 ...]"""
import subprocess, sys
C, L, S = "crates/editor-model/src/clipboard.rs", "crates/editor-model/src/lib.rs", "desktop/src/selection.rs"
FROM_TO = "from: *endpoints.get(&t.from)?,\n                        to: *endpoints.get(&t.to)?,"
MUTATIONS = {
    "M1 a copy carries no portals": (C, "Self::copy_architecture(map, selection, active, true)", "Self::copy_architecture(map, selection, active, false)"),
    "M2 a cut carries portals": (C, "Self::copy_architecture(map, selection, active, false)", "Self::copy_architecture(map, selection, active, true)"),
    "M3 Session::cut uses the ordinary copy": (L, "Clipboard::copy_for_cut(", "Clipboard::copy("),
    "M4 a copied portal runs backwards": (C, FROM_TO, FROM_TO.replace("t.from", "t.X").replace("t.to", "t.from").replace("t.X", "t.to")),
    "M5 a portal leading out is carried, looped to its own start": (C, "to: *endpoints.get(&t.to)?,", "to: *endpoints.get(&t.to).or(endpoints.get(&t.from))?,"),
    "M6 carried portals are also reported as left out": (C, "omitted.portals -= portals.len();", ""),
    "M7 turning leaves the portal ends where they were": (C, "from: endpoint(portal.from),\n                to: endpoint(portal.to),", "from: portal.from,\n                to: portal.to,"),
    "M8 a paste adds no portals": (C, "edits.push(Edit::AddTransition(Transition {", "let _ = (Edit::AddTransition(Transition {"),
    "M9 a paste reuses the clipboard's first ID": (C, "map.next_transition_id().map(|id| id.0)", "Some(1u64)"),
    "M10 exhausted IDs are skipped quietly": (C, "                let Some(id) = next_transition else {\n                    problems.push(Problem::IdExhausted);", "                let Some(id) = next_transition else {"),
    "M11 a paste ignores the height of the portal's ends": (C, "cell_at(origin, (end.x, end.z), level, end.rise)", "cell_at(origin, (end.x, end.z), level, 0)"),
    "M12 a blocked paste still lists portal edits": (C, "        if problems.is_empty() {\n            let resolve", "        {\n            let resolve"),
    "M13 the message never mentions carried portals": (S, "if copy.portal_count() > 0 {", "if copy.portal_count() > 9 {"),
    "M14 the message never mentions what was left out": (S, "if let Some(left) = copy.left_out().describe() {", "if let Some(left) = copy.left_out().describe().filter(|_| false) {"),
    "M15 the message counts the wrong thing": (S, "plural(copy.portal_count(), \"portal\"", "plural(copy.floors().len(), \"portal\""),
    "M17 a turn or a mirror reverses every portal": (C, "from: endpoint(portal.from),\n                to: endpoint(portal.to),", "from: endpoint(portal.to),\n                to: endpoint(portal.from),"),
    "M18 a copy keeps its portals in ID order": (C, "self.portals.sort_unstable();", ""),
    "M16 two portals get the same ID": (C, "next_transition = id.checked_add(1);", "next_transition = Some(id);"),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    command = ["cargo", "test", "--locked", "--offline"]
    command += ["--manifest-path", "desktop/Cargo.toml", "--", "copy"] if path == S else ["-p", "editor-model"]
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(command, capture_output=True, text=True)
        failed = sorted({l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)
