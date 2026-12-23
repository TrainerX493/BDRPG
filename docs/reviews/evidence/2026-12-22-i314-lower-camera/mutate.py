"""Each change to the new default or its reset must fail a named test. Run from desktop/ in a disposable worktree."""
import os, subprocess
P = "src/preview/panel.rs"
SOURCE = open(P).read()
MUTATIONS = {
    "M1 starts with the higher view": ("            lower_camera: true,", "            lower_camera: false,"),
    "M2 another project keeps the last choice": (
        "            look_preferences: std::mem::take(&mut self.look_preferences),\n            ..Self::default()",
        "            look_preferences: std::mem::take(&mut self.look_preferences),\n            lower_camera: self.lower_camera,\n            ..Self::default()"),
    "M3 the picture ignores the checkbox": ("                lower: self.lower_camera,", "                lower: true,"),
    "M4 Stop goes back to the default": ("        if stop {\n            self.walk = None;", "        if stop {\n            self.lower_camera = true;\n            self.walk = None;"),
}
try:
    for name, (old, new) in MUTATIONS.items():
        assert SOURCE.count(old) == 1, name
        open(P, "w").write(SOURCE.replace(old, new))
        r = subprocess.run(["cargo", "test", "--release", "--locked", "--offline", "preview::"], capture_output=True, text=True)
        failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    preview::")})
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
finally:
    open(P, "w").write(SOURCE)
