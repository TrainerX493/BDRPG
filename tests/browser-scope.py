#!/usr/bin/env python3
"""Tests for tools/browser-scope.py: real commits in a scratch repository, and a stand-in for GitHub's API."""
from contextlib import redirect_stdout
import copy
from datetime import datetime, timezone
import importlib.util
from io import StringIO
from itertools import count
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

TOOL = Path(__file__).resolve().parents[1] / "tools/browser-scope.py"
spec = importlib.util.spec_from_file_location("browser_scope", TOOL)
scope = importlib.util.module_from_spec(spec)
spec.loader.exec_module(scope)

DOC, LEDGER = "docs/FORMAL-VERIFICATION.md", "docs/reviews/I162-PRODUCTION-COVERAGE.md"
REPOSITORY = "owner/repo"
IDS = count(100)
NOW = datetime(2026, 12, 22, 12, 0, tzinfo=timezone.utc)
FILES = {
    DOC: "proofs\n", LEDGER: "coverage\n", "docs/UI.md": "layout\n", "README.md": "readme\n",
    ".cargo/mutants.toml": "", ".github/workflows/verify.yml": "- run: npx playwright test\n",
    "Cargo.toml": "[package]\n", "Cargo.lock": "", "crates/editor-model/Cargo.toml": "[package]\n",
    "rust-toolchain.toml": 'channel = "1.0.0"\n',
    "editor/build.py": "page\n", "editor/app.js": "draw()\n", "src/passage.rs": "// See docs/FORMAL-VERIFICATION.md\n",
    "package.json": "{}\n", "package-lock.json": "{}\n", "playwright.config.mjs": "\n",
    "tests/browser/workshop.spec.mjs": "\n", "tools/verify.sh": "python3 editor/build.py\n",
    "verification/passage-cases.json": "[]\n",
}
ENV = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_SYSTEM": os.devnull,
       **{f"GIT_{who}_{what}": value for who in ("AUTHOR", "COMMITTER")
          for what, value in (("NAME", "Test"), ("EMAIL", "test@example.invalid"), ("DATE", "2026-12-22T00:00:00Z"))}}


class Base(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.dir.cleanup)
        cls.path = Path(cls.dir.name) / "repo"
        cls.path.mkdir()
        cls.repo = scope.Repo(cls.path)
        cls.git("init", "-q", "-b", "master")
        cls.master = cls.with_map(cls.commit(FILES))

    @classmethod
    def git(cls, *args, text=None):
        return subprocess.run(["git", "-C", str(cls.path), *args], input=text, capture_output=True, check=True,
                              text=True, env=ENV).stdout.strip()

    @classmethod
    def commit(cls, changes, parents=(), mode="100644"):
        """Commit `changes` (path to text, or None to delete) on top of the first parent."""
        stream = ["feature done", "commit refs/heads/scratch", "mark :1",
                  "committer Test <test@example.invalid> 0 +0000", "data 0"]
        stream += [f"{'merge' if i else 'from'} {parent}" for i, parent in enumerate(parents)]
        for path, text in changes.items():
            # A quoted path may hold a newline.
            stream += [f"D {json.dumps(path)}"] if text is None else [
                f"M {mode} inline {json.dumps(path)}", f"data {len(text.encode())}", text]
        text = "\n".join([*stream, "get-mark :1", "reset refs/heads/scratch", "from " + "0" * 40, "", "done", ""])
        return cls.git("fast-import", "--quiet", "--force", text=text)

    @classmethod
    def with_map(cls, commit):
        """`commit` with a freshly reviewed map."""
        reviewed = scope.current_map(cls.repo, cls.commit({scope.MAP: "{}"}, [commit]), [DOC, LEDGER])
        return cls.commit({scope.MAP: json.dumps(reviewed)}, [commit])

    def setUp(self):
        self.runs = {self.master: [self.verify_run(self.master)]}

    def verify_run(self, sha, branch="master", **job):
        job = {"name": "verify", "conclusion": "success", "completed_at": "2026-12-22T11:00:00Z",
               "steps": [{"name": scope.TEST, "conclusion": "success"}]} | job
        return {"id": next(IDS), "head_sha": sha, "event": "push", "head_branch": branch,
                "head_repository": {"full_name": REPOSITORY}, "jobs": [job]}

    def api(self, path):
        if "/workflows/" in path:
            sha = path.split("head_sha=")[1].split("&")[0]
            return {"workflow_runs": copy.deepcopy(self.runs.get(sha, []))}
        [run] = [run for runs in self.runs.values() for run in runs if f"/runs/{run['id']}/jobs" in path]
        return {"jobs": run["jobs"]}

    def event(self, name="pull_request", **fields):
        return {"name": name, "repository": REPOSITORY, "default_branch": "master"} | fields

    def pull(self, changes, base=None, **options):
        """The event for a pull request that makes `changes` on `base`."""
        base = base or self.master
        head = self.commit(changes, [base], **options)
        return self.event(ref="refs/pull/5/merge", sha=self.merge(base, head), head=head, base_ref="master")

    def merge(self, *parents):
        return self.git("commit-tree", f"{parents[-1]}^{{tree}}", "-m", "m", *(a for p in parents for a in ("-p", p)))

    def decide(self, event, repo=None, **options):
        return scope.decide(repo or self.repo, self.api, event, NOW, **options)

    def assertRuns(self, event, reason, **options):
        out = self.decide(event, **options)
        self.assertEqual(out["prediction"], "would run", out)
        self.assertRegex(out["reason"], reason)

    def assertSkips(self, event, **options):
        out = self.decide(event, **options)
        self.assertEqual(out["prediction"], "would skip", out)
        return out


class Changes(Base):
    def test_edits_to_allowlisted_documents_would_skip(self):
        out = self.assertSkips(self.pull({DOC: "new\n", LEDGER: "new\n"}))
        self.assertEqual((out["base"], out["changed"], out["baseline"]),
                         (self.master, 2, self.runs[self.master][0]["id"]))

    def test_everything_that_reaches_the_browser_step_runs(self):
        for path in FILES.keys() - {DOC, LEDGER}:
            with self.subTest(path):
                # An inert edit beside it doesn't hide it.
                self.assertRuns(self.pull({path: "changed\n", DOC: "new\n"}), "is not on the allowlist")

    def test_new_files_and_generated_inputs_run(self):
        for path in ("editor/generated.js", "docs/reviews/I300.md", "target/Passage Workshop.html",
                     "docs/FORMAL-VERIFICATION.md.txt", "docs/formal-verification.md", "a\nb.md", scope.MAP + "x"):
            with self.subTest(path):
                self.assertRuns(self.pull({path: "x\n"}), "is not on the allowlist")

    def test_deleted_and_renamed_documents_run(self):
        self.assertRuns(self.pull({DOC: None}), "was not simply edited")
        self.assertRuns(self.pull({DOC: None, "docs/PROOFS.md": FILES[DOC]}), "(not on the|not simply)")
        self.assertRuns(self.pull({LEDGER: None, DOC: FILES[LEDGER]}), "was not simply edited")

    def test_an_allowlisted_document_that_appears_runs(self):
        base = self.commit({DOC: None}, [self.master])
        self.runs[base] = [self.verify_run(base)]
        self.assertRuns(self.pull({DOC: "back\n"}, base), "was not simply edited")

    def test_a_changed_mode_runs(self):
        self.assertRuns(self.pull({DOC: "new\n"}, mode="100755"), "was not simply edited")
        self.assertRuns(self.pull({DOC: "../editor/app.js"}, mode="120000"), "was not simply edited")
        base = self.commit({DOC: FILES[DOC]}, [self.master], mode="100755")
        self.runs[base] = [self.verify_run(base)]
        self.assertRuns(self.pull({DOC: "new\n"}, base, mode="100755"), "was not simply edited")

    def test_an_unchanged_tree_runs(self):
        self.assertRuns(self.pull({}), "no file changed")


class Events(Base):
    def test_every_push_runs(self):
        sha = self.commit({DOC: "new\n"}, [self.master])
        self.assertRuns(self.event("push", ref="refs/heads/master", sha=sha), "master always runs")
        self.assertRuns(self.event("push", ref="refs/heads/topic", sha=sha), "a branch push always runs")

    def test_other_events_run(self):
        event = self.pull({DOC: "new\n"})
        for name in ("workflow_dispatch", "schedule", "merge_group", "pull_request_target"):
            with self.subTest(name):
                self.assertRuns(event | {"name": name}, "unsupported event")

    def test_a_pull_request_must_be_tested_as_its_own_merge_into_master(self):
        event = self.pull({DOC: "new\n"})
        head = event["head"]
        self.assertRuns(event | {"sha": head}, "not the merge")
        self.assertRuns(event | {"head": self.master}, "not the merge")
        self.assertRuns(event | {"sha": self.merge(self.master, self.commit({}, [head]), head)}, "not the merge")
        self.assertRuns(event | {"base_ref": "topic"}, "not into master")
        self.assertRuns(event | {"ref": "refs/heads/topic"}, "not a pull request's merge")

    def test_an_incomplete_event_runs(self):
        event = self.pull({DOC: "new\n"})
        del event["head"]
        self.assertRuns(event, "could not decide: KeyError")


class Baseline(Base):
    def setUp(self):
        super().setUp()
        self.pull_event = self.pull({DOC: "new\n"})

    def assertBaselineRuns(self, reason, **changes):
        run = self.verify_run(self.master)
        for key, value in changes.items():
            (run if key in run else run["jobs"][0])[key] = value
        self.runs[self.master] = [run]
        self.assertRuns(self.pull_event, reason)

    def test_the_baseline_must_be_this_branchs_own_push_run(self):
        for changes in ({"event": "pull_request"}, {"head_branch": "topic"}, {"head_sha": "1" * 40},
                        {"head_repository": {"full_name": "fork/repo"}}):
            with self.subTest(changes):
                self.assertBaselineRuns("has no Verify push run", **changes)
        self.runs = {}
        self.assertRuns(self.pull_event, "has no Verify push run")

    def test_the_baseline_must_have_finished_and_passed(self):
        self.assertBaselineRuns("had not finished", completed_at=None, conclusion=None)
        self.assertBaselineRuns("had not finished", completed_at="2026-12-22T12:00:01Z")
        for conclusion in ("failure", "cancelled", "skipped", "timed_out"):
            self.assertBaselineRuns("did not pass", conclusion=conclusion)
        self.assertBaselineRuns("is unclear", jobs=[])
        self.assertBaselineRuns("is unclear", jobs=self.verify_run(self.master)["jobs"] * 2)

    def test_the_baseline_must_have_run_the_browser_tests(self):
        for steps in ([], [{"name": scope.TEST, "conclusion": "skipped"}],
                      [{"name": scope.INSTALL, "conclusion": "success"}]):
            self.assertBaselineRuns("did not run the browser tests", steps=steps)

    def test_one_bad_run_of_the_baseline_is_enough_to_run(self):
        bad = self.verify_run(self.master, conclusion="failure")
        self.runs[self.master].append(bad)
        self.assertRuns(self.pull_event, "did not pass")

    def test_an_api_failure_runs(self):
        def broken(path):
            raise RuntimeError("HTTP 403")
        out = scope.decide(self.repo, broken, self.pull_event, NOW)
        self.assertEqual((out["prediction"], out["reason"]), ("would run", "could not decide: RuntimeError: HTTP 403"))


class DependencyMap(Base):
    def after(self, changes, **options):
        """A document edit on a master commit whose map was not reviewed after `changes`."""
        base = self.commit(changes, [self.master], **options)
        self.runs[base] = [self.verify_run(base)]
        return self.pull({DOC: "new\n"}, base)

    def test_a_merged_change_to_how_the_browser_step_works_needs_review(self):
        for changes, reason in (
                ({"editor/build.py": "read docs\n"}, r"pinned: \+ editor/build.py"),
                ({"tests/browser/docs.spec.mjs": "\n"}, r"pinned: \+ tests/browser/docs.spec.mjs"),
                ({".cargo/config.toml": "\n"}, r"pinned: \+ .cargo/config.toml"),
                ({".github/workflows/verify.yml": None}, r"pinned: - .github/workflows/verify.yml"),
                ({"playwright.config.ts": "\n"}, r"root: \+ playwright.config.ts"),
                ({".npmrc": "\n"}, r"root: \+ .npmrc"),
                ({"src/passage.rs": 'include_str!("../docs/FORMAL-VERIFICATION.md")\n'},
                 r"mentions: \+ src/passage.rs"),
                ({"tools/verify.sh": "python3 editor/build.py\ncp x 'target/Passage Workshop.html'\n"},
                 r"mentions: \+ tools/verify.sh"),
                ({"src/new.rs": "// See docs/reviews/I162-PRODUCTION-COVERAGE.md\n"}, r"mentions: \+ src/new.rs")):
            with self.subTest(changes):
                self.assertRuns(self.after(changes), r"map needs review \(\d\): " + reason)
        self.assertRuns(self.after({"editor/extra.js": "../docs/UI.md"}, mode="120000"),
                        r"needs review \(1\): links: \+ editor/extra.js")

    def test_other_merged_changes_do_not(self):
        self.assertSkips(self.after({"editor/app.js": "paint()\n", "src/walk.rs": "fn walk() {}\n",
                                     "docs/UI.md": "See FORMAL-VERIFICATION.md\n",
                                     "docs/reviews/evidence/x/log.txt": "npx playwright\n"}))

    def test_every_watched_file_and_word_is_watched(self):
        for path in (".cargo/mutants.toml", ".github/workflows/verify.yml", "Cargo.lock", "Cargo.toml",
                     "crates/editor-model/Cargo.toml", "editor/build.py", "package-lock.json", "package.json",
                     "playwright.config.mjs", "rust-toolchain.toml", "tests/browser/workshop.spec.mjs"):
            with self.subTest(path):
                self.assertRuns(self.after({path: "changed\n"}), r"map needs review \(\d\): pinned: \+ " + path)
        for text in ("Passage Workshop", "editor/build", "playwright", "npm ci", "npx x", "\0FORMAL-VERIFICATION\0"):
            with self.subTest(text):
                self.assertRuns(self.after({"verification/new.txt": text}), r"mentions: \+ verification/new")
                self.assertRuns(self.after({"tools/new.sh": f"run {text}\n"}), r"review \(1\): mentions: \+ tools/new")

    def test_a_submodule_needs_review(self):
        base = self.git("commit-tree", self.git("mktree", text=self.git("ls-tree", self.master) + "\n"
                                                f"160000 commit {self.master}\tsub\n"), "-p", self.master, "-m", "x")
        self.runs[base] = [self.verify_run(base)]
        self.assertRuns(self.pull({DOC: "new\n"}, base), r"root: \+ sub; links: \+ sub")

    def test_a_pull_request_cannot_change_its_own_rules(self):
        self.assertRuns(self.pull({scope.MAP: "{}"}), "is not on the allowlist")
        # Each edit is allowed by the pull request's own refreshed map, and by nothing on master.
        for edit in ({"editor/app.js": "broken\n"}, {"editor/build.py": f"read {DOC}\n"}):
            with self.subTest(edit):
                head = self.commit(edit, [self.master])
                reviewed = scope.current_map(self.repo, head, [DOC, scope.MAP, *edit])
                event = self.pull({**edit, scope.MAP: json.dumps(reviewed)})
                self.assertRuns(event, "is not on the allowlist")
                # Once that map is on master, it decides.
                merged = event["sha"]
                self.runs[merged] = [self.verify_run(merged)]
                self.assertSkips(self.pull({path: "again\n" for path in edit if path != "editor/build.py"}
                                           | {DOC: "new\n"}, merged))

    def test_a_repeated_line_needs_review(self):
        self.assertRuns(self.after({"src/passage.rs": FILES["src/passage.rs"] * 2}), "repeated or reordered")

    def test_a_long_line_is_cut_in_the_reason(self):
        self.assertLess(len(self.decide(self.after({"tools/new.sh": "npx " + "x" * 10000}))["reason"]), 400)
        base = self.with_map(self.commit({"tools/new.sh": "npx " + "x" * 10000}, [self.master]))
        base = self.commit({"tools/new.sh": None}, [base])
        self.assertRegex(self.decide(self.pull({DOC: "new\n"}, base))["reason"], "^.{,400}$")

    def test_a_missing_or_broken_map_runs(self):
        self.assertRuns(self.after({scope.MAP: None}), "master has no dependency map")
        self.assertRuns(self.after({scope.MAP: "{"}), "could not decide: JSONDecodeError")

    def test_a_replay_may_be_older_than_the_map(self):
        event = self.after({scope.MAP: None})
        self.assertIn("not checked", self.assertSkips(event, replay={"allow": [DOC]})["map"])
        # One that isn't older is checked as usual.
        self.assertRuns(self.after({".npmrc": "\n"}), "map needs review", replay={"allow": [DOC]})


class Checkout(Base):
    """`classify` in clones made the way actions/checkout makes them."""

    def clone(self, event, depth=2):
        ref = f"refs/test/{event['sha']}"
        self.git("update-ref", ref, event["sha"])
        self.git("config", "uploadpack.allowAnySHA1InWant", "true")
        path = Path(tempfile.mkdtemp(dir=self.dir.name))
        for args in (["init", "-q"], ["remote", "add", "origin", self.path.as_uri()],
                     ["fetch", "-q", f"--depth={depth}", "origin", ref], ["checkout", "-q", "FETCH_HEAD"]):
            subprocess.run(["git", "-C", str(path), *args], check=True, capture_output=True, env=ENV)
        return path

    def classify(self, event, path, payload=None):
        payload = payload or {
            "repository": {"default_branch": "master"},
            "pull_request": {"head": {"sha": event.get("head")}, "base": {"ref": event.get("base_ref")}}}
        file = Path(self.dir.name) / "event.json"
        file.write_text(json.dumps(payload))
        env = {"GITHUB_EVENT_PATH": str(file), "GITHUB_EVENT_NAME": event["name"], "GITHUB_REF": event["ref"],
               "GITHUB_SHA": event["sha"], "GITHUB_REPOSITORY": REPOSITORY}
        return scope.classify(env, scope.Repo(path), self.api, NOW)

    def test_shallow_checkouts_are_enough(self):
        event = self.pull({DOC: "new\n"})
        for depth in (1, 2):
            with self.subTest(depth=depth):
                out = self.classify(event, self.clone(event, depth))
                self.assertEqual(out["prediction"], "would skip", out)
                self.assertEqual(out["decided_at"], "2026-12-22T12:00:00Z")

    def test_a_missing_base_runs(self):
        event = self.pull({DOC: "new\n"})
        path = self.clone(event, depth=1)
        subprocess.run(["git", "-C", str(path), "remote", "set-url", "origin", "/nowhere"], check=True)
        self.assertRegex(self.classify(event, path)["reason"], "is unavailable")

    def test_a_full_clone_stays_full(self):
        event = self.pull({DOC: "new\n"})
        path = Path(tempfile.mkdtemp(dir=self.dir.name))
        subprocess.run(["git", "clone", "-q", self.path.as_uri(), str(path)], capture_output=True, env=ENV)
        self.git("config", "uploadpack.allowAnySHA1InWant", "true")
        scope.Repo(path).fetch_one(event["sha"])
        self.assertEqual(scope.Repo(path).git("rev-parse", "--is-shallow-repository"), "false\n")

    def test_the_checkout_must_be_the_events_clean_commit(self):
        event = self.pull({DOC: "new\n"})
        path = self.clone(event)
        (path / "extra").write_text("x")
        self.assertEqual(self.classify(event, path)["reason"], "the checkout has changes")
        self.assertRegex(self.classify(event | {"sha": self.master}, path)["reason"], "not the event's commit")

    def test_an_unreadable_event_runs(self):
        event = self.pull({DOC: "new\n"})
        out = self.classify(event, self.clone(event), payload={"repository": {}})
        self.assertEqual((out["prediction"], out["reason"]), ("would run", "could not read the event: KeyError"))


class Report(Base):
    """`report` on three runs of one commit: two pull requests, the first with a recorded prediction, and a push."""

    def setUp(self):
        super().setUp()
        self.event = self.pull({DOC: "new\n"})
        self.tested = self.event["sha"]
        self.records = [{"sha": self.tested, "tree": "t", "prediction": "would run", "reason": "recorded"}]
        # npm, install and test results for each attempt, oldest first; each attempt is a minute after the last.
        self.attempts = [("success", "success", "success")]
        self.newest_first = False

    def job(self, i, attempt, npm, install, tests):
        def at(second):
            return f"2026-12-22T12:{attempt:02}:{second:02}Z"
        # Later attempts are slower, so a mix-up shows in the times.
        steps = [("Run npm ci", 40, 42, npm), (scope.INSTALL, 42, 51 + attempt, install), (scope.TEST, 55, 58, tests)]
        return {"id": f"{i}-{attempt}", "name": "verify", "run_attempt": attempt, "created_at": at(0),
                "started_at": at(3), "completed_at": at(59), "conclusion": tests,
                "steps": [{"name": name, "started_at": at(start), "completed_at": at(end), "conclusion": result}
                          for name, start, end, result in steps]}

    def github(self, path, raw=False):
        run = {"head_sha": self.event["head"], "conclusion": "success", "html_url": "https://example.invalid",
               "run_attempt": len(self.attempts), "event": "pull_request", "head_branch": "live"}
        if f"/{scope.VERIFY}/runs?status" in path:
            return {"workflow_runs": [run | {"id": 1}, run | {"id": 2, "head_branch": "topic"},
                                      run | {"id": 3, "event": "push"}, run | {"id": 4, "conclusion": "cancelled"},
                                      run | {"id": 5, "event": "schedule"}, run | {"id": 6}]}
        if f"/{scope.SHADOW}/runs" in path:
            return {"workflow_runs": [run | {"id": 10 + n} for n in range(len(self.records) + 1)]}
        if path.endswith("/logs"):
            job = path.split("/")[-2]
            if raw and job.startswith("shadow"):
                return ("2026-12-22T12:00:00Z ##[group]Run x\n2026-12-22T12:00:01.1Z "
                        f"{scope.MARK}{json.dumps(self.records[int(job[6:])])}\n")
            # An earlier attempt of a pull request may have tested another merge.
            tested = self.tested if job.endswith(f"-{len(self.attempts)}") else "0" * 40
            return ("2026-12-22T12:00:00.1Z [command]/usr/bin/git log -1 --format=%H\n"
                    f"2026-12-22T12:00:00.2Z {tested}\n")
        if "/runs/6/jobs" in path or f"/runs/{10 + len(self.records)}/jobs" in path:
            return {"jobs": []}
        for n in range(len(self.records)):
            if f"/runs/{10 + n}/jobs" in path:
                return {"jobs": [{"id": f"shadow{n}"}]}
        for i in (1, 2, 3):
            if f"/runs/{i}/jobs" in path:
                jobs = [self.job(i, n, *results) for n, results in enumerate(self.attempts, 1)]
                jobs = jobs if "filter=all" in path else jobs[-1:]
                return {"jobs": jobs[::-1] if self.newest_first else jobs}
        return self.api(path)

    def rows(self):
        return scope.collect(self.repo, self.github, REPOSITORY, 100)

    def test_live_and_replayed_predictions_beside_real_results(self):
        live, pull, push = rows = self.rows()
        self.assertEqual([(row["source"], row["prediction"], row["browser"]) for row in rows], [
            ("live", "would run", "success"), ("replayed", "would skip", "success"),
            ("replayed", "would run", "success")])
        self.assertEqual([row["reason"] for row in (live, push)], ["recorded", "a branch push always runs"])
        self.assertEqual([pull[k] for k in ("queue", "total", "npm", "install", "tests")], [3, 56, 2, 10, 3])
        text = scope.render(rows)
        self.assertIn("| pull_request | replayed | would skip | 1 | 3 | 56 | 2 | 10 | 3 | 0 | 0 |", text)
        self.assertIn("Would skip: 1 runs, 15 s of browser steps in all.", text)
        self.assertIn("tests failed): 0. Unproven (would skip, but they never finished): 0.", text)
        self.assertIn("1 trees, 1 repeat runs, 56 s of job time, 15 s of it browser steps", text)

    def test_a_run_whose_log_names_no_commit_would_run(self):
        self.tested, self.records = "unknown", []
        self.assertEqual({(row["prediction"], row["reason"]) for row in self.rows()},
                         {("would run", "the log does not name the tested commit")})

    def test_a_failure_behind_a_would_skip_is_a_missed_case(self):
        self.attempts = [("success", "success", "failure")]
        rows = self.rows()
        self.assertEqual([scope.missed(row) for row in rows], [False, True, False])
        self.assertIn("tests failed): 1. Unproven (would skip, but they never finished): 0.", scope.render(rows))
        for found, status in ((rows, 1), (rows[:1], 0)):
            with patch.object(scope, "collect", return_value=found), redirect_stdout(StringIO()):
                self.assertEqual(scope.main(["report"]), status)

    def test_browser_tests_that_never_finished_prove_nothing(self):
        for result in ("skipped", "cancelled"):
            with self.subTest(result):
                self.attempts = [("success", "success", result)]
                rows = self.rows()
                self.assertFalse(any(map(scope.missed, rows)))
                self.assertEqual(rows[1]["tests"], None if result == "skipped" else 3)
                self.assertIn("tests failed): 0. Unproven (would skip, but they never finished): 1.",
                              scope.render(rows))

    def test_failures_that_a_retry_fixed_still_count(self):
        good = ("success", "success", "success")
        for self.newest_first in (False, True):
            self.attempts = [("failure", "skipped", "skipped"), ("success", "failure", "skipped"), good]
            pull = self.rows()[1]
            self.assertEqual([pull[k] for k in ("setup_failures", "browser", "conclusion", "started_at", "install")],
                             [2, "success", "success", "2026-12-22T12:03:03Z", 12])
            self.assertEqual((pull["sha"], pull["prediction"]), (self.tested, "would skip"))
            self.attempts = [("success", "success", "failure"), good]
            pull = self.rows()[1]
            self.assertEqual((pull["setup_failures"], pull["browser"], scope.missed(pull)), (0, "failure", True))

    def test_a_live_prediction_without_a_commit_is_kept(self):
        unread = {"prediction": "would run", "reason": "could not read the event: KeyError"}
        skip = "only allowlisted documents differ from a green browser run on master"
        for records, expected in (([unread], ("live", unread["reason"])),
                                  ([*self.records, unread], ("live", "recorded")),
                                  ([unread | {"sha": "another run's commit"}], ("replayed", skip))):
            with self.subTest(records):
                self.records = records
                self.assertEqual((self.rows()[0]["source"], self.rows()[0]["reason"]), expected)

    def test_a_replay_uses_what_was_known_when_the_job_started(self):
        # The job started at 12:01:03.
        self.runs[self.master][0]["jobs"][0]["completed_at"] = "2026-12-22T12:01:04Z"
        self.assertRegex(self.rows()[1]["reason"], "had not finished")

    def test_reasons_are_grouped(self):
        row = self.rows()[1] | {"prediction": "would run"}
        text = scope.render([row | {"reason": f"{path} is not on the allowlist"} for path in ("a b.md", "c.rs")])
        self.assertIn("| a path is not on the allowlist | 2 |", text)


class Command(unittest.TestCase):
    def test_classify_always_reports_and_exits_cleanly(self):
        with tempfile.TemporaryDirectory() as dir:
            summary = Path(dir) / "summary.md"
            done = subprocess.run([sys.executable, "-IB", str(TOOL), "classify"], capture_output=True, text=True,
                                  env={"PATH": os.environ["PATH"], "GITHUB_STEP_SUMMARY": str(summary)})
            self.assertEqual((done.returncode, done.stderr), (0, ""))
            out = json.loads(done.stdout.removeprefix(scope.MARK))
            self.assertEqual((out["prediction"], out["reason"]), ("would run", "could not read the event: KeyError"))
            self.assertIn("would run", summary.read_text())


if __name__ == "__main__":
    unittest.main()
