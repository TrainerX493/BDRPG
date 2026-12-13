"""#50: run on a disposable gitless source copy. Mutate eight palette checks in one release run."""
import hashlib, os, re, subprocess, sys, tempfile
from pathlib import Path

dry = sys.argv[1:2] == ["--dry-run"]
if len(sys.argv) != (3 if dry else 2):
    sys.exit("usage: python3 -IB replay.py [--dry-run] /absolute/path/to/gitless-cache-copy")
root = Path(sys.argv[-1])
desktop = root / "desktop"
target = Path(os.environ.get("CARGO_TARGET_DIR", desktop / "target"))
for p in (root, desktop / "src", target):
    if (not p.is_absolute() or p.resolve() != p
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
    if digest != "45807ef788686904b069430a72bd23cf0d77fd25912800114ecc89347d0fa0d5":
        sys.exit(f"unexpected #50 desktop sources: {digest}")
    for name, pin in {
        "workspace": "05a910143814fa4453bebca4c83f56c0a3a54d66d6ad591bc36dcebbe5440789",
        "input": "e2da4b5bebf791646d06d9c6ff2af90e2e3d85b72ce05e4e2dcb3f7d567469e7",
        "canvas": "85174eed0f06771f99393e04dc7107e516d667c4b4bf1c8f30108a2b6a10406c",
        "shortcuts": "e9a7074ca5bb2b2702374d6fa17fab410f448bc7c938fcef3ebc07ea38452bc3",
        "palette": "aae08851d4eecd4331298f0a1fbccafcb51830d2d1dfc74fe993692217fcb204",
    }.items():
        if hashlib.sha256(data[Path("src") / f"{name}.rs"]).hexdigest() != pin:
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
    # Mutate only the pointer assignment, not keyboard or accessibility activation.
    region = code.partition("pub fn show(")[0] if old == "*tool = brush;" else code
    # Disable the pre-layout close only; the same-pass close must stay intact.
    if file == "workspace":
        region = code.partition('egui::Panel::top("menu")')[0]
    if (region.count(old) != 1 or old not in code.partition("#[test]")[0] or "\n" in old + new
            or test in expected or not body.startswith("fn " + test.split("::")[-1] + "(")
            or not assertion.startswith(("assert!(", "assert_eq!(")) or test not in tests):
        sys.exit(f"unexpected mutation or assertion site: {test}")
    mutant[p] = code.replace(old, new, 1).encode()
    expected[test] = (owner, str(line))
    print(f"{p}: {old} -> {new}\n  expect {test} at {owner}:{line}", flush=True)

change("palette", "*tool = brush;", "*tool = if brush == Tool::Wall { Tool::Floor } else { brush };",
       "palette::palette_fits_at_each_corner_and_selects_the_same_brush", 268)
# Keep height so the left-side keyboard popup remains valid. egui's initial
# default width (600) misplaces the first popup on a right-edge release.
change("palette", ".default_size(SIZE)", ".default_height(SIZE.y)",
       "palette::first_right_click_stays_open_at_both_ui_scales", 319)
# Keep all press guards and history routing. Only lose cancellation of an
# already armed stroke when P and Save both route before its release.
change("canvas", "if opening || blocked {", "if opening {",
       "shortcuts::tests::a_shortcut_dismissing_the_palette_cannot_paint_through_it", 995)
change("palette", "if input.key_pressed(egui::Key::Escape) {", "if false {",
       "shortcuts::tests::palette_dismissals_cannot_pick_another_tool_or_edit_the_map", 1059)
change("palette", "moved_too_far(start, event, limits.max_click_dist)", "moved_too_far(start, event, f32::INFINITY)",
       "shortcuts::tests::a_palette_drag_or_hold_cannot_steal_a_later_click", 1040)
change("shortcuts", "crate::palette::clicks_only(ctx)", "ctx.input(|i| i.pointer.primary_clicked()) || crate::palette::clicks_only(ctx)",
       "shortcuts::tests::cancelling_a_batched_stroke_preserves_both_history_branches", 641)
change("canvas", "self.cancelled_secondary = cancel && i.pointer.secondary_down();", "self.cancelled_secondary = false;",
       "shortcuts::tests::losing_and_regaining_focus_in_one_batch_cancels_map_gestures", 898)
change("workspace", "egui::Popup::close_all(root.ctx());", "();",
       "shortcuts::tests::a_menu_cannot_act_behind_the_palette", 1286)
controls = tests - expected.keys()
if len(controls) != 14 or len(expected) != 8 or not {
    "input::digit_repeats_and_releases_follow_the_original_press",
    "shortcuts::tests::a_map_click_cannot_use_a_stale_brush_after_a_panel_press",
}.issubset(controls):
    sys.exit("unexpected test inventory")
print("source sha256:", hashlib.sha256(b"".join(source.values())).hexdigest(), flush=True)
print("mutant sha256:", hashlib.sha256(b"".join(mutant.values())).hexdigest(), flush=True)
if dry:
    print("DRY RUN: pinned sources, eight mutations and fourteen controls checked; no writes or Cargo.")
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
print(run.stdout.replace(str(root), "<archive>").replace(str(Path.home()), "<home>"), end="")
passed = re.findall(r"^test (\S+) \.\.\. ok$", run.stdout, re.M)
failed = re.findall(r"^test (\S+) \.\.\. FAILED$", run.stdout, re.M)
panics = re.findall(r"^thread '([^']+)' [^\n]*?panicked at (?:[^\n]*/)?src/(\w+\.rs):(\d+):\d+:$", run.stdout, re.M)
summary = "test result: FAILED. 14 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out;"
if (run.returncode != 101 or summary not in run.stdout or sorted(passed) != sorted(controls)
        or sorted(failed) != sorted(expected)
        or sorted(panics) != sorted((name, *site) for name, site in expected.items())):
    sys.exit("FAIL: missing, unrelated or wrong-site result")
print("PASS: all eight predicted assertions failed, fourteen controls passed, original source verified.")
