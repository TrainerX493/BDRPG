"""Each change must fail a named test. Run from desktop/ in a disposable worktree: mutate.py [M2 ...]"""
import subprocess, sys
C, W = "src/workspace/compare.rs", "src/workspace.rs"
MUTATIONS = {
    "M1 every click inside closes the menu, as before": (C, "PopupCloseBehavior::CloseOnClickOutside", "PopupCloseBehavior::CloseOnClick"),
    "M2 no click closes the menu": (C, "PopupCloseBehavior::CloseOnClickOutside", "PopupCloseBehavior::IgnoreClicks"),
    "M3 the closing click still reaches the map": (W, "if camera_menu || layers_menu {", "if camera_menu {"),
    "M4 the bar says the menu is never open": (C, "layers_open = menu.is_some();", "layers_open = menu.is_some() && false;"),
    "M5 the map takes no clicks while comparing": (C, "layers_open = menu.is_some();", "layers_open = menu.is_some() || true;"),
}
missed = False
for name, (path, old, new) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    try:
        open(path, "w").write(source.replace(old, new))
        r = subprocess.run(["cargo", "test", "--locked", "--offline", "--", "compare", "layers"], capture_output=True, text=True)
        failed = sorted({l.strip() for l in r.stdout.splitlines() if l.startswith("    ") and "::" in l and " " not in l.strip()})
        missed |= not failed
        print(name, "->", *(failed or ["NO FAILURE" if r.returncode == 0 else "BUILD ERROR " + r.stderr[-800:]]), sep="\n    ", flush=True)
    finally:
        open(path, "w").write(source)
sys.exit(missed)
