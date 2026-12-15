"""Run bounded negative controls in a disposable checkout of the exact R2 kernel."""
from os import environ
from pathlib import Path
from subprocess import run
import sys

PIN = "d597d387a9a68be8dcf57e33a3f47bd49a32d461"
CASES = [
    (
        "split_equal_plane", "src/navigation/profile.rs",
        ".filter(|next| pitch(**next) == grade)",
        ".filter(|next| pitch(**next) == grade && next.from == NodeId(0))",
        "graded_planes", "continuous_smooth_run_uses_center_anchors_and_actual_support_through_each_stop",
    ),
    (
        "wrong_standing_base", "src/navigation/profile.rs",
        "tile.rise[0].max(tile.rise[1]).max(0) * i128::from(dims.body_width_mm);",
        "tile.rise[0].max(tile.rise[1]).max(0) * i128::from(dims.body_width_mm) / 2;",
        "graded_planes", "exact_standing_clearance_uses_supported_foot_at_toe_middle_and_crest",
    ),
    (
        "retain_phantom_flat", "src/navigation.rs",
        "exact_solids.push((source, shape));\n                            }\n                        }\n                        continue;",
        "exact_solids.push((source, shape));\n                            }\n                        }",
        "graded_planes", "continuous_smooth_run_uses_center_anchors_and_actual_support_through_each_stop",
    ),
    (
        "wrong_actual_step_limit", "src/navigation/profile.rs",
        "> i128::from(dims.step_mm10()) * den;",
        "> 2 * i128::from(dims.step_mm10()) * den;",
        "graded_planes", "a_side_step_checks_its_actual_rise_without_creating_or_redirecting_a_link",
    ),
    (
        "fill_air_beneath_the_plane", "src/navigation/exact.rs",
        "for head in [false, true]", "for head in [false]",
        "graded_planes", "a_thin_profile_preserves_an_underpass_and_still_checks_actual_headroom",
    ),
    (
        "snip_custom_subgrid", "src/navigation/exact.rs",
        "let edge = |v| i128::from(v) * i128::from(self.dimensions.cell_mm);",
        "let edge = |v| (i128::from(v) * i128::from(self.dimensions.cell_mm)).div_euclid(self.density) * self.density;",
        "graded_contacts", "tiny_positive_overlap_does_not_disappear_at_large_signed_coordinates",
    ),
    (
        "drop_removed_half_flight_guard", "src/navigation/profile.rs",
        "for delta in [0, dy]", "for delta in [dy]",
        "graded_contacts", "removing_a_flat_half_does_not_change_a_preexisting_flight_verdict",
    ),
    (
        "change_the_unrelated_solver", "src/navigation.rs",
        "if changes.sweep(route.points(), 1).is_some() {",
        "if changes.sweep(route.points(), 1).is_some() || true {",
        "graded_contacts", "toggling_a_distant_ramp_keeps_the_existing_ordinary_clearance_result",
    ),
]

def check(cmd, cwd):
    return run(cmd, cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()

def main():
    checkout = Path(sys.argv[1]).resolve()
    assert checkout.name == "review-grade-plane-mutants", "use the named disposable checkout"
    assert check(["git", "rev-parse", "HEAD"], checkout) == PIN
    assert not check(["git", "status", "--porcelain"], checkout)
    for name, file, replace, insert, target, case in CASES:
        source = checkout / file
        clean = source.read_text()
        assert clean.count(replace) == 1, f"{name}: mutation anchor changed"
        try:
            source.write_text(clean.replace(replace, insert, 1))
            p = run(
                [environ.get("CARGO", "cargo"), "test", "--locked", "--offline",
                 "--test", target, "--", case, "--exact"],
                cwd=checkout, capture_output=True, text=True
            )
            if not (p.returncode == 101 and f"test {case} ... FAILED" in p.stdout
                    and "0 passed; 1 failed" in p.stdout):
                print(p.stdout, p.stderr, file=sys.stderr)
                raise RuntimeError(f"{name}: expected specific behavior failure, not compiler error")
            why = next((r.strip() for r in p.stdout.splitlines()
                        if "assertion" in r or "panicked" in r), "expected named failure")
            print(f"{name} -> expected RED: {case}; {why.split(' at ')[0]}", flush=True)
        finally:
            source.write_text(clean)
    assert not check(["git", "status", "--porcelain"], checkout)
    for suite in ["graded_planes", "graded_contacts"]:
        p = run([environ.get("CARGO", "cargo"), "test", "--locked", "--offline", "--test", suite],
                cwd=checkout, capture_output=True, text=True, check=True)
        summary = next(s for s in p.stdout.splitlines() if s.startswith("test result:"))
        print(f"restored {suite}: {summary}", flush=True)

if __name__ == "__main__":
    main()
