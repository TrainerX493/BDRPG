#!/usr/bin/env python3
"""Tests for tools/mutants-report.py, the summary of the sharded mutation workflow."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(__file__).resolve().parents[1] / "tools/mutants-report.py"


def mutant(i):
    return f"src/lib.rs:{i}:1: replace f{i} -> bool with true"


class Report(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)

    def tearDown(self):
        self.dir.cleanup()

    def shard(self, shard, shards=2, status=0, given=3, budget=100, **lists):
        """Write one shard's mutants.out: `given` mutants, and the lists named in `lists`."""
        folder = self.root / f"shard-{shard}"
        folder.mkdir()
        (folder / "run.json").write_text(json.dumps(
            {"shard": shard, "shards": shards, "status": status, "budget_minutes": budget}))
        if given is not None:
            (folder / "mutants.json").write_text(json.dumps([{"name": mutant(i)} for i in range(given)]))
        for kind, lines in lists.items():
            (folder / f"{kind}.txt").write_text("".join(line + "\n" for line in lines))
        return folder

    def run_tool(self, *args):
        result = subprocess.run([sys.executable, "-IB", str(TOOL), *map(str, args)],
                                capture_output=True, text=True, check=False)
        return result.returncode, result.stdout, result.stderr

    def test_complete_shards_merge_counts_and_survivors(self):
        a = self.shard(1, status=2, caught=[mutant(0)], missed=[mutant(9)], timeout=[], unviable=[mutant(1)])
        b = self.shard(2, status=2, caught=[mutant(2), mutant(3)], missed=[mutant(4)], timeout=[], unviable=[])
        status, out, err = self.run_tool("--shards", 2, b, a)
        self.assertEqual(status, 0, err)
        self.assertIn("All 2 shards finished every mutant they were given.", out)
        self.assertIn("| 1 of 2 | 2 | 3 of 3 | 1 | 1 | 0 | 1 |", out)
        self.assertIn("| 2 of 2 | 2 | 3 of 3 | 2 | 1 | 0 | 0 |", out)
        self.assertIn("| **All** | | **6 of 6** | **3** | **2** | **0** | **1** |", out)
        self.assertIn(f"```\n{mutant(4)}\n{mutant(9)}\n```", out)
        self.assertNotIn("Incomplete", out)

    def test_stopped_shard_reports_what_it_finished(self):
        a = self.shard(1, status=124, given=5, budget=100, caught=[mutant(0), mutant(1)], missed=[mutant(2)])
        status, out, err = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("## Mutation testing: shard 1 of 2", out)
        self.assertIn("**Incomplete:** This shard did not finish.", out)
        self.assertIn("- Shard 1: stopped at its 100-minute budget after 3 of 5", out)
        self.assertIn("| 1 of 2 | 124 | 3 of 5 | 2 | 1 | not produced | not produced |", out)
        self.assertIn(mutant(2), out)
        self.assertIn("incomplete", err)

    def test_one_complete_shard(self):
        a = self.shard(2, status=0, caught=[mutant(0), mutant(1)], unviable=[mutant(2)])
        status, out, err = self.run_tool(a)
        self.assertEqual(status, 0, err)
        self.assertIn("## Mutation testing: shard 2 of 2\n\nThis shard finished every mutant it was given.", out)
        self.assertNotIn("**All**", out)
        self.assertNotIn("Survived", out)

    def test_killed_after_the_budget_counts_as_stopped(self):
        a = self.shard(1, status=137, given=2, caught=[mutant(0)])
        status, out, _ = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("stopped at its 100-minute budget after 1 of 2", out)

    def test_missing_shard_is_reported(self):
        a = self.shard(1, shards=3, caught=[mutant(0), mutant(1), mutant(2)])
        c = self.shard(3, shards=3, caught=[mutant(0), mutant(1), mutant(2)])
        status, out, _ = self.run_tool("--shards", 3, a, c)
        self.assertEqual(status, 1)
        self.assertIn("**Incomplete:** 2 of 3 shards finished.", out)
        self.assertIn("- Shard 2: no results", out)

    def test_no_results_at_all(self):
        status, out, _ = self.run_tool("--shards", 2)
        self.assertEqual(status, 1)
        self.assertIn("**Incomplete:** 0 of 2 shards finished.", out)
        self.assertIn("- Shard 1: no results", out)
        self.assertIn("- Shard 2: no results", out)

    def test_cargo_mutants_failure_is_not_a_result(self):
        a = self.shard(1, status=4, given=None)
        status, out, _ = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("- Shard 1: failed with cargo-mutants exit status 4", out)
        self.assertIn("| 1 of 2 | 4 | 0 of ? | not produced |", out)

    def test_result_status_with_unfinished_mutants_is_incomplete(self):
        a = self.shard(1, status=0, given=3, caught=[mutant(0), mutant(1)])
        status, out, _ = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("- Shard 1: finished 2 of 3 mutants", out)

    def test_duplicate_shard_is_rejected(self):
        a = self.shard(1, caught=[mutant(0), mutant(1), mutant(2)])
        status, _, err = self.run_tool(a, a)
        self.assertEqual(status, 1)
        self.assertIn("the same shard appears twice", err)

    def test_shard_count_must_agree(self):
        a = self.shard(1, shards=8, caught=[mutant(0), mutant(1), mutant(2)])
        status, _, err = self.run_tool("--shards", 4, a)
        self.assertEqual(status, 1)
        self.assertIn("shards disagree on the shard count: [4, 8]", err)
        b = self.shard(5, shards=4, caught=[mutant(0), mutant(1), mutant(2)])
        status, _, err = self.run_tool(b)
        self.assertEqual(status, 1)
        self.assertIn("shards disagree", err)

    def test_unreadable_run_json_is_rejected(self):
        folder = self.root / "broken"
        folder.mkdir()
        (folder / "run.json").write_text("{")
        status, _, err = self.run_tool(folder)
        self.assertEqual(status, 1)
        self.assertIn("unreadable run.json", err)


if __name__ == "__main__":
    unittest.main()
