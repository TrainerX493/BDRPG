#!/usr/bin/env python3
"""Deliberate regression replay against the exact synthetic R1 correction."""
import subprocess
from pathlib import Path

SHA = "bc46acc61ab493ba0040a75a07ddc82d823866ca"
TEST = ["cargo", "test", "--offline", "--locked", "--test", "graded_contacts", "--"]
CASES = [
    ("closed-contact-interval", "src/navigation/exact.rs",
     "            first < last", "            first <= last",
     "exact_roof_tangency_on_a_ramp_is_clear_after_translation_and_in_reverse"),
    ("snap-away-subgrid", "src/navigation/exact.rs",
     "let edge = |v| i128::from(v) * i128::from(self.dimensions.cell_mm);",
     "let edge = |v| (i128::from(v) * i128::from(self.dimensions.cell_mm) / self.density) * self.density;",
     "tiny_positive_overlap_does_not_disappear_at_large_signed_coordinates"),
    ("distant-solver-switch", "src/navigation.rs",
     "if smooth || scene.sweep(route.points(), 1, true).is_some() {", "if true {",
     "toggling_a_distant_ramp_keeps_the_existing_ordinary_clearance_result"),
    ("forget-interior-legacy-sweep", "src/navigation.rs",
     "if let Some(ramps) = &candidate_ramps {", "if let Some(ramps) = candidate_ramps.as_ref().filter(|_| false) {",
     "a_ramp_does_not_intrude_into_an_old_flights_arrival_or_interior"),
    ("coarse-legacy-overlap", "src/navigation/exact.rs",
     "if shape.contact(leg[0], leg[1], den).is_some() {", "if { let _ = shape; true } {",
     "an_overhead_flight_can_block_the_ramp_without_being_changed_or_suppressing_its_shape"),
]

def run(command):
    return subprocess.run(command, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)


def guard():
    assert subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() == SHA
    assert not subprocess.check_output(["git", "--no-optional-locks", "status", "--porcelain"], text=True)


guard()
for label, path, old, new, test in CASES:
    source = Path(path)
    saved = source.read_bytes()
    assert saved.decode().count(old) == 1, (label, path)
    try:
        source.write_text(saved.decode().replace(old, new, 1))
        result = run(TEST + [test, "--exact"])
        assert result.returncode == 101 and f"test {test} ... FAILED" in result.stdout, result.stdout
        print(f"REJECTED {label}: {test}", flush=True)
    finally:
        source.write_bytes(saved)
guard()
out = run(TEST)
assert out.returncode == 0, out.stdout
print("Restored clean correction: " + next(line for line in out.stdout.splitlines()
                                          if line.startswith("test result:")), flush=True)
