"""Each change must fail a named test. Run from the root of a disposable worktree: mutate.py [M2 ...]"""
import subprocess, sys
C, L, S = "crates/editor-model/src/clipboard.rs", "crates/editor-model/src/lib.rs", "desktop/src/selection.rs"
COPY = "// Copy before the floors go, but keep the old clipboard unless the removal commits.\n        let copy = Clipboard::copy(self.map().dungeon(), selection, self.elevation);\n        let removed = self.remove(removal)?;"
MUTATIONS = {
    "M1 nothing carries portals": (C, "let portals: Vec<_> = if !map.transitions().is_empty() {", "let portals: Vec<_> = if false {"),
    "M2 a cut copies what is left after the removal": (L, COPY, COPY.replace("        let removed = self.remove(removal)?;", "").replace("        let copy", "        let removed = self.remove(removal)?;\n        let copy")),
    "M3 a cut counts every portal as lost": (C, "let kept = if cut { self.inner_portals } else { 0 };", "let kept = 0; let _ = (cut, self.inner_portals);"),
    "M4 a delete counts only the portals leading out": (C, "let kept = if cut { self.inner_portals } else { 0 };", "let _ = cut; let kept = self.inner_portals;"),
    "M5 a portal out of the cut counts as carried": (C, "if erased.contains(&t.from) && erased.contains(&t.to) {", "if erased.contains(&t.from) || erased.contains(&t.to) {"),
    "M6 only the from end decides": (C, "if erased.contains(&t.from) && erased.contains(&t.to) {", "if erased.contains(&t.from) {"),
    "M7 only the to end decides": (C, "if erased.contains(&t.from) && erased.contains(&t.to) {", "if erased.contains(&t.to) {"),
    "M8 a cut asks as a delete does": (S, "if removal.losses(cut).any() {", "if removal.losses(false).any() {"),
    "M9 a delete asks as a cut does": (S, "if removal.losses(cut).any() {", "if removal.losses(true).any() {"),
    "M10 the question names portals that come along": (S, "let losses = removal.losses(cut);", "let losses = removal.dependents;"),
    "M11 a cut's message never mentions what was left out": (S, 'copied_message(&editor.session, "Cut", "The copy left out")', 'copied_message(&editor.session, "Cut", "The copy left out").split(". ").next().unwrap().to_owned()'),
    "M13 a cut counts only portals as lost": (C, "let kept = if cut { self.inner_portals } else { 0 };", "let kept = if cut { self.inner_portals } else { 0 };\n        if cut {\n            return Dependents { portals: self.dependents.portals - kept, ..Dependents::default() };\n        }"),
    "M14 a portal from a floor to itself counts as lost": (C, "if erased.contains(&t.from) && erased.contains(&t.to) {", "if t.from != t.to && erased.contains(&t.from) && erased.contains(&t.to) {"),
    "M15 a cut keeps the last copy's turn": (L, COPY + "\n        if let Some(copy) = copy {\n            self.clipboard = Some((copy, Orientation::default()));", COPY + "\n        if let Some(copy) = copy {\n            self.clipboard = Some((copy, self.orientation()));"),
    "M12 a cut never asks": (S, "if removal.losses(cut).any() {", "if !cut && removal.losses(cut).any() {"),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1 and old != new, (name, source.count(old))
    command = ["cargo", "test", "--locked", "--offline"]
    command += ["--manifest-path", "desktop/Cargo.toml", "--", "selection"] if path == S else ["-p", "editor-model"]
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(command, capture_output=True, text=True)
        failed = sorted({l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)
