"""#65: key identity and mixed brush corrections on 4e4c87709fa43a6c22292ffc52963a4e1c328309 (base: b0d9b90). One release run in a temporary sibling of desktop."""
import hashlib, os, re, subprocess, sys, tempfile
from pathlib import Path

dry = sys.argv[1:2] == ["--dry-run"]
if len(sys.argv) != (3 if dry else 2):
    sys.exit("usage: python3 -IB replay.py [--dry-run] /absolute/path/to/gitless-cache-copy")
root = Path(sys.argv[-1])
desktop = root / "desktop"
target = Path(os.environ.get("CARGO_TARGET_DIR", desktop / "target"))
for p in (root, desktop / "src", target):
    if (Path.home() / ".cache/bdrpg" not in p.parents or p.resolve() != p
            or any(os.path.lexists(d / ".git") for d in (p, *p.parents))):
        sys.exit(f"not a disposable cache path: {p}")
if target in (root, desktop) or target in root.parents or (desktop / "src") in (target, *target.parents):
    sys.exit("use a separate build directory")

def snapshot():
    files = [desktop / "Cargo.lock", desktop / "Cargo.toml", *sorted((desktop / "src").glob("*.rs"))]
    if any(p.is_symlink() or not p.is_file() or p.stat().st_nlink != 1 for p in files):
        sys.exit("need unlinked regular files")
    data = {p.relative_to(desktop): p.read_bytes() for p in files}
    digest = hashlib.sha256(b"".join(data.values())).hexdigest()
    if digest != "2e9289486248b6bda4f3c432348f4df95392c5e030488289f2460285847a772c":
        sys.exit(f"unexpected #65 desktop sources: {digest}")
    for name, expected in {
        "input": "e2da4b5bebf791646d06d9c6ff2af90e2e3d85b72ce05e4e2dcb3f7d567469e7",
        "canvas": "0f4ab350dc277b80d80cf8b145e4077af372e57014ccb983c84e5a9825019990",
        "shortcuts": "5280fdda18b196fc5177bdc73a24a947451f455af23a3e15d6a9a6ebd3180169",
    }.items():
        if hashlib.sha256(data[Path("src") / f"{name}.rs"]).hexdigest() != expected:
            sys.exit(f"unexpected {name}.rs source")
    return data

source = snapshot()
mutant = source.copy()
tests = {p.stem + ("::tests::" if p.stem == "shortcuts" else "::") + name
         for p, data in source.items() if p.suffix == ".rs"
         for name in re.findall(r"#\[test\]\s*fn (\w+)", data.decode())}
expected = {}

def change(file, old, new, test, line):
    p = Path("src") / (file + ".rs")
    code = mutant[p].decode()
    owner = test.split("::")[0] + ".rs"
    lines = source[Path("src") / owner].decode().splitlines()
    assertion = lines[line - 1].strip()
    body = "\n".join(lines[:line - 1]).rpartition("#[test]")[2].lstrip()
    if (code.count(old) != 1 or old not in code.partition("#[test]")[0] or "\n" in old + new
            or test in expected or not body.startswith("fn " + test.split("::")[-1] + "(")
            or not assertion.startswith(("assert!(", "assert_eq!(")) or test not in tests):
        sys.exit(f"unexpected mutation or assertion site: {test}")
    mutant[p] = code.replace(old, new).encode()
    expected[test] = (owner, str(line))
    print(f"{p}: {old} -> {new or '(removed)'}\n  expect {test} at {owner}:{line}", flush=True)

change("input", "Key::Alt | Key::AltGraph", "Key::Alt",
       "input::batched_shortcuts_keep_their_modifiers_and_do_not_type_over_a_selection", 334)
change("input", "Key::Unidentified(_) => match", "Key::Unidentified(_) if !cfg!(test) => match",
       "input::system_shortcuts_do_not_steal_releases_or_turn_repeats_into_presses", 402)
# Keep the held-key bookkeeping intact but re-decode the symbol on release.
change("input", "return Some(logical);",
       "return bevy_to_egui_key(&key.logical_key).or(physical);",
       "input::digit_repeats_and_releases_follow_the_original_press", 461)
change("shortcuts", "self.bindings[index].shortcut = key;",
       "self.bindings[index].shortcut.logical_key = key.logical_key;",
       "shortcuts::tests::capture_rejects_conflicts_and_the_rebound_brush_survives_restart", 527)
change("shortcuts", "matches!(action, Action::Brush(_))", "matches!(action, Action::Brush(Tool::Erase))",
       "shortcuts::tests::brush_shortcuts_need_a_fresh_map_press", 570)
change("shortcuts", "editor.canvas.has_map_press(ctx)", "editor.canvas.has_map_press(ctx) && !cfg!(test)",
       "shortcuts::tests::cancelling_a_batched_stroke_preserves_both_history_branches", 639)
change("workspace", "editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());", "",
       "shortcuts::tests::a_brush_button_cannot_retarget_an_earlier_map_click", 741)
change("input", "events.push(Event::WindowFocused(false));", "let _ = events;",
       "shortcuts::tests::losing_and_regaining_focus_in_one_batch_cancels_map_gestures", 843)
change("shortcuts", 'bind(SaveAs, "Save As", shifted,', 'bind(SaveAs, "Save As", command | Modifiers::ALT,',
       "shortcuts::tests::history_save_and_folder_shortcuts_use_exact_modifiers", 897)
change("shortcuts", "!paired", "!paired || cfg!(test)",
       "shortcuts::tests::fields_pending_rename_and_modals_keep_their_keys", 940)
# Only bypass the early ".." rejection for this test run's synthetic directory.
guard = ".any(|part| part == std::path::Component::ParentDir)"
change("shortcuts", guard, guard + ' && !(cfg!(test) && directory.starts_with(env!("TMPDIR")))',
       "shortcuts::tests::rejects_project_paths_and_preserves_invalid_preferences", 978)
# Restore stale-brush behavior only on a panel release that precedes a map click.
change("canvas", "if !on_map(pos) => break,", "if !on_map(pos) && !cfg!(test) => break,",
       "shortcuts::tests::a_map_click_cannot_use_a_stale_brush_after_a_panel_press", 1020)
controls = tests - expected.keys()
if len(expected) != 12 or controls != {
    "bench::benchmark_strokes_stay_visible_at_the_smallest_supported_size",
    "canvas::framing_sparse_maps_includes_both_extremes_and_zooms_in_gradually",
    "canvas::opening_scale_depends_only_on_the_viewport_and_zoom_keeps_the_cursor_anchored",
    "canvas::zoom_in_the_same_frame_cannot_enable_or_retarget_a_press",
}:
    sys.exit("unexpected test inventory")
for label, data in (("source", source), ("mutant", mutant)):
    print(f"{label} desktop SHA-256: {hashlib.sha256(b''.join(data.values())).hexdigest()}", flush=True)
if dry:
    print("DRY RUN: pinned sources, twelve mutations and four controls checked; no writes or Cargo.")
    sys.exit(0)

# Keep relative path dependencies intact. Never change the supplied source, even on interruption.
with tempfile.TemporaryDirectory(dir=root) as stage, tempfile.TemporaryDirectory(dir=root) as tmp:
    (Path(stage) / "src").mkdir()
    for p, data in mutant.items():
        (Path(stage) / p).write_bytes(data)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_TERM_COLOR="never",
               TMPDIR=tmp, XDG_CONFIG_HOME=tmp + "/config", RUST_BACKTRACE="0", RUST_TEST_NOCAPTURE="0")
    env["CARGO_BUILD_JOBS"] = "1" if env.get("CARGO_BUILD_JOBS") == "1" else "2"
    run = subprocess.run(["cargo", "test", "--offline", "--release", "--locked", "--manifest-path",
                          str(Path(stage) / "Cargo.toml"), "--", "--test-threads=1"],
                         cwd=root, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
snapshot()
print(run.stdout, end="")
passed = re.findall(r"^test (\S+) \.\.\. ok$", run.stdout, re.M)
failed = re.findall(r"^test (\S+) \.\.\. FAILED$", run.stdout, re.M)
panics = re.findall(r"^thread '([^']+)' [^\n]*?panicked at (?:[^\n]*/)?src/(\w+\.rs):(\d+):\d+:$", run.stdout, re.M)
summary = "test result: FAILED. 4 passed; 12 failed; 0 ignored; 0 measured; 0 filtered out;"
if (run.returncode != 101 or summary not in run.stdout or sorted(passed) != sorted(controls)
        or sorted(failed) != sorted(expected)
        or sorted(panics) != sorted((name, *site) for name, site in expected.items())):
    sys.exit("FAIL: missing, unrelated or wrong-site result")
print("PASS: all twelve predicted assertions failed, four controls passed, original source verified.")
