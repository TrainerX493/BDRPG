#!/usr/bin/env python3
"""Apply one test mutation to a disposable unpacked BDRPG source tree.

Never run a mutated editor. The receipt gives the assertion filter for each case.
"""
import argparse
import difflib
from pathlib import Path

ELEVATION = "desktop/src/workspace/elevation.rs"
SHORTCUTS = "desktop/src/shortcuts.rs"

CASES = {
    "pointer-before-tab": (
        ELEVATION,
        "        if map_press {\n"
        "            single_primary_gesture(&input.events)?.press?;\n",
        "        if map_press {\n"
        "            if before.iter().any(|event| matches!(event, Event::PointerButton { .. })) { return None; }\n"
        "            single_primary_gesture(&input.events)?.press?;\n",
    ),
    "invalid-tab-fallback": (
        ELEVATION,
        "        } else {\n"
        "            resolved = Some(false);\n"
        "        }\n"
        "    }\n"
        "    let rejected = ambiguous_map_tab",
        "        }\n"
        "    }\n"
        "    let rejected = ambiguous_map_tab",
    ),
    "first-release-text": (
        ELEVATION,
        "            resolved = apply_ordered_edits(ui, id, &mut draft, height, start..end).or(resolved);",
        "            let _ = start..end;",
    ),
    "disabled-accesskit": (
        ELEVATION,
        "        if adjust_unfocused(ui, id, height, interactive) {",
        "        if adjust_unfocused(ui, id, height, true) {",
    ),
    "rebound-digit": (
        SHORTCUTS,
        "    if !can_route || elevation_click {",
        "    if !can_route {",
    ),
}

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("case", choices=CASES)
parser.add_argument("source", type=Path)
parser.add_argument("--apply", action="store_true", help="write the displayed diff to disposable source")
args = parser.parse_args()
source = args.source.resolve(strict=True)
if any((root / ".git").exists() for root in (source, *source.parents)):
    parser.error("expected unpacked sources outside any Git checkout")
rel, old, new = CASES[args.case]
target = source / rel
if target.resolve(strict=True) != target or not target.is_file():
    parser.error("expected a regular source file with no symlinks")
original = target.read_text(encoding="utf-8")
if original.count(old) != 1:
    parser.error("expected exactly one match on the unmutated R1 correction")
mutated = original.replace(old, new, 1)
print("".join(difflib.unified_diff(
    original.splitlines(keepends=True),
    mutated.splitlines(keepends=True),
    f"a/{rel}",
    f"b/{rel}",
)), end="")
if args.apply:
    target.write_text(mutated, encoding="utf-8")
