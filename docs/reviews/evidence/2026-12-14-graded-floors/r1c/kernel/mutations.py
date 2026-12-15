"""Fail each named behavior with one local change to the isolated K1b candidate."""
import hashlib
from pathlib import Path
import subprocess
import sys

SEAM = "src/navigation/seam.rs"
NAV = "src/navigation.rs"
CHAIN = "promotion_follows_disagreeing_landings_but_not_beyond_an_agreeing_endpoint"
LAND = "a_promoted_landing_cannot_bypass_clearance_by_taking_a_flight_or_portal"
TANGENT = "rear_and_side_landings_share_exact_grazing_with_every_incident_walk"
ORDER = "promoted_walk_orders_real_contacts_by_direction_before_permission"
CASES = [
    ("keep_legacy_standing", SEAM,
     "let exact = scene.segment(point, point, 1);", "let exact = old;", "graded_seams", TANGENT),
    ("convert_one_direction", SEAM,
     "self.walks.contains(&pair(from, to))",
     "from < to && self.walks.contains(&pair(from, to))", "graded_seams", TANGENT),
    ("stop_after_one_landing", SEAM,
     "if seam.walks.insert(pair(at, to)) {\n                    queue(to, &mut pending);\n                }",
     "seam.walks.insert(pair(at, to));", "graded_seams", CHAIN),
    ("flood_beyond_agreement", SEAM,
     "if old == exact {\n                continue;\n            }", "", "graded_seams", CHAIN),
    ("use_stale_first_contact", NAV,
     """} else if seam.walk(link.from, link.to) {
                                let route = grid.walk(from, to);
                                scene.sweep(route.points(), 1)
                            } else {""",
     """} else if seam.walk(link.from, link.to) {
                                ordinary()
                            } else {""", "graded_seams", ORDER),
    ("ignore_newly_blocked_flight_landing", NAV,
     """                                .or_else(|| seam.blocked_landing(link.from))
                                .or_else(|| seam.blocked_landing(link.to))""",
     "", "graded_seams", LAND),
    ("replace_old_flight_blocker", NAV,
     """collision
                                .sweep(&flight.route)
                                .or_else(|| seam.blocked_landing(link.from))
                                .or_else(|| seam.blocked_landing(link.to))""",
     """seam.blocked_landing(link.from)
                                .or_else(|| seam.blocked_landing(link.to))
                                .or_else(|| collision.sweep(&flight.route))""", "graded_seams", LAND),
    ("ignore_real_replacement_geometry", SEAM,
     "changes.sweep(path.points(), 1).is_none()",
     "changes.sweep(path.points(), 1).is_none() || true", "graded_planes",
     "a_thin_profile_preserves_an_underpass_and_still_checks_actual_headroom"),
]

def run(cmd):
    return subprocess.run(cmd, capture_output=True, text=True, check=False)

def main():
    worktree = Path.cwd()
    assert worktree.name == "review-grade-seam-kernel"
    assert run(["git", "rev-parse", "HEAD"]).stdout.strip() == "b8a474cdf9f19573587e54a246f96527f400d4f3"
    manifest = Path(sys.argv[1])
    before = run(["git", "status", "--porcelain"]).stdout
    contents = {}

    for line in manifest.read_text().splitlines():
        digest, name = line.split("  ", 1)
        path = Path(name)
        data = path.read_bytes()
        assert hashlib.sha256(data).hexdigest() == digest, line
        contents[name] = data

    for name, file, needle, replacement, suite, case in CASES:
        path = Path(file)
        clean = contents[file].decode()
        assert clean.count(needle) == 1, f"{name}: unique anchor not found"
        try:
            path.write_text(clean.replace(needle, replacement, 1))
            result = run(["cargo", "test", "--locked", "--offline", "--test", suite, "--", case, "--exact"])
            if not (result.returncode == 101 and f"test {case} ... FAILED" in result.stdout
                    and "0 passed; 1 failed" in result.stdout):
                print(result.stdout, result.stderr, file=sys.stderr)
                raise RuntimeError(f"{name}: expected a named behavior failure, not a compile failure")
            print(f"{name}: expected RED ({case})", flush=True)
        finally:
            path.write_bytes(contents[file])

    assert before == run(["git", "status", "--porcelain"]).stdout
    assert all(Path(path).read_bytes() == data for path, data in contents.items())
    for suite in ["graded_seams", "graded_planes", "graded_contacts"]:
        result = run(["cargo", "test", "--locked", "--offline", "--test", suite])
        assert result.returncode == 0, (result.stdout, result.stderr)
        summary = next(line for line in result.stdout.splitlines() if line.startswith("test result:"))
        print(f"restored {suite}: {summary}", flush=True)

if __name__ == "__main__":
    main()
