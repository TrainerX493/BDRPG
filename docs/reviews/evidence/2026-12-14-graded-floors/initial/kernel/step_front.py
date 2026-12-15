#!/usr/bin/env python3
"""Replay one cosmetic step-front negative in a detached synthetic worktree only."""
import subprocess
import sys
from pathlib import Path

repo = Path(sys.argv[1])
base = "befc973de8872fa473dd886bb851732b9d3e213f"
test = "stepped_fronts_belong_only_to_clear_unambiguous_ordinary_rises"
cmd = ["cargo", "test", "--locked", "--offline", "--test", "graded_floors", "--", test, "--exact"]
path = repo / "src/navigation.rs"
saved = path.read_bytes()
guard = ".all(|b| b.kind != BoundaryKind::Opening)"
assert saved.decode().count(guard) == 1
assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip() == base
assert not subprocess.check_output(["git", "--no-optional-locks", "status", "--porcelain"], cwd=repo)
try:
    path.write_text(saved.decode().replace(guard, ".all(|_| true)", 1))
    out = subprocess.run(cmd, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    assert out.returncode == 101 and f"test {test} ... FAILED" in out.stdout, out.stdout
    print(f"REJECTED draw-through-opening: {test}", flush=True)
finally:
    path.write_bytes(saved)
out = subprocess.run(cmd, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
assert out.returncode == 0 and f"test {test} ... ok" in out.stdout, out.stdout
assert not subprocess.check_output(["git", "--no-optional-locks", "status", "--porcelain"], cwd=repo)
print(f"Restored clean {base}: {test} passed")
