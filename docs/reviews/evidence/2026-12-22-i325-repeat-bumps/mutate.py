"""Break each new behaviour in turn and name the tests that notice. Usage: mutate.py WORKTREE [M1 ...]. Restores every file."""
import os, subprocess, sys
os.chdir(sys.argv[1] + "/desktop")
PANEL, KEYS = "src/preview/panel.rs", "src/shortcuts.rs"
NUDGED = "walk.held = walk.bump.is_some().then_some(control);"
MUTATIONS = {
    "M1 only confirmed walls repeat (the #305 rule)": (PANEL, NUDGED, "walk.held = walk.blocked.as_deref().is_some_and(|why| why.contains(\"Wall #\") || why.contains(\"exterior wall\")).then_some(control);"),
    "M2 a blocked Back doesn't repeat": (PANEL, NUDGED, "walk.held = (walk.bump.is_some() && control != Control::Back).then_some(control);"),
    "M3 a clear Back step repeats": (PANEL, "walk.held = matches!(control, Control::Forward | Control::Run).then_some(control);", "walk.held = Some(control);"),
    "M4 a refusal without a nudge keeps the hold": (PANEL, NUDGED, "walk.held = Some(control);"),
    "M5 Back ignores the step timing": (PANEL, "interval: STEP / speed,", "interval: if control == Control::Back { NUDGE } else { STEP / speed },"),
    "M6 Back may take over from Forward": (PANEL, "back(from) == back(to)", "back(from) == back(to) || true"),
    "M7 letting go doesn't end the hold": (PANEL, "walk.held = held.filter(", "walk.held = held.or(walk.held).filter("),
    "M8 the Back key isn't tracked": (KEYS, ".or_else(|| through(&[Control::Back]))", ""),
    "M9 Shift may pass through Back's chord": (KEYS, "through(&[Control::Forward, Control::Run]).or_else(|| through(&[Control::Back]))", "through(&[Control::Forward, Control::Run, Control::Back])"),
}
only = sys.argv[2:]  # For example M6; all of them by default.
for name, (path, old, new) in MUTATIONS.items():
    if only and name.split()[0] not in only:
        continue
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    open(path, "w").write(source.replace(old, new))
    try:
        run = subprocess.run(["cargo", "test", "--locked", "--offline", "-q", "--", "preview::panel"], capture_output=True, text=True, timeout=600)
        text = run.stdout + run.stderr
        failed = sorted({line.strip() for line in text.splitlines() if line.startswith("    preview::")})
        print(name, "->", ", ".join(failed) or ("BUILD ERROR " + text[-900:] if run.returncode else "NOT CAUGHT"), flush=True)
    finally:
        open(path, "w").write(source)
