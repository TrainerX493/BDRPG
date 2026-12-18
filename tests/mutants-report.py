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

    def shard(self, shard, shards=2, status=0, given=3, budget=100, folder=None, minutes=..., **lists):
        """Write one shard's folder: run.json, and a mutants.out with `given` mutants and `lists`."""
        if minutes is ...:
            minutes = budget + 5 if status in (124, 137) else 30
        folder = folder or self.root / f"shard-{shard}"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "run.json").write_text(json.dumps(
            {"shard": shard, "shards": shards, "status": status, "budget_minutes": budget, "minutes": minutes}))
        out = folder / "mutants.out"
        out.mkdir()
        if given is not None:
            (out / "mutants.json").write_text(json.dumps([{"name": mutant(i)} for i in range(given)]))
        for kind, lines in lists.items():
            (out / f"{kind}.txt").write_text("".join(line + "\n" for line in lines))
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
        self.assertIn("| **Reported shards** | | **6 of 6** |", out)

    def test_no_results_at_all(self):
        for args in ((), ("--root", self.root)):
            with self.subTest(args=args):
                status, out, _ = self.run_tool("--shards", 2, *args)
                self.assertEqual(status, 1)
                self.assertIn("**Incomplete:** 0 of 2 shards finished.", out)
                for k in (1, 2):
                    self.assertIn(f"- Shard {k}: no results (the job was cancelled, "
                                  "timed out or failed before uploading)", out)
                self.assertNotIn("anonymous artifact", out)
                self.assertNotIn("| Shard |", out)

    def test_stopped_shard_beside_a_complete_one(self):
        a = self.shard(1, status=124, given=5, caught=[mutant(0), mutant(1)], missed=[mutant(2)])
        b = self.shard(2, status=0, caught=[mutant(0), mutant(1), mutant(2)])
        status, out, _ = self.run_tool("--shards", 2, a, b)
        self.assertEqual(status, 1)
        self.assertIn("**Incomplete:** 1 of 2 shards finished.", out)
        self.assertIn("- Shard 1: stopped at its 100-minute budget after 3 of 5", out)
        self.assertNotIn("- Shard 2:", out)
        self.assertIn("| **Reported shards** | | **6 of 8** | **5** | **1** |", out)

    def test_cargo_mutants_failure_is_not_a_result(self):
        a = self.shard(1, status=4, given=None)
        status, out, _ = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("- Shard 1: failed with cargo-mutants exit status 4", out)
        self.assertIn("| 1 of 2 | 4 | 0 of ? | not produced |", out)

        b = self.shard(2, caught=[mutant(0), mutant(1), mutant(2)])
        status, out, _ = self.run_tool("--shards", 2, a, b)
        self.assertEqual(status, 1)
        self.assertIn("| **Reported shards** | | **3 of ?** | **3** |", out)

    def test_result_status_with_unfinished_mutants_is_incomplete(self):
        a = self.shard(1, status=0, given=3, caught=[mutant(0), mutant(1)])
        status, out, _ = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("- Shard 1: finished 2 of 3 mutants", out)

    def test_duplicate_shard_is_rejected(self):
        a = self.shard(1, caught=[mutant(0), mutant(1), mutant(2)])
        status, out, err = self.run_tool(a, a)
        self.assertEqual(status, 1)
        self.assertIn("the same shard appears twice", err)
        self.assertIn("**Cannot summarize:** the same shard appears twice: [1, 1]", out)

    def test_shard_count_must_agree(self):
        a = self.shard(1, shards=8, caught=[mutant(0), mutant(1), mutant(2)])
        status, _, err = self.run_tool("--shards", 4, a)
        self.assertEqual(status, 1)
        self.assertIn("shards disagree on the shard count: [4, 8]", err)
        b = self.shard(5, shards=4, caught=[mutant(0), mutant(1), mutant(2)])
        status, out, err = self.run_tool(b)
        self.assertEqual(status, 1)
        self.assertIn("shards disagree", err)
        self.assertIn("**Cannot summarize:** shards disagree", out)

    def test_shards_count_from_one(self):
        a = self.shard(0, shards=2, caught=[mutant(0), mutant(1), mutant(2)])
        status, _, err = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("shards disagree on the shard count: [2], shards [0]", err)

    def test_unreadable_run_json_is_reported_beside_the_others(self):
        a = self.shard(1, caught=[mutant(0), mutant(1), mutant(2)])
        b = self.shard(2, caught=[mutant(0), mutant(1), mutant(2)])
        broken = self.root / "broken"
        broken.mkdir()
        (broken / "run.json").write_text("{")
        status, out, err = self.run_tool(a, b, broken)
        self.assertEqual(status, 1)
        self.assertIn("**Incomplete:** 2 of 2 shards finished.", out)
        self.assertIn(f"- `{broken}`: unreadable run.json (JSONDecodeError", out)
        self.assertIn("| **Reported shards** | | **6 of 6** |", out)
        self.assertIn("incomplete", err)

    def test_one_shard_beside_an_unreadable_folder_is_not_called_complete(self):
        a = self.shard(1, caught=[mutant(0), mutant(1), mutant(2)])
        empty = self.root / "no-run"
        empty.mkdir()
        status, out, _ = self.run_tool(a, empty)
        self.assertEqual(status, 1)
        self.assertTrue(out.startswith("## Mutation testing\n\n**Incomplete:** 1 of 1 shards finished."), out)
        self.assertNotIn("This shard", out)

    def test_nothing_to_summarize_is_a_usage_error(self):
        status, _, err = self.run_tool()
        self.assertEqual(status, 2)
        self.assertIn("give at least one folder, --root, or --shards", err)

    def test_folder_without_run_json_is_reported_beside_the_others(self):
        a = self.shard(1, caught=[mutant(0), mutant(1), mutant(2)])
        b = self.shard(2, caught=[mutant(0), mutant(1), mutant(2)])
        empty = self.root / "no-run"
        empty.mkdir()
        (empty / "mutants.out").mkdir()
        (empty / "mutants.out" / "caught.txt").write_text(mutant(5) + "\n")
        status, out, _ = self.run_tool("--shards", 2, a, b, empty)
        self.assertEqual(status, 1)
        self.assertIn(f"- `{empty}`: no run.json, so its results can't be counted", out)
        self.assertIn("| 1 of 2 |", out)
        self.assertIn("| 2 of 2 |", out)

    def test_root_finds_one_artifact_unpacked_in_place(self):
        # download-artifact unpacks a lone match straight into its path instead of into a folder
        # named after the artifact, so the path holds run.json and mutants.out with its own
        # log/ and diff/ folders.
        shards = self.root / "shards"
        self.shard(3, shards=8, status=2, folder=shards, caught=[mutant(0), mutant(1)], missed=[mutant(2)])
        for sub in ("log", "diff"):
            (shards / "mutants.out" / sub).mkdir()
            (shards / "mutants.out" / sub / "x.log").write_text("not a shard\n")
        status, out, err = self.run_tool("--shards", 8, "--root", shards)
        self.assertEqual(status, 1)
        self.assertIn("**Incomplete:** 1 of 8 shards finished.", out)
        for k in (1, 2, 4, 5, 6, 7, 8):
            self.assertIn(f"- Shard {k}: no results", out)
        self.assertIn("| 3 of 8 | 2 | 3 of 3 | 2 | 1 | not produced | not produced |", out)
        self.assertNotIn("log", out)
        self.assertIn("incomplete", err)

    def test_root_reports_anonymous_artifact_without_run_json(self):
        shards = self.root / "shards"
        results = shards / "mutants.out"
        results.mkdir(parents=True)
        (results / "missed.txt").write_text(mutant(1) + "\n")
        status, out, err = self.run_tool("--shards", 2, "--root", shards)
        self.assertEqual(status, 1, err)
        self.assertIn("**Incomplete:** 0 of 2 shards could be verified as finished.", out)
        self.assertIn("Only finished outcomes that could be attributed to a shard are counted.", out)
        self.assertNotIn("were not tested", out)
        self.assertIn(f"- `{shards}`: anonymous artifact has no run.json, "
                      "so its shard is unknown and its results can't be counted", out)
        for k in (1, 2):
            self.assertIn(f"- Shard {k}: no results could be attributed to this shard", out)
        self.assertNotIn("failed before uploading", out)
        self.assertNotIn("| Shard |", out)
        self.assertNotIn(mutant(1), out)
        self.assertIn("incomplete", err)

    def test_root_reports_anonymous_artifact_with_unreadable_run_json(self):
        shards = self.shard(1, given=1, folder=self.root / "shards", missed=[mutant(1)])
        (shards / "run.json").write_text('{"shard": 1,')
        status, out, err = self.run_tool("--shards", 2, "--root", shards)
        self.assertEqual(status, 1, err)
        self.assertIn(f"- `{shards}`: unreadable run.json (JSONDecodeError", out)
        for k in (1, 2):
            self.assertIn(f"- Shard {k}: no results could be attributed to this shard", out)
        self.assertIn("**Incomplete:** 0 of 2 shards could be verified as finished.", out)
        self.assertIn("Only finished outcomes that could be attributed to a shard are counted.", out)
        self.assertIn("the artifact's shard is unknown and its results can't be counted", out)
        self.assertNotIn("were not tested", out)
        self.assertNotIn("failed before uploading", out)
        self.assertNotIn("| Shard |", out)
        self.assertNotIn(mutant(1), out)
        self.assertIn("incomplete", err)

    def test_numbered_root_with_unreadable_run_json_is_not_anonymous(self):
        shard = self.shard(1, given=1, folder=self.root / "mutants-shard-1", missed=[mutant(1)])
        (shard / "run.json").write_text("{")
        status, out, err = self.run_tool("--shards", 2, "--root", shard)
        self.assertEqual(status, 1, err)
        self.assertIn(f"- `{shard}`: unreadable run.json (JSONDecodeError", out)
        self.assertNotIn("- Shard 1:", out)
        self.assertIn("- Shard 2: no results (the job was cancelled, "
                      "timed out or failed before uploading)", out)
        self.assertNotIn("could be attributed to this shard", out)
        self.assertNotIn(mutant(1), out)
        self.assertIn("incomplete", err)

    def test_root_finds_artifacts_in_named_folders(self):
        shards = self.root / "shards"
        for k in (1, 2):
            self.shard(k, folder=shards / f"mutants-shard-{k}", caught=[mutant(0), mutant(1), mutant(2)])
        status, out, err = self.run_tool("--shards", 2, "--root", shards)
        self.assertEqual(status, 0, err)
        self.assertIn("All 2 shards finished every mutant they were given.", out)

    def test_root_reports_an_artifact_without_run_json(self):
        shards = self.root / "shards"
        self.shard(1, shards=4, status=2, given=1, folder=shards / "mutants-shard-1", missed=[mutant(1)])
        self.shard(2, shards=4, given=1, folder=shards / "mutants-shard-2", caught=[mutant(2)])
        broken = shards / "mutants-shard-3"
        (broken / "mutants.out").mkdir(parents=True)
        (broken / "mutants.out" / "missed.txt").write_text(mutant(3) + "\n")
        status, out, err = self.run_tool("--shards", 4, "--root", shards)
        self.assertEqual(status, 1, err)
        self.assertIn("**Incomplete:** 2 of 4 shards finished.", out)
        self.assertIn(f"- `{broken}`: no run.json, so its results can't be counted", out)
        self.assertNotIn("- Shard 3: no results", out)
        self.assertIn("- Shard 4: no results", out)
        self.assertIn("| 1 of 4 | 2 | 1 of 1 | not produced | 1 |", out)
        self.assertIn("| 2 of 4 | 0 | 1 of 1 | 1 | not produced |", out)
        self.assertIn("| **Reported shards** | | **2 of 2** | **1** | **1** |", out)
        self.assertNotIn("| **All** |", out)
        self.assertIn(mutant(1), out)
        self.assertNotIn(mutant(3), out)
        self.assertIn("incomplete", err)

    def test_root_finds_nested_artifacts_without_counting_the_wrapper(self):
        shards = self.root / "shards"
        self.shard(1, given=1, folder=shards / "mutants-shard-1" / "mutants-shard", caught=[mutant(0)])
        self.shard(2, given=1, folder=shards / "export" / "mutants-shard-2", caught=[mutant(1)])
        status, out, err = self.run_tool("--shards", 2, "--root", shards)
        self.assertEqual(status, 0, err)
        self.assertIn("All 2 shards finished every mutant they were given.", out)
        self.assertIn("| **All** | | **2 of 2** | **2** |", out)

    def test_job_that_ended_before_cargo_mutants_did(self):
        a = self.shard(1, status=None, given=4, caught=[mutant(0)])
        status, out, _ = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("- Shard 1: the job ended before cargo-mutants did (cancelled or out of time), after 1 of 4", out)
        self.assertIn("| 1 of 2 | none | 1 of 4 |", out)

    def test_shard_near_its_budget_gets_a_note_but_passes(self):
        a = self.shard(1, minutes=80, caught=[mutant(0), mutant(1), mutant(2)])
        b = self.shard(2, minutes=70, caught=[mutant(0), mutant(1), mutant(2)])
        status, out, err = self.run_tool("--shards", 2, a, b)
        self.assertEqual(status, 0, err)
        self.assertIn("All 2 shards finished every mutant they were given.", out)
        self.assertIn("**Near the budget:** shard 1 took 80 of its 100 minutes.", out)
        self.assertNotIn("shard 2 took", out)
        self.assertIn("| 1 of 2 | 0 | 3 of 3 | 3 | not produced | not produced | not produced | 80 |", out)

    def test_shard_well_inside_its_budget_gets_no_note(self):
        a = self.shard(1, minutes=30, caught=[mutant(0), mutant(1), mutant(2)])
        status, out, err = self.run_tool(a)
        self.assertEqual(status, 0, err)
        self.assertNotIn("Near the budget", out)
        self.assertIn("| 30 |", out)

    def test_kill_before_the_budget_is_not_called_a_budget_stop(self):
        a = self.shard(1, status=137, given=4, minutes=20, caught=[mutant(0)])
        status, out, _ = self.run_tool(a)
        self.assertEqual(status, 1)
        self.assertIn("- Shard 1: was stopped with exit status 137 after 20 minutes, "
                      "before its 100-minute budget, after 1 of 4", out)
        self.assertNotIn("stopped at its", out)

    def test_kill_after_the_budget_is_a_budget_stop(self):
        a = self.shard(1, status=137, given=4, minutes=105, caught=[mutant(0)])
        _, out, _ = self.run_tool(a)
        self.assertIn("- Shard 1: stopped at its 100-minute budget after 1 of 4", out)

    def test_run_json_without_minutes(self):
        a = self.shard(1, caught=[mutant(0), mutant(1), mutant(2)])
        run = json.loads((a / "run.json").read_text())
        del run["minutes"]
        (a / "run.json").write_text(json.dumps(run))
        status, out, err = self.run_tool(a)
        self.assertEqual(status, 0, err)
        self.assertIn("| 1 of 2 | 0 | 3 of 3 | 3 | not produced | not produced | not produced | ? |", out)

    def test_broken_character_in_a_list_still_counts(self):
        a = self.shard(1, status=2, given=2, caught=[mutant(0)])
        (a / "mutants.out" / "missed.txt").write_bytes(b"src/lib.rs:1:1: half\xff")
        status, out, err = self.run_tool(a)
        self.assertEqual(status, 0, err)
        self.assertIn("| 1 of 2 | 2 | 2 of 2 | 1 | 1 |", out)

    def test_survivors_sort_by_file_then_line_number(self):
        names = ["src/b.rs:118:5: x", "src/b.rs:40:9: y", "src/a.rs:200:1: z", "src/b.rs:40:10: w"]
        a = self.shard(1, status=2, given=4, missed=names)
        _, out, _ = self.run_tool(a)
        self.assertIn("```\nsrc/a.rs:200:1: z\nsrc/b.rs:40:9: y\nsrc/b.rs:40:10: w\nsrc/b.rs:118:5: x\n```", out)

    def test_backticks_in_a_name_cannot_end_the_block(self):
        name = "src/a.rs:1:1: replace ``` with x"
        a = self.shard(1, status=2, given=1, missed=[name])
        _, out, _ = self.run_tool(a)
        self.assertIn(f"````\n{name}\n````", out)


if __name__ == "__main__":
    unittest.main()
