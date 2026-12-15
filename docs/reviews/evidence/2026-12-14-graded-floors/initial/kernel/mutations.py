#!/usr/bin/env python3
"""Mutation replay for synthetic graded-floor tests only. Use a fresh detached checkout."""
import os
import re
import subprocess
import sys
from pathlib import Path

BASE = "298e763599cd2572f27ae289b8c3169eb9b7c695"
CASES = [
    ("wrong-step-units", "dungeon.rs", "self.dimensions.step_mm10() /", "i64::from(self.dimensions.step_mm) /",
     "one_move_per_real_tile_space_with_exact_tenths"),
    ("round-half-toward-zero", "spatial.rs", "self.0.abs() + 5", "self.0.abs() + 4",
     "entered_tenths_do_not_round_to_the_canvas_band_or_change_old_wire_values"),
    ("legacy-encoder-rounds", "spatial.rs", '''let level = self
            .whole_level()
            .ok_or_else(|| serde::ser::Error::custom("fractional elevation needs cardinal v3"))?;''',
     "let level = self.rounded_level();",
     "entered_tenths_do_not_round_to_the_canvas_band_or_change_old_wire_values"),
    ("float-first-headroom", "navigation/collision.rs", "self.insert_height(source, block, 10.0, None);",
     "self.insert_with_low_y(source, block, block.min[1] - f64::from(self.dimensions.body_height_mm), None);",
     "odd_increment_uses_exact_reach_and_clearance_before_permission"),
    ("boxed-ramp", "navigation/collision.rs", "if let Some(incline) = incline {",
     "if let Some(incline) = incline.filter(|_| false) {",
     "smooth_uses_a_shared_wedge_and_stops_on_the_next_tile_in_either_direction"),
    ("ignore-reverse-ambiguity", "navigation/grade.rs", "            || !unique_on_face(dungeon, links, to, back)\n", "",
     "a_wall_or_ambiguous_stack_never_selects_a_ramp_or_opens_a_route"),
    ("bypass-ramp-clearance", "navigation.rs", '''                        collision
                            .sweep(route.points())
                            .map_or(Traversal::Walk, Traversal::Blocked)''',
     '''                        if grade::smooth(&grades.ramps, *link) {
                            Traversal::Walk
                        } else {
                            collision.sweep(route.points()).map_or(Traversal::Walk, Traversal::Blocked)
                        }''',
     "a_low_roof_on_only_the_ramp_never_falls_back_to_the_clear_step"),
    ("ignore-authored-lintel", "navigation.rs",
     "                solids.insert_flat(Obstruction::AuthoredBoundary(edge, boundary.id), block);",
     """                if boundary.kind != BoundaryKind::Door {
                    solids.insert_flat(Obstruction::AuthoredBoundary(edge, boundary.id), block);
                }""",
     "the_upper_lintel_grazes_a_ramp_at_full_height_and_blocks_one_mm_short"),
    ("allow-steeper-ramp", "navigation/grade.rs", "(upper10 - lower10) * 2 > max_run2 * 10",
     "(upper10 - lower10) * 2 > max_run2 * 100",
     "a_steep_request_and_an_existing_flight_keep_their_old_behavior"),
    ("overwrite-flight-face", "navigation/grade.rs",
     '''        } else if legacy_faces.contains(&(from, ascent.heading().index()))
            || legacy_faces.contains(&(to, back.heading().index()))
        {''',
     '''        } else if false && (legacy_faces.contains(&(from, ascent.heading().index()))
            || legacy_faces.contains(&(to, back.heading().index()))) {''',
     "a_steep_request_and_an_existing_flight_keep_their_old_behavior"),
    ("rounded-foot-height", "navigation/grade.rs", "(point[1] * 10.0).round() / 10_000.0",
     "point[1].round() / 1000.0",
     "odd_dimensions_and_signed_map_limits_keep_the_ramp_clear_both_ways"),
    ("orphan-preference", "dungeon.rs", "                self.floors.remove(&id);\n                self.smooth_uphill.remove(&id);",
     "                self.floors.remove(&id);",
     "smooth_is_an_undoable_floor_preference_not_a_second_identity"),
]


def run(repo, command):
    return subprocess.run(command, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                          env={**os.environ, "CARGO_BUILD_JOBS": "2"})


def check(repo, command):
    result = run(repo, command)
    if result.returncode:
        sys.exit(result.stdout)
    return result.stdout.strip()


def main(repo, mode):
    assert check(repo, ["git", "rev-parse", "HEAD"]) == BASE
    assert not check(repo, ["git", "--no-optional-locks", "status", "--porcelain"])
    assert mode in ("verify", "mutate")
    # Verify every replacement before changing any file.
    for _, path, old, _, _ in CASES:
        assert (repo / "src" / path).read_text().count(old) == 1, (path, old)
    if mode == "verify":
        print(f"{len(CASES)} controls match pinned synthetic sources")
        return
    command = ["cargo", "test", "--locked", "--offline", "--test", "graded_floors", "--"]
    for label, path, old, new, test in CASES:
        target = repo / "src" / path
        saved = target.read_bytes()
        try:
            target.write_text(saved.decode().replace(old, new, 1))
            out = run(repo, command + [test, "--exact"])
            if out.returncode != 101 or not re.search(rf"^test {test} \.\.\. FAILED$", out.stdout, re.M):
                sys.exit(f"Control did not fail the intended test: {label}\n{out.stdout}")
            print(f"REJECTED {label}: {test}", flush=True)
        finally:
            target.write_bytes(saved)
    assert not check(repo, ["git", "--no-optional-locks", "status", "--porcelain"])
    output = check(repo, command)
    summary = next(line for line in output.splitlines() if line.startswith("test result:"))
    print(f"Restored clean {BASE}: {summary}")


if __name__ == "__main__":
    if len(sys.argv) != 3 or not __debug__:
        sys.exit("Usage: python3 -B mutations.py DISPOSABLE_CHECKOUT verify|mutate")
    main(Path(sys.argv[1]), sys.argv[2])
