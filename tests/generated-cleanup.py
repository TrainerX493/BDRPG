#!/usr/bin/env python3
"""Exercise the report-only retirement CLI against private, disposable fixtures.

No fixture runs Cargo, systemd, or GitHub. The injected backend supplies exact
remote/source facts while the tool itself handles the CLI, leases, registry,
receipt verification and filesystem identity. The production source reader is
also exercised against a real local Git fixture (no network), and two actual
CLI subprocesses check the disabled/help path with a private HOME.
"""
import copy
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import selectors
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

TOOL = Path(__file__).resolve().parents[1] / "tools/generated-cleanup.py"
spec = importlib.util.spec_from_file_location("generated_cleanup", TOOL)
cleanup = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = cleanup
spec.loader.exec_module(cleanup)

REPO = "TrainerX493/BDRPG"
HEAD = "1" * 40
TREE = "2" * 40
BASE = "3" * 40
MERGE = "4" * 40
MASTER = "5" * 40
PIN = "6" * 40
EVIDENCE = "7" * 40
OTHER = "8" * 40
TRIAL = "a" * 40
PRODUCER_BYTES = b'{"producer":"fixture-only","exit":0}\n'
PRODUCER = hashlib.sha256(PRODUCER_BYTES).hexdigest()
PR = 42
RECIPE = "cargo check --locked --offline"
MARKER = b"Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n"


def digest(data):
    return hashlib.sha256(data).hexdigest()


class FakeBackend(cleanup.Backend):
    """Only deliberately supplied fixture observations; never a production query."""

    def __init__(self, root):
        super().__init__(root=root)
        self.clock = int(time.time())
        self.head = HEAD
        self.tree = TREE
        self.parents = [BASE]
        self.reflog = [HEAD]
        self.commits = {
            HEAD: {"tree": TREE, "parents": [BASE]},
            BASE: {"tree": OTHER, "parents": []},
            MERGE: {"tree": TREE, "parents": [BASE]},
            MASTER: {"tree": OTHER, "parents": [MERGE]},
            PIN: {"tree": OTHER, "parents": []},
            EVIDENCE: {"tree": OTHER, "parents": [PIN]},
        }
        self.refs = {"master": MASTER, "z-stack-evidence": EVIDENCE}
        self.pull = {
            "number": PR, "state": "closed", "merged": True,
            "merge_commit_sha": MERGE,
            "head": {"sha": HEAD, "ref": "fixture-head",
                     "repo": {"full_name": REPO, "fork": False}},
            "base": {"sha": BASE, "ref": "master",
                     "repo": {"full_name": REPO, "fork": False}},
        }
        self.files = {}
        self.proc = None
        self.space = {"statfs_available_bytes": 10 * 2**30,
                      "btrfs_min_bytes": 9 * 2**30,
                      "conservative_available_bytes": 9 * 2**30}
        self.calls = []

    def source(self, worktree):
        self.calls.append(("source", str(worktree)))
        return {"head": self.head, "tree": self.tree,
                "parents": list(self.parents), "pin": "1.100.1",
                "reflog": list(self.reflog)}

    def pr(self, number):
        self.calls.append(("pr", number))
        if number != PR:
            raise cleanup.Hold("UNKNOWN_PR")
        return copy.deepcopy(self.pull)

    def ref(self, branch):
        self.calls.append(("ref", branch))
        return self.refs[branch]

    def commit(self, worktree, sha):
        self.calls.append(("commit", sha))
        if sha not in self.commits:
            raise cleanup.Hold("UNKNOWN_COMMIT")
        return copy.deepcopy(self.commits[sha])

    def ancestor(self, worktree, old, new):
        self.calls.append(("ancestor", old, new))
        pending = [new]
        seen = set()
        while pending:
            cur = pending.pop()
            if cur == old:
                return True
            if cur not in seen:
                seen.add(cur)
                pending.extend(self.commits.get(cur, {}).get("parents", []))
        return False

    def evidence_file(self, worktree, pin, path):
        self.calls.append(("evidence", pin, path))
        try:
            return self.files[(pin, path)]
        except KeyError:
            raise cleanup.Hold("UNKNOWN_EVIDENCE") from None

    def process_hold(self, paths):
        self.calls.append(("process", tuple(map(str, paths))))
        return self.proc

    def free_space(self):
        return dict(self.space)

    def now(self):
        return self.clock


class RetirementTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="generated-cleanup-fixture-")
        self.addCleanup(self.tmp.cleanup)
        self.home = Path(self.tmp.name)
        self.root = self.home / ".cache" / "bdrpg"
        self.root.mkdir(parents=True, mode=0o700)
        self.fixture = FakeBackend(self.root)
        self.wt = "worktrees/fixture"
        self.target = self.wt + "/desktop/target"
        self.make_source(self.wt)
        self.repo_path = "pr-42/artifacts/test-report.json"
        self.receipt_path = "pr-42/artifacts/handback.json"
        self.evidence_pin = PIN
        self.registrations = {}
        self.managed_ids = set()
        self.producers = {}

    def make_source(self, relative):
        source = self.root / relative
        (source / "desktop").mkdir(parents=True)
        (source / "Cargo.toml").write_text('[package]\nname = "fixture"\nversion = "0.1.0"\n')
        (source / "desktop" / "Cargo.toml").write_text('[package]\nname = "fixture-desktop"\nversion = "0.1.0"\n')
        (source / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.100.1"\n')
        return source

    def invoke(self, *args):
        stdout, stderr = io.StringIO(), io.StringIO()
        # Fixture state-machine runs must not start any external command,
        # including the proposed clean argv or a real GitHub request.
        with mock.patch("subprocess.run", side_effect=AssertionError("unexpected command")):
            try:
                rc = cleanup.main(list(map(str, args)), backend=self.fixture,
                                  stdout=stdout, stderr=stderr)
            except SystemExit as error:
                rc = error.code
        return rc or 0, stdout.getvalue(), stderr.getvalue()

    def succeed(self, *args):
        rc, out, err = self.invoke(*args)
        self.assertEqual(rc, 0, f"{args!r}: {err}\n{out}")
        return json.loads(out) if out.strip() else None

    def reject(self, *args):
        rc, out, err = self.invoke(*args)
        self.assertNotEqual(rc, 0, f"{args!r}: {out}\n{err}")
        return out, err

    def register(self, *, wt=None, target=None, role="build", profile="all", group=None, managed=False, pr=PR):
        args = ["register", "--worktree", wt or self.wt,
                "--target", target or self.target, "--manifest", "desktop/Cargo.toml",
                "--profile", profile, "--role", role, "--pr", str(pr)]
        if group:
            args += ["--baseline-group", group]
        if managed:
            args.append("--managed")
        record = self.succeed(*args)
        self.assertIsInstance(record, dict)
        self.assertIsInstance(record.get("id"), str)
        self.assertTrue(record["id"])
        self.registrations[record["id"]] = record
        if managed:
            self.managed_ids.add(record["id"])
        return record["id"]

    def marker(self, target=None, *, profile="dev", marker=MARKER, baseline=False):
        path = self.root / (target or self.target)
        profile_dir = "debug" if profile != "release" else "release"
        (path / profile_dir / "deps").mkdir(parents=True)
        (path / "CACHEDIR.TAG").write_bytes(marker)
        (path / ".rustc_info.json").write_text(
            json.dumps({"rustc_fingerprint": 1, "outputs": {}, "successes": {}}))
        (path / profile_dir / "deps" / "fixture-bin").write_bytes(b"fixture-stub, not a binary")
        if baseline:
            # A synthetic file identity only; nothing executes it.
            (path / "release").mkdir(exist_ok=True)
            (path / "release" / "bdrpg-editor").write_bytes(b"synthetic baseline identity")
        return path

    def producer_path(self, record_id):
        return f"pr-{self.registrations[record_id]['pr']}/artifacts/producer-{record_id}.json"

    def seal_existing(self, record_id, *, producer_overrides=None):
        record = self.registrations[record_id]
        source = record["source"]
        producer = {
            "schema": "bdrpg-generated-producer-v1", "id": record_id,
            "epoch": record["epoch"], "source_head": source["head"],
            "source_tree": source["tree"], "pin": source["pin"],
            "manifest": record["manifest"], "profile": record["profile"],
            "command": RECIPE, "exit": 0, "finished_at": self.fixture.clock,
        }
        if producer_overrides:
            producer.update(producer_overrides)
        data = json.dumps(producer, sort_keys=True).encode() + b"\n"
        self.producers[record_id] = data
        self.succeed("seal", record_id, "--producer-sha", digest(data))

    def seal(self, record_id, target=None, *, profile="dev", baseline=False, producer_overrides=None):
        path = self.marker(target, profile=profile, baseline=baseline)
        self.seal_existing(record_id, producer_overrides=producer_overrides)
        return path

    def proposal(self, record_id, *, recoverability=2, path=None, recipe=RECIPE):
        pr = self.registrations[record_id]["pr"]
        path = path or self.repo_path.replace("pr-42/", f"pr-{pr}/", 1)
        content = b'{"tests":"passed","scope":"synthetic fixture"}\n'
        self.fixture.files[(self.evidence_pin, path)] = content
        producer = self.producers[record_id]
        producer_path = self.producer_path(record_id)
        self.fixture.files[(self.evidence_pin, producer_path)] = producer
        rc, out, err = self.invoke("receipt", record_id, "--recoverability", recoverability,
                                   "--recipe", recipe, "--file", path, digest(content),
                                   "--file", producer_path, digest(producer))
        return rc, out.encode(), err

    def publish(self, receipt, *, path=None):
        path = path or self.receipt_path
        self.fixture.files[(self.evidence_pin, path)] = receipt
        return ("--ref", "z-stack-evidence", "--pin", self.evidence_pin, "--path", path,
                "--sha256", digest(receipt))

    def handback(self, record_id, *, path=None, disposition=None, replace=None):
        rc, receipt, err = self.proposal(record_id)
        self.assertEqual(rc, 0, err)
        # The published receipt cannot reveal a fixture's private root/path.
        self.assertNotIn(str(self.root).encode(), receipt)
        registration = self.registrations[record_id]
        self.assertNotIn(registration["target"].encode(), receipt)
        self.assertNotIn(registration["worktree"].encode(), receipt)
        proposal = json.loads(receipt)
        self.assertRegex(proposal["target_commitment"], r"^[a-f0-9]{64}$")
        private_fields = {"target", "worktree", "cache_identity", "parent_identity",
                          "worktree_identity", "seal"}
        self.assertTrue(private_fields.isdisjoint(proposal))
        args = list(self.publish(receipt, path=path))
        if record_id in self.managed_ids:
            args += ["--manager-disposition", disposition or "retire"]
        if replace is not None:
            args += ["--replace", replace]
        result = self.succeed("handback", record_id, *args)
        return receipt, result

    def report(self, record_id=None):
        args = ["report"] if record_id is None else ["report", "--id", record_id]
        body = self.succeed(*args)
        self.assertIsInstance(body, dict)
        return body

    def row(self, record_id):
        rows = self.report(record_id)["records"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0]["id"], record_id)
        return rows[0]

    def assert_ineligible(self, record_id, *, expected="HOLD"):
        row = self.row(record_id)
        self.assertEqual(row["status"], expected, row)
        self.assertTrue(row.get("reason"), row)
        for forbidden in ("dry_run_argv", "proposed_clean_argv", "plan_sha256"):
            self.assertFalse(row.get(forbidden), row)
        return row

    def assert_eligible(self, record_id):
        row = self.row(record_id)
        self.assertEqual(row["status"], "ELIGIBLE", row)
        self.assertTrue(row.get("plan_sha256"), row)
        self.assertRegex(row["plan_sha256"], r"^[a-f0-9]{64}$")
        return row

    def completed(self, *, wt=None, target=None, role="build", profile="all", group=None):
        record_id = self.register(wt=wt, target=target, role=role, profile=profile, group=group)
        path = self.seal(record_id, target, profile=profile, baseline=role == "baseline")
        self.handback(record_id, path=f"pr-42/artifacts/{record_id}.json")
        if role != "baseline":
            self.assert_eligible(record_id)
        return record_id, path

    def snapshot(self, path):
        return {str(p.relative_to(path)): p.read_bytes()
                for p in path.rglob("*") if p.is_file() and not p.is_symlink()}

    def test_disabled_does_not_create_registry(self):
        body = self.report()
        self.assertEqual(body["status"], "DISABLED")
        self.assertFalse((self.root / "generated-retirement").exists())
        self.assertFalse(self.fixture.calls)

    def test_unknown_legacy_target_is_not_inspected_or_backfilled(self):
        path = self.marker()
        before = self.snapshot(path)
        info = self.succeed("report", "--target", self.target)
        self.assertEqual(info["records"][0]["status"], "HOLD_UNKNOWN")
        self.assertFalse(self.fixture.calls)
        self.assertEqual(self.snapshot(path), before)
        self.reject("register", "--worktree", self.wt, "--target", self.target,
                    "--manifest", "desktop/Cargo.toml", "--profile", "all",
                    "--role", "build", "--pr", PR)

    def test_exact_handback_candidate_is_read_only_and_plan_is_guarded(self):
        record_id, path = self.completed(profile="dev")
        before = self.snapshot(path)
        registry = self.root / "generated-retirement" / "registry.json"
        registry_before = registry.read_bytes()
        row = self.assert_eligible(record_id)
        args = row["dry_run_argv"]
        apply = row["proposed_clean_argv"]
        self.assertIsInstance(args, list)
        self.assertIsInstance(apply, list)
        self.assertEqual(args[:8], ["systemd-run", "--user", "--scope", "-p",
                                   "MemoryMax=6G", "-p", "MemorySwapMax=0", "--"])
        self.assertIn("CARGO_BUILD_JOBS=4", args)
        self.assertIn("CARGO_NET_OFFLINE=true", args)
        self.assertIn("rustup", args)
        self.assertIn("1.100.1", args)
        self.assertEqual(args[args.index("cargo") + 1], "clean")
        self.assertIn("--dry-run", args)
        self.assertIn("--verbose", args)
        self.assertIn("--offline", args)
        self.assertEqual(args[args.index("--manifest-path") + 1],
                         str(self.root / self.wt / "desktop/Cargo.toml"))
        self.assertEqual(args[args.index("--target-dir") + 1], str(path))
        self.assertEqual(args[args.index("--profile") + 1], "dev")
        self.assertNotIn("--dry-run", apply)
        self.assertEqual(args, [*apply, "--dry-run"])
        self.assertNotIn("rm", args)
        self.assertNotIn("rm", apply)
        self.assertEqual(self.snapshot(path), before)
        self.assertEqual(registry.read_bytes(), registry_before)
        self.fixture.clock += 60
        self.fixture.space["statfs_available_bytes"] -= 1234
        again = self.assert_eligible(record_id)
        for key in ("record_sha256", "epoch", "plan_sha256", "dry_run_argv", "proposed_clean_argv"):
            self.assertEqual(row[key], again[key])
        self.assertEqual(self.report()["free_space"], self.fixture.space)
        self.assertEqual(self.snapshot(path), before)
        self.assertEqual(registry.read_bytes(), registry_before)

    def test_release_and_whole_target_plans_are_profile_specific(self):
        for profile in ("release", "all"):
            with self.subTest(profile=profile):
                wt = "worktrees/fixture-" + profile
                target = wt + "/desktop/target"
                self.make_source(wt)
                record_id, path = self.completed(wt=wt, target=target, profile=profile)
                row = self.assert_eligible(record_id)
                args = row["dry_run_argv"]
                self.assertEqual(args[args.index("--target-dir") + 1], str(path))
                self.assertNotIn("--profile", args)
                self.assertEqual("--release" in args, profile == "release")

    def test_lease_survives_age_and_claim_invalidates_a_published_receipt(self):
        record_id = self.register()
        self.seal(record_id)
        self.fixture.clock += 96 * 3600
        self.assert_ineligible(record_id)
        old, _ = self.handback(record_id)
        initial = self.assert_eligible(record_id)
        self.registrations[record_id] = self.succeed("claim", record_id)
        now = self.assert_ineligible(record_id)
        self.assertGreater(now["epoch"], initial["epoch"])
        self.reject("handback", record_id, *self.publish(old))
        self.assert_ineligible(record_id)
        # New actual generation requires a freshly bound and published
        # receipt; never mutate an earlier pinned version.
        self.seal_existing(record_id)
        new_pin = "b" * 40
        self.fixture.commits[new_pin] = {"tree": OTHER, "parents": [EVIDENCE]}
        self.fixture.refs["z-stack-evidence"] = new_pin
        self.evidence_pin = new_pin
        self.handback(record_id)
        renewed = self.assert_eligible(record_id)
        self.assertEqual(renewed["epoch"], now["epoch"])
        self.assertNotEqual(renewed["plan_sha256"], initial["plan_sha256"])

    def test_unsealed_target_and_invalid_marker_never_eligible(self):
        record_id = self.register()
        self.reject("seal", record_id, "--producer-sha", PRODUCER)
        self.assert_ineligible(record_id)
        self.marker(marker=b"not cargo")
        self.reject("seal", record_id, "--producer-sha", PRODUCER)
        self.assert_ineligible(record_id)

    def test_seal_cannot_adopt_target_under_replaced_parent(self):
        record_id = self.register()
        parent = self.root / self.wt / "desktop"
        parent.rename(parent.with_name("original-desktop"))
        parent.mkdir()
        (parent / "Cargo.toml").write_text('[package]\nname = "fixture-desktop"\nversion = "0.1.0"\n')
        self.marker()
        self.reject("seal", record_id, "--producer-sha", PRODUCER)
        self.assert_ineligible(record_id)

    def test_marker_missing_or_changed_after_handback(self):
        record_id, path = self.completed()
        marker = path / "CACHEDIR.TAG"
        marker.write_bytes(b"invalid marker")
        self.assert_ineligible(record_id)
        marker.unlink()
        self.assert_ineligible(record_id)

    def test_missing_or_replaced_rustc_info_after_handback(self):
        record_id, path = self.completed()
        marker = path / ".rustc_info.json"
        marker.write_text("{}")
        self.assert_ineligible(record_id)
        marker.unlink()
        self.assert_ineligible(record_id)

    def test_reopened_moved_unmerged_and_fork_pr_are_holds(self):
        record_id, _ = self.completed()
        original = copy.deepcopy(self.fixture.pull)
        changes = [
            {"state": "open", "merged": False},
            {"state": "closed", "merged": False, "merge_commit_sha": None},
            {"head": {**original["head"], "sha": OTHER}},
            {"merge_commit_sha": OTHER},
            {"head": {**original["head"], "repo": {"full_name": "example/fork", "fork": True}}},
            {"base": {**original["base"], "repo": {"full_name": "example/fork"}}},
        ]
        for change in changes:
            with self.subTest(change=change):
                self.fixture.pull = {**copy.deepcopy(original), **change}
                self.assert_ineligible(record_id)
        self.fixture.pull = original
        self.assert_eligible(record_id)

    def test_unavailable_github_and_evidence_or_master_ref_rewind_hold(self):
        record_id, _ = self.completed()
        with mock.patch.object(self.fixture, "pr", side_effect=cleanup.Hold("fixture outage")):
            self.assert_ineligible(record_id)
        self.fixture.refs["master"] = BASE
        self.assert_ineligible(record_id)
        self.fixture.refs["master"] = MASTER
        self.fixture.refs["z-stack-evidence"] = OTHER
        self.assert_ineligible(record_id)

    def test_evidence_missing_or_changed_post_handback(self):
        record_id, _ = self.completed()
        key = (PIN, self.repo_path)
        original = self.fixture.files[key]
        self.fixture.files[key] = b"changed receipt/proof"
        self.assert_ineligible(record_id)
        del self.fixture.files[key]
        self.assert_ineligible(record_id)
        self.fixture.files[key] = original
        self.assert_eligible(record_id)
        receipt = (PIN, f"pr-42/artifacts/{record_id}.json")
        del self.fixture.files[receipt]
        self.assert_ineligible(record_id)

    def test_handback_rejects_forged_proposal_and_wrong_remote_hash(self):
        record_id = self.register()
        self.seal(record_id)
        rc, receipt, err = self.proposal(record_id)
        self.assertEqual(rc, 0, err)
        args = self.publish(receipt)
        corrupted = (*args[:-1], "0" * 64)
        self.reject("handback", record_id, *corrupted)
        proposal = json.loads(receipt)
        # A receipt for another registration cannot release this lease, even
        # if published bytes and their hash match exactly.
        if "id" in proposal:
            proposal["id"] = "another-fixture"
        elif "record_id" in proposal:
            proposal["record_id"] = "another-fixture"
        else:
            self.fail("receipt missing a registration binding")
        self.reject("handback", record_id, *self.publish(json.dumps(proposal).encode()))
        self.assert_ineligible(record_id)

    def test_artifact_only_and_high_recovery_need_never_get_plan(self):
        record_id = self.register()
        self.seal(record_id)
        rc, data, err = self.proposal(record_id, path="actions/runs/fixture-artifact")
        if rc == 0:
            self.reject("handback", record_id, *self.publish(data))
        self.assert_ineligible(record_id)
        rc, data, err = self.proposal(record_id, recoverability=8)
        if rc == 0:
            self.invoke("handback", record_id, *self.publish(data))
        self.assert_ineligible(record_id)

    def test_moved_source_and_unpublished_reflog_hold(self):
        record_id, _ = self.completed()
        self.fixture.head = OTHER
        self.assert_ineligible(record_id)
        self.fixture.head = HEAD
        self.fixture.reflog.append(OTHER)
        self.assert_ineligible(record_id)
        self.fixture.reflog = [HEAD]
        with mock.patch.object(self.fixture, "source", side_effect=cleanup.Hold("DIRTY_WORKTREE")):
            self.assert_ineligible(record_id)
        self.assert_eligible(record_id)

    def test_active_or_unknown_process_blocks_candidate(self):
        record_id, _ = self.completed()
        for reason in ("active fixture process", "cannot prove fixture idle"):
            with self.subTest(reason=reason):
                self.fixture.proc = reason
                self.assert_ineligible(record_id)
        self.fixture.proc = None
        self.assert_eligible(record_id)

    def test_unavailable_or_below_floor_disk_never_offers_plan(self):
        record_id, _ = self.completed()
        for conservative in (None, 6 * 2**30 - 1):
            with self.subTest(conservative=conservative):
                self.fixture.space["conservative_available_bytes"] = conservative
                row = self.assert_ineligible(record_id)
                self.assertEqual(row["reason"], "FREE_SPACE_GUARD_UNAVAILABLE")
        self.fixture.space["conservative_available_bytes"] = 6 * 2**30
        self.assert_eligible(record_id)

    def test_replaced_or_aliased_target_and_nested_checkout_hold(self):
        record_id, path = self.completed()
        (path / "debug" / ".git").mkdir()
        self.assert_ineligible(record_id)
        (path / "debug" / ".git").rmdir()
        (path / "debug" / "linked").symlink_to(path / "debug" / "deps", target_is_directory=True)
        self.assert_ineligible(record_id)
        (path / "debug" / "linked").unlink()
        os.mkfifo(path / "debug" / "unexpected-pipe")
        self.assert_ineligible(record_id)
        (path / "debug" / "unexpected-pipe").unlink()
        old = path.with_name("saved-fixture-target")
        path.rename(old)
        path.symlink_to(old, target_is_directory=True)
        self.assert_ineligible(record_id)
        path.unlink()
        self.marker()
        self.assert_ineligible(record_id)
        self.assertTrue((old / "debug" / "deps" / "fixture-bin").exists())

    def test_invalid_registration_path_rejected_without_touching_files(self):
        for relative in ("../outside", "worktrees/fixture/desktop/../target",
                         "worktrees/fixture/desktop/target\nsecond",
                         "/absolute-target", "cargo", self.wt):
            with self.subTest(relative=relative):
                self.reject("register", "--worktree", self.wt, "--target", relative,
                            "--manifest", "desktop/Cargo.toml", "--profile", "all",
                            "--role", "build", "--pr", PR)
        self.assertFalse((self.root / self.target).exists())

    def test_duplicate_registration_and_overlaps_are_not_new_authority(self):
        record_id = self.register()
        common = ["register", "--worktree", self.wt, "--manifest", "desktop/Cargo.toml",
                  "--profile", "all", "--role", "build", "--pr", PR]
        self.reject(*common, "--target", self.target)
        self.seal(record_id)
        self.reject(*common, "--target", self.target + "/debug/another-target")
        self.assert_ineligible(record_id)

    def test_persistent_prior_refusal_and_unique_hold_never_reset(self):
        record_id, path = self.completed()
        self.succeed("hold", record_id, "--reason", "prior-refusal")
        self.assert_ineligible(record_id)
        self.invoke("claim", record_id)
        self.assert_ineligible(record_id)
        old = path.with_name("protected-fixture")
        path.rename(old)
        self.reject("register", "--worktree", self.wt, "--target", self.target,
                    "--manifest", "desktop/Cargo.toml", "--profile", "all",
                    "--role", "build", "--pr", PR)
        self.assertTrue(old.exists())
        row = self.row(record_id)
        self.assertIn(row["status"], ("HOLD", "ABSENT"))
        self.assertFalse(row.get("proposed_clean_argv"))
        self.marker()
        self.assert_ineligible(record_id)

    def test_unique_raw_evidence_and_unknown_source_protection_stays_held(self):
        record_id, _ = self.completed()
        self.succeed("hold", record_id, "--reason", "unique")
        self.assert_ineligible(record_id)
        self.invoke("claim", record_id)
        self.assert_ineligible(record_id)

    def test_corrupt_registry_does_not_offer_a_cleanup_command(self):
        record_id, path = self.completed()
        registry = self.root / "generated-retirement" / "registry.json"
        original_payload = self.snapshot(path)
        registry.write_text('{"version":999,"records":{}}')
        rc, out, err = self.invoke("report", "--id", record_id)
        self.assertNotIn("ELIGIBLE", out)
        self.assertNotIn("proposed_clean_argv", out)
        self.assertTrue(rc != 0 or json.loads(out)["status"] == "HOLD", (rc, out, err))
        self.assertEqual(self.snapshot(path), original_payload)

    def test_absent_is_idempotent_and_not_a_removal(self):
        record_id, path = self.completed()
        old = path.with_name("externally-moved-fixture")
        path.rename(old)
        before = self.snapshot(old)
        self.assert_ineligible(record_id, expected="ABSENT")
        self.assert_ineligible(record_id, expected="ABSENT")
        self.assertEqual(self.snapshot(old), before)
        self.assertFalse(path.exists())

    def test_baseline_latest_group_is_retained_and_old_needs_disposition(self):
        one, _ = self.completed(role="baseline", profile="release", group="native")
        self.fixture.clock += 100
        wt2 = "worktrees/fixture-next"
        target2 = wt2 + "/desktop/target"
        self.make_source(wt2)
        two, _ = self.completed(wt=wt2, target=target2, role="baseline",
                                profile="release", group="native")
        self.assert_ineligible(one)
        current = self.assert_ineligible(two)
        self.assertEqual(current["reason"], "KEEP_LATEST_BASELINE")
        previous = self.assert_ineligible(one)
        self.assertEqual(previous["reason"], "KEEP_HISTORICAL_BASELINE")
        self.assertEqual(self.assert_ineligible(two), current)

    def test_latest_baseline_tie_is_stable_and_separate_group_is_kept(self):
        first, _ = self.completed(role="baseline", profile="release", group="native")
        wt2 = "worktrees/fixture-same-time"
        self.make_source(wt2)
        second, _ = self.completed(wt=wt2, target=wt2 + "/desktop/target",
                                   role="baseline", profile="release", group="native")
        newest = max(first, second)
        older = min(first, second)
        self.assertEqual(self.assert_ineligible(newest)["reason"], "KEEP_LATEST_BASELINE")
        self.assertEqual(self.assert_ineligible(older)["reason"], "KEEP_HISTORICAL_BASELINE")
        wt3 = "worktrees/fixture-other-group"
        self.make_source(wt3)
        other, _ = self.completed(wt=wt3, target=wt3 + "/desktop/target",
                                  role="baseline", profile="release", group="other")
        self.assertEqual(self.assert_ineligible(other)["reason"], "KEEP_LATEST_BASELINE")
        self.assertEqual(self.assert_ineligible(newest)["reason"], "KEEP_LATEST_BASELINE")

    def test_unmerged_handback_remains_hold_until_exact_pr_merges(self):
        self.fixture.pull.update(state="open", merged=False, merge_commit_sha=None)
        record_id = self.register()
        self.seal(record_id)
        self.handback(record_id)
        self.assertEqual(self.assert_ineligible(record_id)["reason"], "PR_NOT_MERGED")
        self.fixture.pull.update(state="closed", merged=True, merge_commit_sha=MERGE)
        self.assert_eligible(record_id)

    def test_only_recoverable_exact_trial_tree_can_stand_for_published_source(self):
        # The trial itself is detached/unpublished; its parents are independent
        # durable histories. Only a matching public tree permits a plan.
        self.fixture.head = TRIAL
        self.fixture.parents = [BASE, HEAD]
        self.fixture.reflog = [TRIAL]
        self.fixture.commits[TRIAL] = {"tree": TREE, "parents": [BASE, HEAD]}
        record_id, _ = self.completed()
        self.fixture.commits[TRIAL]["tree"] = OTHER
        self.assertEqual(self.assert_ineligible(record_id)["reason"], "UNPUBLISHED_SOURCE_OR_REFLOG")

    def test_duplicate_scratch_targets_and_other_active_lease_hold(self):
        record_id, _ = self.completed()
        (self.root / "review-fixture").mkdir()
        scratch_target = "review-fixture/dedicated"
        second = self.register(target=scratch_target)
        row = self.assert_ineligible(record_id)
        self.assertEqual(row["reason"], "OTHER_ACTIVE_LEASE")
        self.seal(second, scratch_target)
        common = ["register", "--worktree", self.wt, "--manifest", "desktop/Cargo.toml",
                  "--profile", "all", "--role", "build", "--pr", PR]
        _, err = self.reject(*common, "--target", scratch_target + "/debug/overlap")
        self.assertIn("OVERLAPPING_REGISTRATION", err)
        self.handback(second, path=f"pr-42/artifacts/{second}.json")
        self.assert_eligible(second)
        self.assert_eligible(record_id)

    def test_pr_and_protected_legacy_391_target_cannot_be_registered(self):
        common = ["register", "--worktree", self.wt, "--manifest", "desktop/Cargo.toml",
                  "--profile", "all", "--role", "build"]
        _, err = self.reject(*common, "--target", self.target, "--pr", 391)
        self.assertIn("PROTECTED", err)
        (self.root / "review-i391").mkdir()
        _, err = self.reject(*common, "--target", "review-i391/target", "--pr", PR)
        self.assertIn("PROTECTED", err)

    def test_external_hardlink_and_mount_proof_fail_closed(self):
        record_id, path = self.completed()
        with mock.patch.object(cleanup, "mount_paths", return_value={path}):
            self.assertIn("MOUNT", self.assert_ineligible(record_id)["reason"])
        outside = self.root / "separate-fixture"
        outside.write_text("keep outside the target")
        os.link(outside, path / "debug" / "deps" / "unexpected")
        self.assertEqual(self.assert_ineligible(record_id)["reason"], "EXTERNAL_HARDLINK")
        self.assertEqual(outside.read_text(), "keep outside the target")

    def test_final_live_check_detects_moving_ref_or_process(self):
        record_id, _ = self.completed()
        old_ref = self.fixture.ref
        counts = {"master": 0}
        def changing_ref(branch):
            if branch != "master":
                return old_ref(branch)
            counts["master"] += 1
            return MASTER if counts["master"] == 1 else OTHER
        with mock.patch.object(self.fixture, "ref", side_effect=changing_ref):
            self.assertEqual(self.assert_ineligible(record_id)["reason"],
                             "LIVE_REFS_CHANGED_DURING_CHECK")
        self.assertEqual(counts["master"], 2)
        with mock.patch.object(self.fixture, "process_hold", side_effect=[None, "fixture resumed"]):
            self.assertEqual(self.assert_ineligible(record_id)["reason"], "fixture resumed")

    def test_report_detects_target_bytes_changed_during_proof_read(self):
        record_id, path = self.completed()
        real_read = self.fixture.evidence_file
        changed = False
        def mutate_fixture_after_read(worktree, pin, evidence):
            nonlocal changed
            result = real_read(worktree, pin, evidence)
            if not changed:
                (path / "debug" / "deps" / "fixture-bin").write_bytes(b"changed fixture-only output")
                changed = True
            return result
        with mock.patch.object(self.fixture, "evidence_file", side_effect=mutate_fixture_after_read):
            self.assertEqual(self.assert_ineligible(record_id)["reason"], "TARGET_CHANGED_SINCE_SEAL")
        self.assertTrue(changed)

    def test_receipt_must_bind_pinned_producer_and_safe_recipe(self):
        record_id = self.register()
        self.seal(record_id)
        data = b"other synthetic evidence"
        self.fixture.files[(PIN, self.repo_path)] = data
        _, err = self.reject("receipt", record_id, "--recoverability", 2,
                             "--recipe", RECIPE, "--file", self.repo_path, digest(data))
        self.assertIn("PRODUCER_RECEIPT_NOT_PINNED", err)
        rc, _, err = self.proposal(record_id, recipe="cargo check /private/path")
        self.assertNotEqual(rc, 0, err)
        self.assert_ineligible(record_id)

    def test_pinned_producer_receipt_must_bind_successful_exact_generation(self):
        # Each deliberately bad producer has a correct SHA and is pinned as a
        # required evidence file; immutability alone cannot prove its scope.
        changes = (
            {"exit": 1}, {"id": "c" * 32}, {"epoch": 2},
            {"source_head": OTHER}, {"source_tree": OTHER},
            {"pin": "0.1.0"}, {"profile": "release"},
            {"manifest": "Cargo.toml"}, {"finished_at": self.fixture.clock + 10},
            {"command": "/private/source/script"},
        )
        for idx, override in enumerate(changes):
            with self.subTest(override=override):
                wt = f"worktrees/fixture-producer-{idx}"
                target = wt + "/desktop/target"
                self.make_source(wt)
                record_id = self.register(wt=wt, target=target)
                self.seal(record_id, target, producer_overrides=override)
                rc, receipt, err = self.proposal(record_id)
                if rc == 0:
                    self.reject("handback", record_id, *self.publish(
                        receipt, path=f"pr-42/artifacts/{record_id}.json"))
                self.assert_ineligible(record_id)

    def test_profile_absence_does_not_touch_another_profile(self):
        record_id = self.register(profile="dev")
        path = self.marker()
        release = path / "release" / "retained-fixture"
        release.parent.mkdir()
        release.write_bytes(b"private synthetic release")
        self.seal_existing(record_id)
        self.handback(record_id)
        self.assert_eligible(record_id)
        old = path.with_name("externally-moved-fixture-debug")
        (path / "debug").rename(old)
        self.assert_ineligible(record_id, expected="ABSENT")
        self.assertEqual(release.read_bytes(), b"private synthetic release")
        self.assertTrue(old.exists())

    def test_native_release_cannot_be_misclassified_to_bypass_baseline_hold(self):
        for profile in ("all", "release", "dev"):
            with self.subTest(profile=profile):
                wt = "worktrees/fixture-native-" + profile
                target = wt + "/desktop/target"
                self.make_source(wt)
                record_id = self.register(wt=wt, target=target, role="build", profile=profile)
                path = self.marker(target, profile=profile, baseline=True)
                self.seal_existing(record_id)
                self.handback(record_id, path=f"pr-42/artifacts/{record_id}.json")
                if profile == "dev":
                    # An exact profile-only dev plan does not remove release.
                    row = self.assert_eligible(record_id)
                    self.assertEqual(row["proposed_clean_argv"][-2:], ["--profile", "dev"])
                else:
                    self.assertEqual(self.assert_ineligible(record_id)["reason"],
                                     "KEEP_NATIVE_RELEASE_EXECUTABLE")
                self.assertEqual((path / "release" / "bdrpg-editor").read_bytes(),
                                 b"synthetic baseline identity")

    def test_claim_of_modified_handed_back_target_is_rejected_not_renewed(self):
        record_id, path = self.completed()
        old_epoch = self.assert_eligible(record_id)["epoch"]
        registry = self.root / "generated-retirement" / "registry.json"
        prior_ledger = registry.read_bytes()
        # A producer cannot access the handed-back generation and claim it
        # afterwards as if the prior release of its lease did not matter.
        (path / "debug" / "deps" / "fixture-bin").write_bytes(b"modified before claim")
        altered = self.snapshot(path)
        _, err = self.reject("claim", record_id)
        self.assertIn("TARGET_CHANGED_SINCE_SEAL", err)
        row = self.assert_ineligible(record_id)
        self.assertEqual(row["reason"], "TARGET_CHANGED_SINCE_SEAL")
        self.assertEqual(row["epoch"], old_epoch)
        self.assertEqual(registry.read_bytes(), prior_ledger)
        self.assertEqual(self.snapshot(path), altered)

    def test_multirow_report_drops_earlier_plans_when_final_space_floor_fails(self):
        first, path1 = self.completed()
        wt2 = "worktrees/fixture-second-space"
        target2 = wt2 + "/desktop/target"
        self.make_source(wt2)
        second, path2 = self.completed(wt=wt2, target=target2)
        records = self.report()["records"]
        self.assertEqual({r["id"] for r in records}, {first, second})
        self.assertTrue(all(r["status"] == "ELIGIBLE" for r in records))
        registry = self.root / "generated-retirement" / "registry.json"
        registry_before = registry.read_bytes()
        target_snapshots = [self.snapshot(path) for path in (path1, path2)]
        high = self.fixture.free_space()
        low = {**high, "btrfs_min_bytes": 6 * 2**30 - 1,
               "conservative_available_bytes": 6 * 2**30 - 1}
        # Initial observation, first row's late observation, second row's
        # late observation, and final aggregate observation. First let only
        # the second row see the floor crossed, then only the final check.
        for observations in ([high, high, low, low], [high, high, high, low]):
            with self.subTest(observations=observations):
                with mock.patch.object(self.fixture, "free_space", side_effect=observations) as free:
                    body = self.report()
                self.assertEqual(free.call_count, 4)
                self.assertEqual(body["free_space"], low)
                for row in body["records"]:
                    self.assertEqual(row["status"], "HOLD")
                    self.assertEqual(row["reason"], "FREE_SPACE_GUARD_UNAVAILABLE")
                    for field in ("plan_sha256", "dry_run_argv", "proposed_clean_argv"):
                        self.assertNotIn(field, row)
        self.assertEqual(registry.read_bytes(), registry_before)
        self.assertEqual([self.snapshot(path) for path in (path1, path2)], target_snapshots)

    def test_old_public_receipt_cannot_authorize_transposed_private_target(self):
        # Both generated targets are genuine *fixture* identities, scoped to
        # the same prepared source/PR. Preserve the first public receipt,
        # producer, lease generation and ID while transposing its mutable
        # local target record to the second target. Neither is removed.
        first, original = self.completed(profile="dev")
        self.assert_eligible(first)
        (self.root / "review-transposition-fixture").mkdir()
        other_target = "review-transposition-fixture/dedicated"
        second = self.register(target=other_target, profile="dev")
        replacement = self.seal(second, other_target)
        original_bytes = self.snapshot(original)
        replacement_bytes = self.snapshot(replacement)
        registry = self.root / "generated-retirement" / "registry.json"
        state = json.loads(registry.read_text())
        first_record = state["records"][first]
        donor = state["records"].pop(second)
        old_seal = first_record["seal"]
        first_record["target"] = donor["target"]
        first_record["parent_identity"] = donor["parent_identity"]
        first_record["seal"] = {**donor["seal"],
                                "producer_sha256": old_seal["producer_sha256"],
                                "epoch": old_seal["epoch"],
                                "sealed_at": old_seal["sealed_at"]}
        registry.write_text(json.dumps(state, sort_keys=True) + "\n")
        tampered = registry.read_bytes()
        self.assertEqual(self.assert_ineligible(first)["reason"], "RECEIPT_BINDING_MISMATCH")
        self.assertEqual(registry.read_bytes(), tampered)
        self.assertEqual(self.snapshot(original), original_bytes)
        self.assertEqual(self.snapshot(replacement), replacement_bytes)

    def test_review_due_is_age_signal_not_permission(self):
        record_id = self.register()
        self.seal(record_id)
        before = self.assert_ineligible(record_id)
        self.fixture.clock += 49 * 3600
        after = self.assert_ineligible(record_id)
        self.assertFalse(before["review_due"])
        self.assertTrue(after["review_due"])
        self.assertFalse(after.get("proposed_clean_argv"))


class ActualSourceTests(unittest.TestCase):
    """Production Git source proof with a local linked worktree only."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="generated-cleanup-git-")
        self.addCleanup(self.tmp.cleanup)
        self.home = Path(self.tmp.name)
        self.root = self.home / ".cache" / "bdrpg"
        (self.root / "worktrees").mkdir(parents=True)
        self.origin = self.home / "source"
        self.origin.mkdir()
        self.wt = self.root / "worktrees" / "fixture"
        self.env_patch = mock.patch.dict(os.environ, {
            "HOME": str(self.home), "GIT_CONFIG_NOSYSTEM":"1",
            "GIT_CONFIG_GLOBAL":"/dev/null", "GIT_AUTHOR_NAME":"Fixture",
            "GIT_AUTHOR_EMAIL":"fixture@example.invalid", "GIT_COMMITTER_NAME":"Fixture",
            "GIT_COMMITTER_EMAIL":"fixture@example.invalid",
        })
        self.env_patch.start()
        self.addCleanup(self.env_patch.stop)
        self.git(self.origin, "init", "-b", "master")
        self.git(self.origin, "remote", "add", "origin", "git@github.com:TrainerX493/BDRPG.git")
        (self.origin / "Cargo.toml").write_text('[package]\nname = "fixture"\nversion = "0.1.0"\n')
        (self.origin / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.100.1"\n')
        (self.origin / ".gitignore").write_text('/.evidence/\n/target/\n')
        self.git(self.origin, "add", ".")
        self.git(self.origin, "commit", "-m", "synthetic source")
        self.git(self.origin, "worktree", "add", "--detach", str(self.wt))
        self.backend = cleanup.Backend(root=self.root)
        # Make the fixture deliberately fail if the source reader ever
        # expands to contacting a remote or invoking non-Git programs.
        original = self.backend.run
        def only_local_git(argv, cwd=None, allow_failure=False):
            self.assertEqual(argv[0], "git")
            self.assertFalse(set(argv) & {"fetch", "pull", "push", "ls-remote"})
            self.assertEqual(cwd, self.wt)
            return original(argv, cwd=cwd, allow_failure=allow_failure)
        self.backend.run = only_local_git

    def git(self, cwd, *args):
        answer = subprocess.run(["git", *args], cwd=cwd, capture_output=True,
                                text=True, check=False)
        self.assertEqual(answer.returncode, 0, answer.stderr)
        return answer.stdout.strip()

    def source(self, reason=None):
        if reason is not None:
            with self.assertRaisesRegex(cleanup.Hold, reason):
                self.backend.source(self.wt)
        else:
            facts = self.backend.source(self.wt)
            self.assertEqual(facts["head"], self.git(self.wt, "rev-parse", "HEAD"))
            self.assertEqual(facts["tree"], self.git(self.wt, "rev-parse", "HEAD^{tree}"))
            self.assertEqual(facts["pin"], "1.100.1")
            self.assertIn(facts["head"], facts["reflog"])
            return facts

    def test_clean_source_and_dirty_tracked_or_untracked_hold(self):
        self.source()
        path = self.wt / "Cargo.toml"
        original = path.read_bytes()
        path.write_bytes(original + b"\n# dirty\n")
        self.source("DIRTY_WORKTREE")
        path.write_bytes(original)
        self.source()
        (self.wt / "not-a-tracked-file").write_text("unknown")
        self.source("DIRTY_WORKTREE")

    def test_unsafe_index_flags_and_private_evidence_hold(self):
        self.source()
        self.git(self.wt, "update-index", "--assume-unchanged", "Cargo.toml")
        self.source("UNSAFE_INDEX_FLAGS")
        self.git(self.wt, "update-index", "--no-assume-unchanged", "Cargo.toml")
        self.git(self.wt, "update-index", "--skip-worktree", "Cargo.toml")
        self.source("UNSAFE_INDEX_FLAGS")
        self.git(self.wt, "update-index", "--no-skip-worktree", "Cargo.toml")
        self.source()
        (self.wt / ".evidence").mkdir()
        (self.wt / ".evidence" / "local-only").write_bytes(b"synthetic unique evidence")
        self.source("UNPUBLISHED_EVIDENCE")
        (self.wt / ".evidence" / "local-only").unlink()
        self.git(self.wt, "update-ref", "refs/worktree/private", "HEAD")
        self.source("PRIVATE_GIT_REFS")

    def test_locked_worktree_and_unknown_origin_hold(self):
        self.source()
        self.git(self.origin, "worktree", "lock", str(self.wt))
        self.source("LOCKED_OR_PRUNABLE_WORKTREE")
        self.git(self.origin, "worktree", "unlock", str(self.wt))
        self.git(self.origin, "remote", "set-url", "origin", "https://github.com/example/fork.git")
        self.source("UNKNOWN_REPOSITORY")

    def test_pinned_evidence_reader_uses_regular_git_blob_and_exact_raw_api(self):
        rel = "docs/reviews/evidence/fixture/proof.json"
        linked = "docs/reviews/evidence/fixture/link.json"
        p = self.wt / rel
        p.parent.mkdir(parents=True)
        raw = b'{"fixture":"evidence only"}\n'
        p.write_bytes(raw)
        (self.wt / linked).symlink_to("proof.json")
        self.git(self.wt, "add", "docs")
        self.git(self.wt, "commit", "-m", "local fixture evidence")
        pin = self.git(self.wt, "rev-parse", "HEAD")
        actual_git = self.backend.run
        gh_calls = []
        def only_fixture_api(argv, cwd=None, allow_failure=False):
            if argv and argv[0] == "gh":
                gh_calls.append(argv)
                return subprocess.CompletedProcess(argv, 0, stdout=raw, stderr=b"")
            return actual_git(argv, cwd=cwd, allow_failure=allow_failure)
        self.backend.run = only_fixture_api
        self.assertEqual(self.backend.evidence_file(self.wt, pin, rel), raw)
        self.assertEqual(gh_calls, [["gh", "api", "--hostname", "github.com",
                                    "-H", "Accept: application/vnd.github.raw+json",
                                    f"repos/{REPO}/contents/{rel}?ref={pin}"]])
        with self.assertRaisesRegex(cleanup.Hold, "NOT_REGULAR_EVIDENCE_BLOB"):
            self.backend.evidence_file(self.wt, pin, linked)
        with self.assertRaisesRegex(cleanup.Hold, "NOT_REGULAR_EVIDENCE_BLOB"):
            self.backend.evidence_file(self.wt, pin, "docs/reviews/evidence/fixture/missing.json")
        self.assertEqual(len(gh_calls), 1)  # rejected by real Git before API

    def test_actual_space_parser_uses_conservative_btrfs_bound(self):
        # Both command responses are fixture bytes. statvfs and Btrfs values
        # must not turn missing information into optimistic permission.
        def reply(argv, cwd=None, allow_failure=False):
            if argv[:2] == ["stat", "-f"]:
                return subprocess.CompletedProcess(argv, 0, stdout=b"btrfs\n", stderr=b"")
            self.assertEqual(argv[:4], ["btrfs", "filesystem", "usage", "-b"])
            return subprocess.CompletedProcess(argv, 0,
                stdout=b"Free (estimated):  12000000000 (min: 9000000000)\n", stderr=b"")
        with mock.patch.object(self.backend, "run", side_effect=reply), \
            mock.patch.object(cleanup.os, "statvfs", return_value=mock.Mock(f_bavail=3000000, f_frsize=4096)):
            self.assertEqual(self.backend.free_space(), {
                "statfs_available_bytes": 12288000000,
                "btrfs_min_bytes": 9000000000,
                "conservative_available_bytes": 9000000000,
            })
        with mock.patch.object(self.backend, "run", side_effect=cleanup.Hold("unavailable")), \
            mock.patch.object(cleanup.os, "statvfs", return_value=mock.Mock(f_bavail=3000000, f_frsize=4096)):
            self.assertIsNone(self.backend.free_space()["conservative_available_bytes"])

    def test_real_reflog_includes_discarded_tip(self):
        before = self.source()["head"]
        (self.wt / "Cargo.toml").write_text('[package]\nname = "fixture-next"\nversion = "0.1.0"\n')
        self.git(self.wt, "add", "Cargo.toml")
        self.git(self.wt, "commit", "-m", "fixture detached commit")
        discarded = self.git(self.wt, "rev-parse", "HEAD")
        self.assertNotEqual(discarded, before)
        self.git(self.wt, "switch", "--detach", before)
        facts = self.source()
        self.assertEqual(facts["head"], before)
        self.assertIn(discarded, facts["reflog"])
        self.assertGreaterEqual(len(facts["reflog"]), 2)
        # Retain only the final, genuine transition in this *synthetic*
        # worktree's reflog. The discarded tip now occurs solely as the old
        # endpoint. A scanner that looks only at new endpoints misses it.
        log_path = Path(self.git(self.wt, "rev-parse", "--absolute-git-dir")) / "logs" / "HEAD"
        self.assertTrue(log_path.is_relative_to(self.home))
        last = log_path.read_bytes().splitlines(keepends=True)[-1]
        old, new, *_ = last.split(b" ", 2)
        self.assertEqual(old.decode("ascii"), discarded)
        self.assertEqual(new.decode("ascii"), before)
        log_path.write_bytes(last)
        self.assertIn(discarded, self.source()["reflog"])


class ActualEntryPointTests(unittest.TestCase):
    """Actual Python CLI subprocess in a fresh HOME; no production operations."""

    def test_help_and_empty_registry_are_safe(self):
        with tempfile.TemporaryDirectory(prefix="generated-cleanup-cli-") as temp:
            home = Path(temp)
            bin_dir = home / "bin"
            bin_dir.mkdir()
            sentinel = home / "forbidden-command"
            # Even a mistaken external command would hit only one of these
            # harmless, private stubs; a disabled report should call none.
            for name in ("git", "gh", "cargo", "rustup", "systemd-run"):
                stub = bin_dir / name
                stub.write_text("#!/bin/sh\nprintf '%s\\n' forbidden > \"$HOME/forbidden-command\"\nexit 99\n")
                stub.chmod(0o700)
            env = {**os.environ, "HOME": str(home),
                   "PATH": str(bin_dir) + os.pathsep + os.environ["PATH"]}
            def run(*args):
                return subprocess.run([sys.executable, "-IB", str(TOOL), *args],
                                      env=env, capture_output=True, text=True, check=False)
            help_result = run("--help")
            self.assertEqual(help_result.returncode, 0, help_result.stderr)
            self.assertIn("register", help_result.stdout)
            self.assertIn("report", help_result.stdout)
            report = run("report")
            self.assertEqual(report.returncode, 0, report.stderr)
            self.assertEqual(json.loads(report.stdout)["status"], "DISABLED")
            self.assertFalse((home / ".cache/bdrpg/generated-retirement").exists())
            managed = run("sweep")
            self.assertEqual(managed.returncode, 0, managed.stderr)
            self.assertEqual(json.loads(managed.stdout)["status"], "DISABLED")
            self.assertNotEqual(run("sweep", "--execute").returncode, 0)
            self.assertEqual(json.loads(run("manager-policy", "status").stdout)["status"], "DISABLED")
            self.assertFalse((home / ".cache/bdrpg/generated-retirement").exists())
            self.assertNotEqual(run("apply").returncode, 0)
            self.assertNotEqual(run("report", "--apply").returncode, 0)
            self.assertNotEqual(run("report", "--root", str(home)).returncode, 0)
            self.assertFalse(sentinel.exists())


class ApplyFixtureBackend(FakeBackend):
    """A simulated runner: records args/state and renames only its own fixture."""

    live_apply = True

    def __init__(self, root, home):
        super().__init__(root)
        self.live_apply = True
        self.home = home
        self.cleanup_calls = []
        self.dry_exit = 0
        self.actual_exit = 0
        self.dry_override = None
        self.actual_override = None
        self.dry_hook = None
        self.actual_hook = None
        self.dry_error = None
        self.actual_error = None
        self.remove_selected = True

    def prepare(self, record_id, target, profile, plan):
        self.record_id = record_id
        self.target_path = target
        self.profile = profile
        self.selected = target / {"dev": "debug", "release": "release"}[profile] \
            if profile != "all" else target
        self.expected_plan = plan
        entries = [self.selected, *sorted(self.selected.rglob("*"))]
        files = [path for path in entries if path.is_file()]
        self.file_count = len(files)
        self.byte_count = sum(path.stat().st_size for path in files)
        self.dry_lines = [
            "Running as unit: run-p123-i456.scope; invocation ID: " + "a" * 32,
            *map(str, entries),
            f"Summary {self.file_count} files, {self.byte_count}B total",
            "warning: no files deleted due to --dry-run",
        ]
        self.actual_lines = [
            "Running as unit: run-p124-i456.scope; invocation ID: " + "b" * 32,
            f"Removing {self.selected}",
            f"Removed {self.file_count} files, {self.byte_count}B total",
        ]

    def ledger(self):
        return json.loads((self.root / "generated-retirement" / "registry.json").read_text())

    def run_cleanup(self, argv, cwd, log):
        # The genuine production runner is never invoked by these tests.
        dry = "--dry-run" in argv
        attempt = self.ledger()["attempts"][self.record_id]
        expected = self.expected_plan["dry_run_argv" if dry else "proposed_clean_argv"]
        assert list(argv) == expected, (argv, expected)
        assert str(cwd) == self.expected_plan["cwd"], cwd
        assert attempt["stage"] == ("PREPARED" if dry else "STARTED"), attempt
        # The durable intent is already visible on disk. A separate lock
        # descriptor must be refused during both runner callbacks.
        import fcntl
        with (self.root / "generated-retirement" / "lock").open("rb") as lock:
            try:
                fcntl.flock(lock.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                pass
            else:
                raise AssertionError("registry lease was not exclusive")
        self.cleanup_calls.append((tuple(argv), str(cwd), attempt["stage"]))
        if dry:
            if self.dry_error is not None:
                raise self.dry_error
            data = self.dry_override
            if data is None:
                data = ("\n".join(self.dry_lines) + "\n").encode()
            log.write(data)
            if self.dry_hook is not None:
                self.dry_hook()
            return self.dry_exit
        if self.actual_error is not None:
            raise self.actual_error
        if self.remove_selected:
            # Move the selected *synthetic* output into private temp storage,
            # solely to simulate successful process behavior. No actual
            # Cargo, deletion command or production directory is involved.
            self.selected.rename(self.home / ("simulated-retired-" + self.record_id))
            self.space = {key: value + 4096 for key, value in self.space.items()}
        if self.actual_hook is not None:
            self.actual_hook()
        data = self.actual_override
        if data is None:
            data = ("\n".join(self.actual_lines) + "\n").encode()
        log.write(data)
        return self.actual_exit


class ApplyTests(unittest.TestCase):
    """Exercise opt-in apply through main() with explicit synthetic backend only."""

    def prepare(self, profile="dev"):
        case = RetirementTests("test_exact_handback_candidate_is_read_only_and_plan_is_guarded")
        case.setUp()
        self.addCleanup(case.doCleanups)
        case.fixture = ApplyFixtureBackend(case.root, case.home)
        self.case = case
        self.fixture = case.fixture
        record_id = case.register(profile=profile)
        path = case.marker(profile=profile)
        if profile in ("dev", "release"):
            retained = path / ("release" if profile == "dev" else "debug")
            retained.mkdir(exist_ok=True)
            (retained / "retained-fixture").write_bytes(b"retained synthetic profile")
        # This is a separate, conventional ignored target sibling, not
        # something the candidate scope may inspect or alter.
        sibling = path.parent / "target-iteration"
        sibling.mkdir()
        (sibling / "keep-fixture").write_bytes(b"unregistered sibling")
        case.seal_existing(record_id)
        case.handback(record_id)
        row = case.assert_eligible(record_id)
        self.fixture.prepare(record_id, path, profile, row)
        self.record_id, self.path, self.plan = record_id, path, row
        self.registry = case.root / "generated-retirement" / "registry.json"
        self.assertEqual(self.ledger()["version"], 1)
        self.assertFalse(self.ledger().get("attempts"))
        self.source_paths = [case.root / case.wt / "Cargo.toml",
                             case.root / case.wt / "rust-toolchain.toml",
                             path.parent / "Cargo.toml"]
        self.sibling = sibling
        self.sibling_before = case.snapshot(sibling)
        self.source_before = {p: p.read_bytes() for p in self.source_paths}
        self.parent_identity = (path.parent.stat().st_dev, path.parent.stat().st_ino)
        self.target_before = case.snapshot(path)

    def ledger(self):
        return self.fixture.ledger()

    def attempt(self):
        return self.ledger()["attempts"][self.record_id]

    def apply(self, sha=None, confirm=True):
        args = ["apply", self.record_id, "--plan-sha256", sha or self.plan["plan_sha256"]]
        if confirm:
            args.append("--confirm")
        return self.case.invoke(*args)

    def apply_body(self, **kwargs):
        rc, out, err = self.apply(**kwargs)
        self.assertTrue(out.strip(), (rc, out, err))
        return rc, json.loads(out)

    def assert_attempt_hold(self, stage=None):
        if stage is not None:
            self.assertEqual(self.attempt()["stage"], stage)
        row = self.case.assert_ineligible(self.record_id)
        self.assertFalse(row.get("proposed_clean_argv"))
        before = len(self.fixture.cleanup_calls)
        # Any repeat must be only a persisted disposition, not another
        # cleanup attempt, even when exit/result is uncertain.
        self.apply()
        self.assertEqual(len(self.fixture.cleanup_calls), before)
        return row

    def assert_refused_dryrun(self):
        rc, body = self.apply_body()
        self.assertNotEqual(rc, 0, body)
        self.assertEqual(body["status"], "HOLD")
        self.assertEqual([call[2] for call in self.fixture.cleanup_calls], ["PREPARED"])
        self.assertEqual(self.case.snapshot(self.path), self.target_before)
        self.assert_attempt_hold("REFUSED_PRE_APPLY")

    def test_explicit_id_current_digest_confirmation_and_live_lease_required(self):
        self.prepare()
        prior = self.registry.read_bytes()
        # No missing confirm or stale digest may create even an attempt.
        self.assertNotEqual(self.apply(confirm=False)[0], 0)
        self.assertNotEqual(self.apply(sha="0" * 64)[0], 0)
        self.assertNotEqual(self.case.invoke("apply", "--plan-sha256",
                                            self.plan["plan_sha256"], "--confirm")[0], 0)
        # Apply accepts neither an externally supplied command nor a receipt.
        self.assertNotEqual(self.case.invoke("apply", self.record_id, "--confirm",
                                             "--plan-sha256", self.plan["plan_sha256"],
                                             "--argv", "fixture")[0], 0)
        self.assertNotEqual(self.case.invoke("apply", self.record_id, "--confirm",
                                             "--plan-sha256", self.plan["plan_sha256"],
                                             "--receipt", "fixture.json")[0], 0)
        self.assertEqual(self.registry.read_bytes(), prior)
        self.assertFalse(self.fixture.cleanup_calls)
        # A #406 report-only digest from the same untouched V1 record has
        # no execution-protocol binding and is not an activation token.
        self.fixture.live_apply = False
        report_only_digest = self.case.assert_eligible(self.record_id)["plan_sha256"]
        self.fixture.live_apply = True
        self.assertNotEqual(report_only_digest, self.plan["plan_sha256"])
        self.assertNotEqual(self.apply(sha=report_only_digest)[0], 0)
        self.assertEqual(self.registry.read_bytes(), prior)
        self.assertFalse(self.fixture.cleanup_calls)
        self.case.succeed("claim", self.record_id)
        self.assertNotEqual(self.apply()[0], 0)
        self.assertFalse(self.fixture.cleanup_calls)
        self.assertEqual(self.case.assert_ineligible(self.record_id)["reason"], "ACTIVE_LEASE")

    def test_valid_exact_selected_profiles_and_full_target_apply_once(self):
        for profile in ("dev", "release", "all"):
            with self.subTest(profile=profile):
                self.prepare(profile)
                before = self.fixture.free_space()
                rc, result = self.apply_body()
                self.assertEqual(rc, 0, result)
                self.assertEqual(result["status"], "SUCCESS")
                self.assertEqual(self.ledger()["version"], 2)
                self.assertEqual(self.attempt()["stage"], "SUCCESS")
                self.assertEqual([call[2] for call in self.fixture.cleanup_calls],
                                 ["PREPARED", "STARTED"])
                self.assertFalse(self.fixture.selected.exists())
                self.assertEqual(self.case.snapshot(self.sibling), self.sibling_before)
                self.assertEqual({p: p.read_bytes() for p in self.source_paths}, self.source_before)
                self.assertEqual((self.path.parent.stat().st_dev, self.path.parent.stat().st_ino),
                                 self.parent_identity)
                if profile != "all":
                    selected = "debug" if profile == "dev" else "release"
                    protected = {p: data for p, data in self.target_before.items()
                                 if not p.startswith(selected + "/")}
                    self.assertEqual(self.case.snapshot(self.path), protected)
                # The receipt records observed free space before and after,
                # not a predicted amount based on file sizes.
                observed = self.fixture.free_space()
                attempt = self.attempt()
                self.assertEqual(attempt["before"], before)
                self.assertEqual(attempt["after"], observed)
                self.assertEqual(attempt["plan_sha256"], self.plan["plan_sha256"])
                self.assertEqual(attempt["epoch"], self.plan["epoch"])
                for kind, lines in (("dryrun", self.fixture.dry_lines),
                                    ("clean", self.fixture.actual_lines)):
                    receipt = attempt[kind]
                    expected_log = ("\n".join(lines) + "\n").encode()
                    self.assertTrue(receipt["started"])
                    self.assertEqual(receipt["exit"], 0)
                    self.assertEqual(receipt["bytes"], len(expected_log))
                    self.assertEqual(receipt["sha256"], digest(expected_log))
                    logfile = self.registry.parent / "apply-logs" / receipt["name"]
                    self.assertEqual(logfile.read_bytes(), expected_log)
                    self.assertEqual(logfile.stat().st_mode & 0o777, 0o600)
                self.assertEqual(observed["statfs_available_bytes"],
                                 before["statfs_available_bytes"] + 4096)
                self.assertEqual(self.case.assert_ineligible(self.record_id,
                                                              expected="ABSENT")["reason"],
                                 "APPLIED")
                self.fixture.live_apply = False
                self.assertEqual(self.case.assert_ineligible(self.record_id,
                                                              expected="ABSENT")["reason"],
                                 "APPLIED")
                self.fixture.live_apply = True
                calls = list(self.fixture.cleanup_calls)
                success_registry = self.registry.read_bytes()
                rc, replay = self.apply_body()
                self.assertEqual(rc, 0, replay)
                self.assertEqual(replay["status"], "SUCCESS")
                self.assertEqual(self.attempt(), attempt)
                self.assertEqual(self.registry.read_bytes(), success_registry)
                self.case.reject("claim", self.record_id)
                self.assertEqual(self.fixture.cleanup_calls, calls)
                # Reappearance at the same path is an unknown new generation.
                self.fixture.selected.mkdir(parents=True)
                self.case.assert_ineligible(self.record_id)
                self.assertNotEqual(self.apply()[0], 0)
                self.assertEqual(self.fixture.cleanup_calls, calls)

    def test_strict_dryrun_rejects_inexact_list_and_invalid_grammar(self):
        variants = ("outside", "other-profile", "relative", "traversal", "duplicate",
                    "missing-directory", "summary-only", "wrong-count", "bad-size",
                    "missing-warning", "extra-warning", "unknown-line", "control", "bad-unit")
        for corrupt in variants:
            with self.subTest(corrupt=corrupt):
                self.prepare()
                lines = list(self.fixture.dry_lines)
                selected = self.fixture.selected
                regular_file = str(selected / "deps" / "fixture-bin")
                if corrupt == "outside":
                    lines.insert(-2, str(self.case.home / "outside-fixture"))
                elif corrupt == "other-profile":
                    lines.insert(-2, str(self.path / "release" / "retained-fixture"))
                elif corrupt == "relative":
                    lines[lines.index(regular_file)] = "debug/deps/fixture-bin"
                elif corrupt == "traversal":
                    lines[lines.index(regular_file)] = str(selected) + "/deps/../deps/fixture-bin"
                elif corrupt == "duplicate":
                    lines.insert(-2, regular_file)
                elif corrupt == "missing-directory":
                    lines.remove(str(selected / "deps"))
                elif corrupt == "summary-only":
                    lines = [lines[0], *lines[-2:]]
                elif corrupt == "wrong-count":
                    lines[-2] = f"Summary {self.fixture.file_count + 1} files, 100B total"
                elif corrupt == "bad-size":
                    lines[-2] = f"Summary {self.fixture.file_count} files, unknown total"
                elif corrupt == "missing-warning":
                    lines.pop()
                elif corrupt == "extra-warning":
                    lines.append("warning: unexpected fixture warning")
                elif corrupt == "unknown-line":
                    lines.insert(-2, "unexpected fixture output")
                elif corrupt == "control":
                    lines[lines.index(regular_file)] = regular_file + "\x1b[0m"
                elif corrupt == "bad-unit":
                    lines[0] = "Running as unit: unexpected.fixture"
                self.fixture.dry_override = ("\n".join(lines) + "\n").encode()
                self.assert_refused_dryrun()

    def test_nonzero_or_unavailable_dryrun_never_enters_actual_cleanup(self):
        for kind in ("nonzero", "unavailable", "interrupted"):
            with self.subTest(kind=kind):
                self.prepare()
                if kind == "nonzero":
                    self.fixture.dry_exit = 101
                elif kind == "unavailable":
                    self.fixture.dry_error = cleanup.Hold("CLEAN_TIMEOUT")
                else:
                    self.fixture.dry_error = KeyboardInterrupt()
                self.assert_refused_dryrun()
                self.assertTrue(self.attempt()["dryrun"]["started"])
                self.assertIsNone(self.attempt()["clean"])

    def test_after_dryrun_changes_to_live_facts_refuse_actual_command(self):
        variants = ("ref", "evidence", "source", "marker", "parent", "target", "profile",
                    "symlink", "process", "space")
        for change in variants:
            with self.subTest(change=change):
                self.prepare()
                def changed():
                    if change == "ref":
                        self.fixture.pull["head"]["sha"] = OTHER
                    elif change == "evidence":
                        self.fixture.files[(PIN, self.case.repo_path)] = b"changed proof"
                    elif change == "source":
                        self.fixture.head = OTHER
                    elif change == "marker":
                        (self.path / "CACHEDIR.TAG").write_bytes(b"changed marker")
                    elif change == "parent":
                        parent = self.path.parent
                        old = self.case.home / "prior-desktop-parent"
                        parent.rename(old)
                        shutil.copytree(old, parent)
                    elif change == "target":
                        old = self.case.home / "prior-target"
                        self.path.rename(old)
                        shutil.copytree(old, self.path)
                    elif change == "profile":
                        old = self.case.home / "prior-profile"
                        self.fixture.selected.rename(old)
                        shutil.copytree(old, self.fixture.selected)
                    elif change == "symlink":
                        (self.fixture.selected / "linked").symlink_to(self.sibling)
                    elif change == "process":
                        self.fixture.proc = "RELEVANT_PROCESS_ACTIVE"
                    elif change == "space":
                        self.fixture.space["btrfs_min_bytes"] = 6 * 2**30 - 1
                        self.fixture.space["conservative_available_bytes"] = 6 * 2**30 - 1
                self.fixture.dry_hook = changed
                rc, body = self.apply_body()
                self.assertNotEqual(rc, 0, body)
                self.assertEqual(body["status"], "HOLD")
                self.assertEqual([call[2] for call in self.fixture.cleanup_calls], ["PREPARED"])
                self.assert_attempt_hold("REFUSED_PRE_APPLY")

    def test_immediate_commit_gate_rechecks_target_after_started_is_persisted(self):
        for change in ("marker", "rustc-info", "profile"):
            with self.subTest(change=change):
                self.prepare()
                original = self.fixture.process_hold
                changed = False
                def precommit_change(paths):
                    nonlocal changed
                    attempt = self.ledger().get("attempts", {}).get(self.record_id)
                    if attempt and attempt["stage"] == "STARTED" and not changed:
                        # Mutation between the full live-plan recheck and last
                        # local identity gate. No cleanup runner may start.
                        if change == "marker":
                            (self.path / "CACHEDIR.TAG").write_bytes(b"changed before launch")
                        elif change == "rustc-info":
                            (self.path / ".rustc_info.json").write_bytes(b"changed before launch")
                        else:
                            old = self.case.home / "prior-profile-before-launch"
                            self.fixture.selected.rename(old)
                            shutil.copytree(old, self.fixture.selected)
                        changed = True
                    return original(paths)
                with mock.patch.object(self.fixture, "process_hold", side_effect=precommit_change):
                    rc, body = self.apply_body()
                self.assertTrue(changed)
                self.assertNotEqual(rc, 0, body)
                self.assertEqual(body["status"], "HOLD")
                self.assertEqual([call[2] for call in self.fixture.cleanup_calls], ["PREPARED"])
                self.assertEqual((self.fixture.selected / "deps" / "fixture-bin").read_bytes(),
                                 b"fixture-stub, not a binary")
                self.assertEqual(self.attempt()["stage"], "REFUSED_PRE_APPLY")
                self.assertFalse(self.attempt()["clean"]["started"])
                self.assertIsNone(self.attempt()["clean"]["exit"])
                self.assert_attempt_hold("REFUSED_PRE_APPLY")

    def test_cross_profile_hardlink_cannot_clean_one_side_of_shared_inode(self):
        case = RetirementTests("test_exact_handback_candidate_is_read_only_and_plan_is_guarded")
        case.setUp()
        self.addCleanup(case.doCleanups)
        case.fixture = ApplyFixtureBackend(case.root, case.home)
        record_id = case.register(profile="dev")
        path = case.marker()
        (path / "release").mkdir()
        protected = path / "release" / "shared-fixture"
        shared = path / "debug" / "deps" / "fixture-bin"
        os.link(shared, protected)
        case.seal_existing(record_id)
        case.handback(record_id)
        plan = case.assert_eligible(record_id)
        case.fixture.prepare(record_id, path, "dev", plan)
        rc, out, err = case.invoke("apply", record_id, "--plan-sha256",
                                   plan["plan_sha256"], "--confirm")
        self.assertNotEqual(rc, 0, (out, err))
        self.assertIn("PROTECTED_PROFILE_HARDLINK", err + out)
        self.assertFalse(case.fixture.cleanup_calls)
        self.assertEqual(shared.stat().st_ino, protected.stat().st_ino)
        self.assertEqual(shared.stat().st_nlink, 2)
        self.assertEqual(case.fixture.ledger()["version"], 1)

    def test_successful_receipt_replay_refuses_changed_private_log(self):
        self.prepare()
        rc, result = self.apply_body()
        self.assertEqual(rc, 0, result)
        count = len(self.fixture.cleanup_calls)
        logfile = self.registry.parent / "apply-logs" / self.attempt()["clean"]["name"]
        logfile.write_bytes(b"unexpected edited fixture log")
        self.case.assert_ineligible(self.record_id)
        self.assertNotEqual(self.apply()[0], 0)
        self.assertEqual(len(self.fixture.cleanup_calls), count)

    def test_failed_or_uncertain_actual_attempt_never_retries(self):
        for failure in ("nonzero", "timeout", "wrong-output", "missing-absence",
                        "protected-profile-change", "protected-source-change",
                        "protected-parent-change"):
            with self.subTest(failure=failure):
                self.prepare()
                if failure == "nonzero":
                    # Simulate a partial/nonzero process result; absence
                    # alone may not convert this to successful authority.
                    self.fixture.actual_exit = 101
                elif failure == "timeout":
                    self.fixture.actual_error = cleanup.Hold("CLEAN_TIMEOUT")
                elif failure == "wrong-output":
                    self.fixture.actual_override = b"unexpected fixture output\n"
                elif failure == "missing-absence":
                    self.fixture.remove_selected = False
                elif failure == "protected-profile-change":
                    self.fixture.actual_hook = lambda: (self.path / "release" / "retained-fixture").write_bytes(b"changed")
                elif failure == "protected-source-change":
                    self.fixture.actual_hook = lambda: (self.path.parent / "Cargo.toml").write_bytes(b"changed")
                elif failure == "protected-parent-change":
                    def replace_parent():
                        parent = self.path.parent
                        old = self.case.home / "prior-parent-after-clean"
                        parent.rename(old)
                        shutil.copytree(old, parent)
                    self.fixture.actual_hook = replace_parent
                rc, body = self.apply_body()
                self.assertNotEqual(rc, 0, body)
                self.assertEqual(body["status"], "HOLD")
                self.assertEqual([call[2] for call in self.fixture.cleanup_calls],
                                 ["PREPARED", "STARTED"])
                self.assert_attempt_hold("FAILED_UNCERTAIN")

    def test_uncertain_attempt_interlocks_another_previously_eligible_record(self):
        self.prepare()
        second_wt = "worktrees/fixture-second-apply"
        second_target = second_wt + "/desktop/target"
        self.case.make_source(second_wt)
        second = self.case.register(wt=second_wt, target=second_target)
        path = self.case.seal(second, second_target)
        # Save a fully valid active generation and exact proposal before its
        # normal handback, for the non-routine pending-ledger fixture below.
        active_second = self.ledger()["records"][second]
        receipt, _ = self.case.handback(second, path=f"pr-42/artifacts/{second}.json")
        second_proof = self.case.publish(receipt, path=f"pr-42/artifacts/{second}.json")
        second_plan = self.case.assert_eligible(second)
        second_before = self.case.snapshot(path)
        self.assertEqual(self.case.assert_eligible(self.record_id)["plan_sha256"],
                         self.plan["plan_sha256"])
        self.fixture.actual_error = cleanup.Hold("CLEAN_TIMEOUT")
        rc, result = self.apply_body()
        self.assertNotEqual(rc, 0, result)
        self.assertEqual(self.attempt()["stage"], "FAILED_UNCERTAIN")
        calls = list(self.fixture.cleanup_calls)
        rc, out, err = self.case.invoke("apply", second, "--plan-sha256",
                                        second_plan["plan_sha256"], "--confirm")
        self.assertNotEqual(rc, 0, (out, err))
        self.assertEqual(self.fixture.cleanup_calls, calls)
        self.assertEqual(self.case.snapshot(path), second_before)
        self.assertNotIn(second, self.ledger()["attempts"])

        # Routine apply requires all other leases handed back. Deliberately
        # construct the exceptional pending-ledger state in this temporary
        # fixture only: a valid active generation coexists with the preserved
        # uncertain attempt. Handback must fail closed even if the generation
        # and its pinned receipt are otherwise valid; never release the lease.
        pending = self.ledger()
        pending["records"][second] = active_second
        self.registry.write_text(json.dumps(pending, sort_keys=True) + "\n")
        self.assertEqual(self.ledger()["records"][second]["lease"], "active")
        ledger_before = self.registry.read_bytes()
        out, err = self.case.reject("handback", second, *second_proof)
        self.assertIn("UNRESOLVED_APPLY_ATTEMPT", err + out)
        self.assertEqual(self.registry.read_bytes(), ledger_before)
        self.assertEqual(self.fixture.cleanup_calls, calls)
        self.assertEqual(self.case.snapshot(path), second_before)
        self.assertEqual(self.ledger()["records"][second]["lease"], "active")

    def test_interrupt_after_start_leaves_durable_uncertain_attempt(self):
        self.prepare()
        self.fixture.actual_error = KeyboardInterrupt()
        try:
            rc, _, _ = self.apply()
        except KeyboardInterrupt:
            pass
        else:
            self.assertNotEqual(rc, 0)
        self.assertEqual([call[2] for call in self.fixture.cleanup_calls],
                         ["PREPARED", "STARTED"])
        self.assertIn(self.attempt()["stage"], ("STARTED", "FAILED_UNCERTAIN"))
        self.assert_attempt_hold()


class ManagedApplyFixtureBackend(ApplyFixtureBackend):
    """Use only disposable generated stubs; check both execution locks."""

    def __init__(self, root, home):
        super().__init__(root, home)
        self.targets = {}
        self.source_overrides = {}
        self.pull_overrides = {}

    def source(self, worktree):
        if worktree in self.source_overrides:
            return copy.deepcopy(self.source_overrides[worktree])
        return super().source(worktree)

    def pr(self, number):
        if number in self.pull_overrides:
            return copy.deepcopy(self.pull_overrides[number])
        return super().pr(number)

    def manager_process_hold(self, paths):
        # Separate state-machine simulation; the pinned ordinary reader has
        # its own synthetic descriptor tests below.
        return self.process_hold(paths)

    def run_cleanup(self, argv, cwd, log):
        if "--dry-run" in argv:
            current = [r for r in self.ledger()["attempts"].values() if r["stage"] == "PREPARED"]
            assert len(current) == 1, current
            record_id = current[0]["id"]
            self.prepare(record_id, *self.targets[record_id])
        import fcntl
        slot = self.root / "generated-retirement" / "manager-slot"
        assert self._manager_slot_fd is not None
        assert cleanup.identity(os.fstat(self._manager_slot_fd)) == cleanup.identity(slot.stat())
        with slot.open("rb") as lock:
            try:
                fcntl.flock(lock.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                pass
            else:
                raise AssertionError("manager build slot was not exclusive")
        return super().run_cleanup(argv, cwd, log)


class ManagedSweepTests(unittest.TestCase):
    def setUp(self):
        self.case = RetirementTests("test_exact_handback_candidate_is_read_only_and_plan_is_guarded")
        self.case.setUp()
        self.addCleanup(self.case.doCleanups)
        self.fixture = ManagedApplyFixtureBackend(self.case.root, self.case.home)
        self.case.fixture = self.fixture
        self.tool_sha = digest(TOOL.read_bytes())
        self.registry = self.case.root / "generated-retirement" / "registry.json"
        self.serial = 0

    def enable(self):
        result = self.case.succeed("manager-policy", "enable", "--tool-sha256", self.tool_sha)
        self.assertEqual(result["status"], "ENABLED")
        self.assertEqual(self.fixture.ledger()["version"], 4)

    def complete(self, *, managed=True, role="build", profile="dev", native=False,
                 handback=True, disposition=None, replace=None, source_head=None, pr=PR):
        self.serial += 1
        relative = f"review-managed-{self.serial}/target"
        (self.case.root / relative).parent.mkdir()
        wt = self.case.wt
        if source_head is not None:
            wt = f"worktrees/managed-{self.serial}"
            worktree = self.case.make_source(wt)
            self.fixture.source_overrides[worktree] = {
                "head": source_head, "tree": self.fixture.commits[source_head]["tree"],
                "parents": self.fixture.commits[source_head]["parents"],
                "pin": "1.100.1", "reflog": [source_head],
            }
        rid = self.case.register(wt=wt, target=relative, role=role, profile=profile,
                                 group="native" if role == "baseline" else None, managed=managed, pr=pr)
        path = self.case.marker(relative, profile=profile, baseline=native)
        if native:
            (path / "release/bdrpg-editor").chmod(0o700)
        self.case.seal_existing(rid)
        if handback:
            self.case.handback(rid, path=f"pr-{pr}/artifacts/{rid}.json",
                               disposition=disposition or ("baseline" if role == "baseline" else "retire"),
                               replace=replace)
        return rid, path

    def next_squash(self):
        # The next PR's detached trial is equivalent to its squash merge,
        # not its ancestor. Old PR source correspondence remains recoverable.
        head, merge, trial = "9" * 40, "b" * 40, "c" * 40
        tree = "d" * 40
        self.fixture.commits.update({
            head: {"tree": tree, "parents": [MASTER]},
            merge: {"tree": tree, "parents": [MASTER]},
            trial: {"tree": tree, "parents": [MASTER, head]},
        })
        pr = copy.deepcopy(self.fixture.pull)
        pr.update(number=PR + 1, merge_commit_sha=merge)
        pr["head"]["sha"] = head
        pr["base"]["sha"] = MASTER
        self.fixture.pull_overrides[PR + 1] = pr
        self.fixture.refs["master"] = merge
        return trial

    def rows(self):
        return {row["id"]: row for row in self.case.succeed("sweep")["records"]}

    def prepare_execution(self, *targets):
        rows = self.rows()
        for rid, path in targets:
            row = rows[rid]
            self.assertEqual(row["status"], "ELIGIBLE", row)
            self.fixture.targets[rid] = (path, row["profile"], row)
        return rows

    def execute(self, *args):
        rc, out, err = self.case.invoke("sweep", "--execute", *args)
        return rc, json.loads(out) if out else json.loads(err)

    def test_disabled_old_records_and_stale_tool_never_enlist(self):
        self.assertEqual(self.case.succeed("sweep")["status"], "DISABLED")
        self.case.reject("manager-policy", "enable", "--tool-sha256", "0" * 64)
        self.assertFalse(self.registry.exists())
        old, path = self.complete(managed=False)
        self.enable()
        self.assertEqual(self.rows(), {})
        self.assertEqual(self.case.row(old)["status"], "ELIGIBLE")
        rid, new = self.complete()
        self.assertEqual(self.case.row(rid)["reason"], "MANAGER_SWEEP_REQUIRED")
        row = self.rows()[rid]
        self.assertEqual(row["status"], "ELIGIBLE")
        self.case.reject("apply", rid, "--confirm", "--plan-sha256", row["plan_sha256"])
        self.case.succeed("manager-policy", "disable")
        self.assertEqual(self.case.succeed("sweep")["status"], "DISABLED")
        self.assertNotEqual(self.execute()[0], 0)
        self.assertTrue(path.exists() and new.exists())
        self.assertFalse(self.fixture.cleanup_calls)
        self.enable()
        with cleanup.registry(self.fixture) as (data, save):
            data["manager_policy"]["enabled_tool_sha256"] = "0" * 64
            save()
        self.assertEqual(self.case.succeed("sweep")["status"], "DISABLED")
        self.assertNotEqual(self.execute()[0], 0)
        self.assertEqual(self.fixture.ledger()["attempts"], {})

    def test_production_binding_missing_or_changed_never_runs(self):
        # Model the production root with a disposable HOME and injected host
        # facts. No actual host observation or command is used in this test.
        host = {"boot_id": "0" * 8 + "-0000-0000-0000-" + "0" * 12,
                "pid_namespace": "pid:[42]", "mount_namespace": "mnt:[43]",
                "user_namespace": "user:[45]", "root_identity": [1, 1],
                "uid": os.getuid(), "cache_identity": [1, 2]}
        expected = digest(cleanup.canonical(host))
        with mock.patch.object(Path, "home", return_value=self.case.home), \
             mock.patch.object(self.fixture, "fixture_apply_allowed", return_value=False), \
             mock.patch.object(self.fixture, "review_host", return_value=host):
            _, err = self.case.reject("manager-policy", "enable", "--tool-sha256", self.tool_sha)
            self.assertIn("MANAGER_HOST_CONTEXT_UNVERIFIED", err)
            self.assertFalse(self.registry.exists())
            _, err = self.case.reject("manager-policy", "enable", "--tool-sha256", self.tool_sha,
                                      "--host-context-sha256", "0" * 64)
            self.assertIn("MANAGER_HOST_CONTEXT_CHANGED", err)
            self.assertFalse(self.registry.exists())
            self.case.succeed("manager-policy", "enable", "--tool-sha256", self.tool_sha,
                              "--host-context-sha256", expected)
            rid, path = self.complete()
            self.assertEqual(self.rows()[rid]["status"], "ELIGIBLE")
            host["pid_namespace"] = "pid:[44]"
            body = self.case.succeed("manager-policy", "status")
            self.assertEqual(body["status"], "HOLD")
            self.assertEqual(body["reason"], "MANAGER_HOST_CONTEXT_CHANGED")
            self.case.reject("sweep")
            rc, body = self.execute()
            self.assertNotEqual(rc, 0, body)
            self.assertEqual(body["reason"], "MANAGER_HOST_CONTEXT_CHANGED")
            self.case.reject("manager-slot", "--", "fixture-command-must-not-launch")
            self.assertTrue(path.exists())
            self.assertFalse(self.fixture.cleanup_calls)
            self.assertFalse(self.fixture.ledger()["attempts"])
            host["pid_namespace"] = "pid:[42]"
            self.prepare_execution((rid, path))
            self.fixture.dry_hook = lambda: host.update(mount_namespace="mnt:[46]")
            rc, body = self.execute()
            self.assertNotEqual(rc, 0, body)
            self.assertEqual(self.fixture.ledger()["attempts"][rid]["stage"], "REFUSED_PRE_APPLY")
            self.assertEqual(len(self.fixture.cleanup_calls), 1)
            self.assertTrue((path / "debug").exists())
            self.case.succeed("manager-policy", "disable")

    def test_manager_registration_does_not_adopt_or_allow_whole_targets(self):
        self.enable()
        legacy = self.case.marker()
        self.case.reject("register", "--managed", "--worktree", self.case.wt,
                         "--target", self.case.target, "--profile", "dev",
                         "--role", "build", "--manifest", "desktop/Cargo.toml", "--pr", PR)
        self.case.reject("register", "--managed", "--worktree", self.case.wt,
                         "--target", self.case.wt + "/desktop/target-iteration",
                         "--profile", "all", "--role", "build", "--manifest",
                         "desktop/Cargo.toml", "--pr", PR)
        self.assertTrue(legacy.exists())
        self.assertEqual(self.rows(), {})
        self.assertFalse(self.fixture.cleanup_calls)
        with cleanup.registry(self.fixture) as (data, save):
            # Older process-review commands must not downgrade the
            # versioned policy ledger or erase its members.
            cleanup.process_grants(data)
            save()
        self.assertEqual(self.fixture.ledger()["version"], 4)

    def test_terminal_disposition_is_atomic_and_pending_cannot_sweep(self):
        self.enable()
        rid, path = self.complete(profile="release", native=True, handback=False)
        rc, receipt, err = self.case.proposal(rid)
        self.assertEqual(rc, 0, err)
        published = self.case.publish(receipt, path=f"pr-42/artifacts/{rid}.json")
        self.case.reject("handback", rid, *published)
        self.assertEqual(self.fixture.ledger()["records"][rid]["lease"], "active")
        self.assertEqual(self.fixture.ledger()["manager_policy"]["members"][rid], "pending")
        rc, body = self.execute()
        self.assertNotEqual(rc, 0, body)
        self.assertEqual(body["applied"], 0)
        self.assertTrue((path / "release/bdrpg-editor").exists())
        self.case.succeed("handback", rid, *published, "--manager-disposition", "candidate")
        data = self.fixture.ledger()
        self.assertEqual(data["records"][rid]["lease"], "handed-back")
        self.assertEqual(data["manager_policy"]["keep"], {"candidate": rid})
        self.assertEqual(data["manager_policy"]["members"][rid], "kept")
        self.assertEqual(self.rows()[rid]["reason"], "MANAGER_KEEP_SLOT")
        self.case.reject("claim", rid)
        self.case.succeed("manager-release", "candidate", rid)
        self.assertEqual(self.rows()[rid]["status"], "ELIGIBLE")

    def test_three_keep_slots_and_baseline_replacement_remains_live(self):
        self.enable()
        self.fixture.commits[TRIAL] = {"tree": TREE, "parents": [BASE, HEAD]}
        old, old_path = self.complete(role="baseline", profile="release", native=True,
                                      source_head=TRIAL)
        self.assertEqual(self.rows()[old]["reason"], "MANAGER_KEEP_SLOT")
        self.fixture.clock += 1
        trial = self.next_squash()
        self.assertFalse(self.fixture.ancestor(self.case.root, TRIAL, trial))
        newer, new_path = self.complete(role="baseline", profile="release", native=True,
                                        source_head=trial, handback=False, pr=PR + 1)
        rc, receipt, err = self.case.proposal(newer)
        self.assertEqual(rc, 0, err)
        published = self.case.publish(receipt, path=f"pr-{PR + 1}/artifacts/{newer}.json")
        self.case.reject("handback", newer, *published, "--manager-disposition", "baseline")
        self.assertEqual(self.fixture.ledger()["records"][newer]["lease"], "active")
        self.case.succeed("handback", newer, *published,
                          "--manager-disposition", "baseline", "--replace", old)
        candidate, _ = self.complete(profile="release", native=True, disposition="candidate")
        owner, _ = self.complete(profile="release", native=True, disposition="owner-acceptance")
        rows = self.rows()
        self.assertEqual(rows[old]["status"], "ELIGIBLE", rows)
        self.assertEqual({rows[rid]["reason"] for rid in (newer, candidate, owner)},
                         {"MANAGER_KEEP_SLOT"})
        self.assertEqual(len(self.fixture.ledger()["manager_policy"]["keep"]), 3)
        self.case.succeed("manager-release", "candidate", candidate)
        self.assertEqual(self.rows()[candidate]["status"], "ELIGIBLE")
        # A missing/replaced current baseline revokes the old one's
        # eligibility even though its own source/evidence stayed intact.
        (new_path / "release/bdrpg-editor").rename(self.case.home / "missing-replacement")
        self.assertEqual(self.rows()[old]["status"], "HOLD")
        self.assertTrue(old_path.exists())
        self.assertFalse(self.fixture.cleanup_calls)

    def test_replace_missing_baseline_preserves_old_and_rejects_older_source(self):
        self.enable()
        old, old_path = self.complete(role="baseline", profile="release", native=True)
        (old_path / "release").rename(self.case.home / "missing-old-baseline")
        self.fixture.clock += 1
        trial = self.next_squash()
        new, _ = self.complete(role="baseline", profile="release", native=True,
                               source_head=trial, replace=old, pr=PR + 1)
        rows = self.rows()
        self.assertEqual(rows[old]["reason"], "MANAGER_RETIRED_SLOT_UNQUALIFIED")
        self.assertEqual(rows[new]["reason"], "MANAGER_KEEP_SLOT")
        self.assertEqual(self.fixture.ledger()["manager_policy"]["keep"], {"baseline": new})
        self.fixture.clock += 100
        older, _ = self.complete(role="baseline", profile="release", native=True, handback=False)
        rc, receipt, err = self.case.proposal(older)
        self.assertEqual(rc, 0, err)
        published = self.case.publish(receipt, path=f"pr-42/artifacts/{older}.json")
        _, err = self.case.reject("handback", older, *published,
                                  "--manager-disposition", "baseline", "--replace", new)
        self.assertIn("MANAGER_BASELINE_NOT_NEWER_COMPATIBLE", err)
        self.assertEqual(self.fixture.ledger()["records"][older]["lease"], "active")
        self.assertEqual(self.fixture.ledger()["manager_policy"]["keep"], {"baseline": new})
        self.assertFalse(self.fixture.cleanup_calls)

    def test_recoverable_but_nonintegrated_tree_cannot_be_kept_as_baseline(self):
        self.enable()
        self.fixture.commits[MERGE]["tree"] = OTHER
        rid, _ = self.complete(role="baseline", profile="release", native=True, handback=False)
        rc, receipt, err = self.case.proposal(rid)
        self.assertEqual(rc, 0, err)
        published = self.case.publish(receipt, path=f"pr-42/artifacts/{rid}.json")
        _, err = self.case.reject("handback", rid, *published, "--manager-disposition", "baseline")
        self.assertIn("MANAGER_BASELINE_NOT_INTEGRATED_SOURCE", err)
        self.assertEqual(self.fixture.ledger()["records"][rid]["lease"], "active")
        self.assertEqual(self.fixture.ledger()["manager_policy"]["keep"], {})

    def test_release_stale_candidate_frees_slot_without_deletion(self):
        self.enable()
        old, path = self.complete(profile="release", native=True, disposition="candidate")
        (path / "release/bdrpg-editor").write_bytes(b"changed")
        result = self.case.succeed("manager-release", "candidate", old)
        self.assertEqual(result["disposition"], "retained-unqualified")
        self.assertEqual(self.rows()[old]["reason"], "MANAGER_RETIRED_SLOT_UNQUALIFIED")
        new, _ = self.complete(profile="release", native=True, disposition="candidate")
        self.assertEqual(self.fixture.ledger()["manager_policy"]["keep"], {"candidate": new})
        self.assertTrue(path.exists())
        self.assertFalse(self.fixture.cleanup_calls)

    def test_active_unknown_held_and_reopened_records_never_execute(self):
        self.enable()
        rid, path = self.complete()
        other, _ = self.complete(handback=False)
        self.assertEqual(self.rows()[rid]["reason"], "OTHER_ACTIVE_LEASE")
        self.assertNotEqual(self.execute()[0], 0)
        self.case.handback(other, path=f"pr-42/artifacts/{other}.json")
        self.fixture.proc = "PROCESS_CHECK_UNAVAILABLE"
        self.assertEqual(self.rows()[rid]["reason"], "PROCESS_CHECK_UNAVAILABLE")
        self.assertNotEqual(self.execute()[0], 0)
        self.fixture.proc = None
        self.case.succeed("hold", other, "--reason", "prior-refusal")
        self.fixture.pull["state"] = "open"
        self.fixture.pull["merged"] = False
        self.assertEqual(self.rows()[rid]["reason"], "PR_NOT_MERGED")
        self.execute()
        self.assertTrue(path.exists())
        self.assertFalse(self.fixture.cleanup_calls)
        self.assertEqual(self.fixture.ledger()["attempts"], {})

    def test_slot_busy_and_success_receipt_only_with_metadata_refresh(self):
        self.enable()
        rid, path = self.complete()
        protected = path / "release"
        # Do not add the sibling after handback; first make another exact
        # registered generation with a real protected fixture sibling.
        self.case.succeed("claim", rid)
        record = self.fixture.ledger()["records"][rid]
        self.case.registrations[rid] = record
        protected.mkdir()
        witness = protected / "protected-fixture"
        witness.write_bytes(b"retained")
        self.case.seal_existing(rid)
        self.case.handback(rid, path=f"pr-42/artifacts/{rid}-new.json")
        self.prepare_execution((rid, path))
        with cleanup.manager_slot(self.fixture):
            rc, body = self.execute()
            self.assertNotEqual(rc, 0)
            self.assertEqual(body["reason"], "MANAGER_SLOT_BUSY")
        self.assertFalse(self.fixture.cleanup_calls)
        before = self.fixture.free_space()
        marker = (path / "CACHEDIR.TAG").read_bytes()
        rustc = path / ".rustc_info.json"
        original_inode = rustc.stat().st_ino

        def refresh(fingerprint):
            rustc.write_text(json.dumps({"rustc_fingerprint": fingerprint,
                                         "outputs": {"fixture": "changed"}, "successes": {}}))

        self.fixture.dry_hook = lambda: refresh(42)
        self.fixture.actual_hook = lambda: refresh(43)
        rc, body = self.execute()
        self.assertEqual(rc, 0, body)
        self.assertEqual(body["applied"], 1, body)
        self.assertFalse((path / "debug").exists())
        self.assertEqual(witness.read_bytes(), b"retained")
        self.assertEqual((path / "CACHEDIR.TAG").read_bytes(), marker)
        self.assertEqual(rustc.stat().st_ino, original_inode)
        attempt = self.fixture.ledger()["attempts"][rid]
        self.assertEqual(attempt["stage"], "SUCCESS")
        self.assertEqual(attempt["before"], before)
        self.assertEqual(attempt["after"], self.fixture.free_space())
        self.assertNotEqual(attempt["protection"]["rustc_info_sha256"],
                            attempt["manager_metadata"]["after_dryrun_sha256"])
        self.assertEqual(attempt["manager_metadata"]["after_clean_sha256"], digest(rustc.read_bytes()))
        calls = len(self.fixture.cleanup_calls)
        rc, replay = self.execute()
        self.assertEqual(rc, 0, replay)
        self.assertEqual(replay["applied"], 0, replay)
        self.assertEqual(replay["records"][0]["reason"], "APPLIED")
        self.assertEqual(len(self.fixture.cleanup_calls), calls)
        refresh(44)
        rc, body = self.execute()
        self.assertEqual(rc, 0, body)
        self.assertEqual(body["status"], "NO_WORK")
        self.assertEqual(body["records"][0]["status"], "COMPLETED")
        self.assertEqual(body["records"][0]["reason"], "APPLIED_LATER_DRIFT")
        self.assertEqual(len(self.fixture.cleanup_calls), calls)
        self.fixture.dry_hook = self.fixture.actual_hook = None
        next_id, next_path = self.complete()
        self.prepare_execution((next_id, next_path))
        rc, body = self.execute()
        self.assertEqual(rc, 0, body)
        self.assertEqual(body["applied"], 1)
        self.assertEqual(self.fixture.ledger()["attempts"][rid], attempt)
        self.assertEqual(len(self.fixture.cleanup_calls), calls + 2)

    def test_dryrun_protected_or_metadata_identity_changes_refuse_actual(self):
        for kind in ("source-like-target-file", "metadata-inode"):
            with self.subTest(kind=kind):
                self.enable()
                rid, path = self.complete()
                self.prepare_execution((rid, path))
                rustc = path / ".rustc_info.json"

                def change():
                    if kind == "source-like-target-file":
                        (path / "debug/deps/fixture-bin").write_bytes(b"unexpected mutation")
                    else:
                        rustc.rename(self.case.home / ("old-metadata-" + rid))
                        rustc.write_text(json.dumps({"rustc_fingerprint": 2, "outputs": {}, "successes": {}}))

                start = len(self.fixture.cleanup_calls)
                self.fixture.dry_hook = change
                rc, body = self.execute()
                self.assertNotEqual(rc, 0, body)
                self.assertEqual(self.fixture.ledger()["attempts"][rid]["stage"], "REFUSED_PRE_APPLY")
                self.assertEqual(len(self.fixture.cleanup_calls) - start, 1)
                self.assertTrue((path / "debug").exists())
                self.fixture.dry_hook = None
                self.execute()
                self.assertEqual(len(self.fixture.cleanup_calls) - start, 1)

    def test_slot_identity_change_during_dryrun_refuses_actual(self):
        self.enable()
        rid, path = self.complete()
        self.prepare_execution((rid, path))
        slot = self.registry.parent / "manager-slot"

        def replace_slot():
            slot.rename(self.case.home / "old-slot")
            slot.write_bytes(b"")
            slot.chmod(0o600)

        self.fixture.dry_hook = replace_slot
        rc, body = self.execute()
        self.assertNotEqual(rc, 0, body)
        self.assertEqual(body["records"][-1]["reason"], "MANAGER_SLOT_CHANGED")
        self.assertEqual(self.fixture.ledger()["attempts"][rid]["stage"], "REFUSED_PRE_APPLY")
        self.assertEqual(len(self.fixture.cleanup_calls), 1)
        self.assertTrue((path / "debug").exists())

    def test_after_clean_unexpected_protected_change_is_uncertain(self):
        self.enable()
        relative = "review-managed-protected/target"
        (self.case.root / relative).parent.mkdir()
        rid = self.case.register(target=relative, profile="dev", managed=True)
        path = self.case.marker(relative)
        protected = path / "release"
        protected.mkdir()
        witness = protected / "retained-fixture"
        witness.write_bytes(b"retained")
        self.case.seal_existing(rid)
        self.case.handback(rid, path=f"pr-42/artifacts/{rid}.json")
        self.prepare_execution((rid, path))
        self.fixture.actual_hook = lambda: witness.write_bytes(b"unexpected")
        rc, body = self.execute()
        self.assertNotEqual(rc, 0, body)
        self.assertEqual(self.fixture.ledger()["attempts"][rid]["stage"], "FAILED_UNCERTAIN")
        calls = len(self.fixture.cleanup_calls)
        self.execute()
        self.assertEqual(len(self.fixture.cleanup_calls), calls)

    def test_batch_limit_and_uncertain_attempt_interlock(self):
        self.enable()
        self.fixture.clock += 1
        first, first_path = self.complete()
        self.fixture.clock += 1
        second, second_path = self.complete()
        self.fixture.clock += 1
        third, third_path = self.complete()
        self.prepare_execution((first, first_path), (second, second_path), (third, third_path))
        rc, once = self.execute("--limit", "1")
        self.assertEqual(rc, 0, once)
        self.assertEqual(once["applied"], 1)
        self.assertFalse((first_path / "debug").exists())
        self.assertTrue((second_path / "debug").exists())
        self.fixture.actual_exit = 1
        rc, body = self.execute()
        self.assertNotEqual(rc, 0, body)
        self.assertEqual(self.fixture.ledger()["attempts"][second]["stage"], "FAILED_UNCERTAIN")
        self.assertTrue((third_path / "debug").exists())
        calls = len(self.fixture.cleanup_calls)
        rc, again = self.execute()
        self.assertNotEqual(rc, 0, again)
        self.assertEqual(len(self.fixture.cleanup_calls), calls)
        self.assertTrue((third_path / "debug").exists())

    def test_interrupted_dryrun_interlocks_managed_build_and_cleanup(self):
        self.enable()
        rid, path = self.complete()
        self.prepare_execution((rid, path))
        self.fixture.dry_error = KeyboardInterrupt()
        rc, body = self.execute()
        self.assertNotEqual(rc, 0, body)
        self.assertEqual(self.fixture.ledger()["attempts"][rid]["stage"], "FAILED_UNCERTAIN")
        self.assertTrue((path / "debug").exists())
        _, err = self.case.reject("manager-slot", "--", "fixture-command-must-not-launch")
        self.assertIn("UNRESOLVED_APPLY_ATTEMPT", err)
        rc, body = self.execute()
        self.assertNotEqual(rc, 0, body)
        self.assertEqual(body["reason"], "UNRESOLVED_APPLY_ATTEMPT")
        self.assertEqual(len(self.fixture.cleanup_calls), 1)

    def test_inherited_slot_survives_wrapper_close_until_child_exits(self):
        self.enable()
        # One harmless isolated Python child, never Cargo/systemd. It signals
        # readiness after checking the inherited FD, then waits on a pipe.
        child = None
        try:
            with cleanup.manager_slot(self.fixture) as (_, fd):
                child = subprocess.Popen(
                    [sys.executable, "-IB", "-c",
                     "import os,sys; os.fstat(int(sys.argv[1])); print('ready', flush=True); sys.stdin.read()",
                     str(fd)], pass_fds=(fd,), stdin=subprocess.PIPE, stdout=subprocess.PIPE)
                with selectors.DefaultSelector() as selector:
                    selector.register(child.stdout, selectors.EVENT_READ)
                    self.assertTrue(selector.select(5), "fixture child not ready")
                    self.assertEqual(child.stdout.readline(), b"ready\n")
            # Simulate wrapper's descriptor closing while the child survives.
            with self.assertRaisesRegex(cleanup.Hold, "MANAGER_SLOT_BUSY"):
                with cleanup.manager_slot(self.fixture):
                    self.fail("running child lost its cooperative slot")
            child.communicate(timeout=5)
            self.assertEqual(child.returncode, 0)
            with cleanup.manager_slot(self.fixture):
                pass
        finally:
            if child is not None and child.poll() is None:
                child.kill()
                child.communicate()


class ManagedOrdinaryProcessTests(unittest.TestCase):
    """Pinned descriptor reader with synthetic PIDs only, no live proc or grants."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="generated-cleanup-fixture-ordinary-proc-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.proc = self.root / "proc"
        self.proc.mkdir()
        self.target = self.root / "target"
        self.target.mkdir()
        self.unrelated = self.root / "unrelated"
        self.unrelated.mkdir()
        self.pid = os.getpid() + 10000
        for pid in (os.getpid(), self.pid):
            directory = self.proc / str(pid)
            (directory / "ns").mkdir(parents=True)
            (directory / "ns/mnt").symlink_to("mnt:[42]")
            (directory / "root").symlink_to(self.root)
        self.task = self.proc / str(self.pid)
        (self.task / "stat").write_text(" ".join(
            [str(self.pid), "(fixture-app)", "S", "1", *(["0"] * 17), "123", "0"]) + "\n")
        (self.task / "comm").write_text("fixture-app\n")
        (self.task / "status").write_text("Uid:\t" + "\t".join([str(os.getuid())] * 4) + "\n")
        (self.task / "cwd").symlink_to(self.unrelated)
        (self.task / "exe").symlink_to(self.unrelated / "helper")
        (self.task / "fd").mkdir()
        (self.task / "fd/3").symlink_to(self.unrelated / "open-file")
        (self.task / "maps").write_text("00400000-00401000 r--p 00000000 00:00 1 " +
                                        str(self.unrelated / "mapped-file") + "\n")
        self.backend = cleanup.Backend(root=self.root)

    def scan(self):
        # The production entry uses a fixed verified /proc mount; inject
        # only this descriptor fixture, not a process-proof manifest.
        def synthetic(*, ordinary):
            self.assertTrue(ordinary)
            return cleanup.fixture_directory(self.root, "proc")
        with mock.patch.object(cleanup, "live_proc_directory", side_effect=synthetic):
            return self.backend.manager_process_hold([self.target])

    def test_readable_unrelated_and_live_missing_or_inaccessible_hold(self):
        self.assertIsNone(self.scan())
        real_readlink = os.readlink

        def denied(name, *args, **kwargs):
            if name == "cwd":
                raise PermissionError("fixture opaque task")
            return real_readlink(name, *args, **kwargs)

        with mock.patch.object(cleanup.os, "readlink", side_effect=denied):
            self.assertEqual(self.scan(), "PROCESS_CHECK_UNAVAILABLE")
        (self.task / "cwd").unlink()
        self.assertEqual(self.scan(), "PROCESS_CHECK_UNAVAILABLE")
        (self.task / "cwd").symlink_to(self.unrelated)
        (self.task / "status").unlink()
        self.assertEqual(self.scan(), "PROCESS_CHECK_UNAVAILABLE")
        with mock.patch.object(cleanup, "live_proc_directory",
                               side_effect=cleanup.Hold("PROCESS_CHECK_UNAVAILABLE")):
            self.assertEqual(self.backend.manager_process_hold([self.target]),
                             "PROCESS_CHECK_UNAVAILABLE")

    def test_ordinary_mount_view_rejects_nested_mount(self):
        base = "25 1 0:42 / /proc rw,nosuid,nodev,noexec - proc proc rw\n"
        nested = "26 25 0:43 / /proc/sys rw - tmpfs tmpfs rw\n"
        cleanup.verify_visible_proc_mount(base, "0:42", ordinary=True)
        with self.assertRaisesRegex(cleanup.Hold, "PROCESS_CHECK_UNAVAILABLE"):
            cleanup.verify_visible_proc_mount(base + nested, "0:42", ordinary=True)

    def test_open_file_mapped_file_and_ambiguous_namespace_hold(self):
        fd = self.task / "fd/3"
        fd.unlink()
        fd.symlink_to(self.target / "open-artifact")
        self.assertEqual(self.scan(), "RELEVANT_PROCESS_ACTIVE")
        fd.unlink()
        fd.symlink_to(self.unrelated / "open-file")
        (self.task / "maps").write_text("00400000-00401000 r--p 00000000 00:00 1 " +
                                        str(self.target / "mapped-artifact") + " (deleted)\n")
        self.assertEqual(self.scan(), "RELEVANT_PROCESS_ACTIVE")
        (self.task / "maps").write_text("00400000-00401000 r--p 00000000 00:00 1 " +
                                        str(self.unrelated / "mapped-file") + "\n")
        namespace = self.task / "ns/mnt"
        namespace.unlink()
        namespace.symlink_to("mnt:[43]")
        self.assertEqual(self.scan(), "PROCESS_CHECK_UNAVAILABLE")


class ActualApplyEntryPointTests(unittest.TestCase):
    """Production CLI activation remains hard-disabled even with full syntax."""

    def test_apply_disabled_before_registry_or_external_probe(self):
        with tempfile.TemporaryDirectory(prefix="generated-cleanup-apply-cli-") as temp:
            home = Path(temp)
            bin_dir = home / "bin"
            bin_dir.mkdir()
            sentinel = home / "forbidden-command"
            for name in ("git", "gh", "cargo", "rustup", "systemd-run", "stat", "btrfs"):
                stub = bin_dir / name
                stub.write_text("#!/bin/sh\nprintf '%s\\n' forbidden > \"$HOME/forbidden-command\"\nexit 99\n")
                stub.chmod(0o700)
            env = {**os.environ, "HOME": str(home),
                   "PATH": str(bin_dir) + os.pathsep + os.environ["PATH"]}
            result = subprocess.run([sys.executable, "-IB", str(TOOL), "apply",
                                     "a" * 32, "--plan-sha256", "b" * 64, "--confirm"],
                                    env=env, capture_output=True, text=True, check=False)
            self.assertNotEqual(result.returncode, 0)
            disposition = json.loads(result.stderr or result.stdout)
            self.assertEqual(disposition["status"], "HOLD")
            self.assertEqual(disposition["reason"], "LIVE_APPLY_DISABLED")
            self.assertFalse((home / ".cache").exists())
            self.assertFalse(sentinel.exists())
            registry = home / ".cache/bdrpg/generated-retirement"
            registry.mkdir(parents=True)
            ledger = registry / "registry.json"
            ledger.write_bytes(b"not a valid fixture registry")
            repeat = subprocess.run([sys.executable, "-IB", str(TOOL), "apply",
                                     "a" * 32, "--plan-sha256", "b" * 64, "--confirm"],
                                    env=env, capture_output=True, text=True, check=False)
            self.assertEqual(json.loads(repeat.stderr or repeat.stdout)["reason"],
                             "LIVE_APPLY_DISABLED")
            self.assertEqual(ledger.read_bytes(), b"not a valid fixture registry")
            self.assertFalse((registry / "lock").exists())
            self.assertFalse(sentinel.exists())


class FixtureProcessProofTests(unittest.TestCase):
    """Exercise the exact process predicate with synthetic proc/systemctl facts.

    No access to live /proc or systemd; every process field, permission fault
    and unit state is a disposable fixture observation. The actual parser and
    relevance predicate, not a mocked process_hold result, are under test.
    """

    MANAGER = 41001
    CHILD = 41002
    APP = 41003
    UNKNOWN = 41004

    class ProofBackend(cleanup.Backend):
        live_apply = True

    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="generated-cleanup-fixture-process-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name) / "cache"
        self.root.mkdir()
        self.proc = self.root / "proc"
        self.proc.mkdir()
        self.worktree = self.root / "worktrees" / "fixture"
        self.target = self.worktree / "desktop" / "target"
        self.target.mkdir(parents=True)
        self.unrelated = self.root / "unrelated"
        self.unrelated.mkdir()
        self.uid = os.getuid()
        self.manager_unit = f"user@{self.uid}.service"
        self.manager_group = f"/user.slice/user-{self.uid}.slice/{self.manager_unit}"
        self.app_unit = "app-fixture.scope"
        self.app_group = self.manager_group + "/app.slice/" + self.app_unit
        self.scopes = {
            (False, self.manager_unit): {
                "Id": self.manager_unit, "ActiveState": "active",
                "ControlGroup": self.manager_group, "MainPID": str(self.MANAGER),
            },
            (True, self.app_unit): {
                "Id": self.app_unit, "ActiveState": "active", "ControlGroup": self.app_group,
            },
        }
        self.links = {}
        self.queries = []
        self.systemctl_hook = None
        self.systemctl_exit = 0
        self.systemctl_output = None

    def proof(self, pid, *, kind="user-unit", comm=None):
        if kind in ("manager", "manager-child"):
            group, unit = self.manager_group, self.manager_unit
            cgroup = group + "/init.scope"
            manager = self.MANAGER
            ppid = 1 if kind == "manager" else manager
            comm = comm or ("systemd" if kind == "manager" else "(sd-pam)")
        else:
            group, unit = self.app_group, self.app_unit
            cgroup = group
            manager = None
            ppid = 1
            comm = comm or "fixture-app"
        return {"pid": pid, "uid": self.uid, "ppid": ppid,
                "start_ticks": pid + 1000, "comm": comm, "cgroup": cgroup,
                "kind": kind, "unit": unit, "control_group": group,
                "manager_pid": manager}

    def observed(self, proof, *, cwd=None, exe=None, **changes):
        facts = {**proof, **changes}
        proc = self.proc / str(proof["pid"])
        proc.mkdir(exist_ok=True)
        # Linux stat fields: pid, parenthesized comm, state, ppid, fields
        # 5..21, then starttime (22). Nested parentheses in (sd-pam) are real.
        fields = [str(facts["pid"]), "(" + facts["comm"] + ")", "S",
                  str(facts["ppid"]), *(["0"] * 17), str(facts["start_ticks"]), "0"]
        (proc / "stat").write_text(" ".join(fields) + "\n")
        (proc / "comm").write_text(facts["comm"] + "\n")
        (proc / "cgroup").write_text("0::" + facts["cgroup"] + "\n")
        self.links[proc / "cwd"] = PermissionError("synthetic cwd denial") if cwd is None else cwd
        self.links[proc / "exe"] = PermissionError("synthetic exe denial") if exe is None else exe

    def run_unit(self, argv, cwd=None, allow_failure=False):
        self.assertIsNone(cwd)
        args = list(argv)
        user = "--user" in args
        unit = args[args.index("show") + 1]
        self.assertEqual(args, ["systemctl", *(["--user"] if user else []), "show", unit,
                               "--property=Id,ActiveState,ControlGroup" + ("" if user else ",MainPID")])
        self.assertIn((user, unit), self.scopes)
        self.queries.append((user, unit))
        facts = self.scopes[(user, unit)]
        body = self.systemctl_output
        if body is None:
            body = ("\n".join(f"{key}={value}" for key, value in facts.items()) + "\n").encode()
        if self.systemctl_hook is not None:
            self.systemctl_hook()
        if self.systemctl_exit and not allow_failure:
            # Match Backend.run's nonzero command contract; no real systemctl.
            raise cleanup.Hold("EXTERNAL_CHECK_FAILED")
        return subprocess.CompletedProcess(argv, self.systemctl_exit, stdout=body, stderr=b"")

    def scan(self, proofs, *, reviewed=None):
        backend = self.ProofBackend(root=self.root, fixture_process_proofs=proofs,
                                    fixture_proc_root=self.proc)
        original_iterdir = Path.iterdir

        def iterdir(path):
            # A bug ignoring the fixture root must fail, never read live proc.
            self.assertEqual(path, self.proc, "unexpected actual process directory")
            return original_iterdir(path)

        def readlink(path, *args, **kwargs):
            actual = Path(path)
            if kwargs.get("dir_fd") is not None:
                # Scoped fixture reads links using a pinned numeric-directory FD,
                # never /proc/self/fd or a path to real host process metadata.
                st = os.fstat(kwargs["dir_fd"])
                matches = [p for p in self.links if p.name == actual.name and
                           p.parent.exists() and cleanup.identity(p.parent.lstat()) == cleanup.identity(st)]
                self.assertEqual(len(matches), 1, "unexpected descriptor-relative process link")
                actual = matches[0]
            self.assertIn(actual, self.links, "unexpected actual process link")
            result = self.links[actual]
            if isinstance(result, BaseException):
                raise result
            return str(result)

        with mock.patch.object(Path, "iterdir", iterdir), \
                mock.patch.object(cleanup.os, "readlink", side_effect=readlink), \
                mock.patch.object(backend, "run", side_effect=self.run_unit), \
                mock.patch.object(subprocess, "run", side_effect=AssertionError("actual process command")):
            disposition = (backend.process_hold([self.worktree, self.target]) if reviewed is None
                           else reviewed(backend))
        return disposition, backend

    def scoped_review(self, proofs, operation="handback"):
        """Trusted synthetic facts come from a separately built record/PR, not the envelope."""
        proof = {"epoch": 1, "completed_at": 950, "pr_head": HEAD, "ref": "z-stack-evidence",
                 "pin": PIN, "path": "pr-42/handback.json", "sha256": PRODUCER}
        profile = self.target / "debug"
        profile.mkdir(exist_ok=True)
        record = {
            "id": "9" * 32, "worktree": "worktrees/fixture", "target": "worktrees/fixture/desktop/target",
            "manifest": "desktop/Cargo.toml", "manifest_sha256": "1" * 64,
            "toolchain_sha256": "2" * 64, "profile": "dev", "role": "build", "pr": PR,
            "baseline_group": None, "created_at": 800, "epoch": 1, "epoch_started_at": 800,
            "source": {"head": HEAD, "tree": TREE, "parents": [BASE], "reflog": [HEAD], "pin": "1.100.1"},
            "cache_identity": cleanup.identity(self.root.stat()),
            "worktree_identity": cleanup.identity(self.worktree.stat()),
            "parent_identity": cleanup.identity(self.target.parent.stat()), "hold": None,
            "lease": "active" if operation == "handback" else "handed-back",
            "seal": {"identity": cleanup.identity(self.target.stat()),
                     "profile_identity": cleanup.identity(profile.stat()), "marker_sha256": "3" * 64,
                     "rustc_info_sha256": "4" * 64, "metadata_sha256": "5" * 64,
                     "producer_sha256": PRODUCER, "epoch": 1, "sealed_at": 900},
            "handback": None if operation == "handback" else copy.deepcopy(proof),
        }
        state = {"record": record, "operation": operation,
                 "pr": {"number": PR, "head": {"sha": HEAD, "ref": "fixture"},
                        "state": "closed", "merged": True, "merge_commit_sha": MERGE},
                 "master": MASTER, "evidence_tip": EVIDENCE, "proof": proof,
                 "boot_id": "12345678-9abc-4def-8123-123456789abc", "pid_namespace": "pid:[12345]",
                 "wall": 1000, "boot": 100 * 10**9}

        def binding():
            return cleanup.process_review_binding(state["record"], state["operation"], state["pr"],
                state["master"], state["evidence_tip"], state["proof"], state["boot_id"], state["pid_namespace"])

        def clock():
            return state["wall"], state["boot"]

        envelope = {"schema": cleanup.PROCESS_REVIEW_SCHEMA, "nonce": "8" * 32,
                    "binding": binding(), "issued_at": 999, "expires_at": 1060,
                    "issued_boot_ns": 99 * 10**9, "expires_boot_ns": 160 * 10**9,
                    "processes": copy.deepcopy(proofs),
                    "reviewed_reasons": [{"pid": p["pid"], "reason": "independently reviewed fixture-only facts"}
                                         for p in proofs]}
        uses = cleanup.FixtureProcessReviewUses()

        def admit(backend, *, raw=None, approved=None):
            data = cleanup.canonical(envelope) if raw is None else raw
            return cleanup.open_fixture_process_review(backend, state["record"], data,
                digest(data) if approved is None else approved, binding, clock, uses)

        return state, envelope, binding, clock, uses, admit

    def test_scoped_process_review_handback_one_scan_then_nonce_consumed(self):
        app = self.proof(self.APP)
        self.observed(app, cwd=self.unrelated)
        state, env, _, _, uses, admit = self.scoped_review([app])

        def run(backend):
            attempt = admit(backend)
            result = attempt.scan()
            self.assertEqual(result["status"], "PROCESS_CLEAR_FIXTURE")
            self.assertEqual(result["remaining_scans"], 0)
            self.assertEqual(result["used_count"], 1)
            self.assertNotIn("used_pid_set_sha256", result)
            self.assertEqual(attempt.scan().get("reason"), "PROCESS_REVIEW_ATTEMPT_CLOSED")
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_ALREADY_CONSUMED"):
                admit(backend)
            # A completed handback changes the bound record; its exact former
            # proof cannot be admitted for an independently reviewed report.
            state["operation"] = "report"
            state["record"].update(lease="handed-back", handback=copy.deepcopy(state["proof"]))
            stale = {**env, "nonce": "a" * 32}
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_BINDING_MISMATCH"):
                admit(backend, raw=cleanup.canonical(stale))
            return result

        result, _ = self.scan([app], reviewed=run)
        self.assertEqual(uses.consumed[env["nonce"]], result["review_sha256"])
        self.assertGreater(len(self.queries), 0)

    def test_scoped_process_review_report_two_scans_not_two_attempts(self):
        app = self.proof(self.APP)
        self.observed(app)
        state, _, _, _, uses, admit = self.scoped_review([app], "report")

        def run(backend):
            attempt = admit(backend)
            self.assertEqual(attempt.scan()["remaining_scans"], 1)
            state["wall"] += 1
            state["boot"] += 10**9
            self.assertEqual(attempt.scan()["remaining_scans"], 0)
            self.assertEqual(attempt.scan().get("reason"), "PROCESS_REVIEW_ATTEMPT_CLOSED")
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_ALREADY_CONSUMED"):
                admit(backend)

        self.scan([app], reviewed=run)
        self.assertEqual(len(uses.consumed), 1)

    def test_scoped_process_review_bad_bytes_binding_and_proofs_never_scan(self):
        app = self.proof(self.APP)
        self.observed(app)
        _, env, _, _, uses, admit = self.scoped_review([app])
        approved = digest(cleanup.canonical(env))

        def run(backend):
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_DIGEST_MISMATCH"):
                admit(backend, raw=cleanup.canonical(env) + b" ", approved=approved)
            with self.assertRaisesRegex(cleanup.Hold, "DUPLICATE_JSON_KEY"):
                admit(backend, raw=b'{"nonce":"1","nonce":"2"}')
            for index, (field, altered) in enumerate((("id", "a" * 32), ("epoch", True), ("operation", "apply"),
                ("record_sha256", "a" * 64), ("target_commitment", "a" * 64), ("master", OTHER),
                ("pr_head", OTHER), ("evidence_tip", OTHER), ("evidence_pin", OTHER),
                ("receipt_sha256", "a" * 64), ("boot_id", "22345678-9abc-4def-8123-123456789abc"),
                ("pid_namespace", "pid:[54321]"), ("verifier_sha256", "a" * 64)), 1):
                with self.subTest(field=field):
                    bad = copy.deepcopy(env)
                    bad["nonce"] = f"{index:032x}"
                    bad["binding"][field] = altered
                    with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_.*MISMATCH|PROCESS_REVIEW_WRONG_LEASE"):
                        admit(backend, raw=cleanup.canonical(bad))
            bad = copy.deepcopy(env)
            bad["nonce"] = "b" * 32
            bad["processes"][0]["start_ticks"] += 1
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_PROOFS_MISMATCH"):
                admit(backend, raw=cleanup.canonical(bad))
            bad = copy.deepcopy(env)
            bad["nonce"] = "c" * 32
            bad["reviewed_reasons"] = []
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_MISSING_INDEPENDENT_REASON"):
                admit(backend, raw=cleanup.canonical(bad))

        self.scan([app], reviewed=run)
        self.assertFalse(self.queries)
        self.assertEqual(len(uses.consumed), 15)
        self.assertNotIn(env["nonce"], uses.consumed)  # digest mismatch / invalid JSON never admitted

    def test_scoped_process_review_pre_admission_expiry_revocation_and_production_denial(self):
        app = self.proof(self.APP)
        self.observed(app)
        state, env, _, _, uses, admit = self.scoped_review([app])
        # An explicitly injected prototype must never select a default backend,
        # even with perfectly valid, reviewed bytes and matching fake scope.
        with self.assertRaisesRegex(cleanup.Hold, "LIVE_PROCESS_REVIEW_DISABLED"):
            admit(cleanup.Backend(root=self.root))

        def run(backend):
            for index, altered in enumerate(({"issued_at": 1001}, {"expires_at": 1000}, {"expires_at": 1120},
                            {"issued_boot_ns": 101 * 10**9}, {"expires_boot_ns": 100 * 10**9},
                            {"expires_boot_ns": 220 * 10**9}), 1):
                with self.subTest(altered=altered):
                    bad = {**env, **altered, "nonce": f"{index:032x}"}
                    with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED"):
                        admit(backend, raw=cleanup.canonical(bad))
            state["pr"]["merged"] = False
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_PR_NOT_VERIFIED_MERGED"):
                admit(backend, raw=cleanup.canonical({**env, "nonce": "a" * 32}))
            state["pr"]["merged"] = True
            uses.revoke(env["nonce"])
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_REVOKED"):
                admit(backend)

        self.scan([app], reviewed=run)
        self.assertFalse(self.queries)
        self.assertEqual(len(uses.consumed), 7)
        self.assertNotIn(env["nonce"], uses.consumed)  # explicitly revoked before admission

    def test_scoped_process_review_changed_scope_clock_or_revocation_closes_report_attempt(self):
        app = self.proof(self.APP)
        self.observed(app)
        for change, reason in (("master", "PROCESS_REVIEW_BINDING_CHANGED"),
                               ("boot", "PROCESS_REVIEW_BINDING_CHANGED"),
                               ("record", "INVALID_HANDBACK"),
                               ("expiry", "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED"),
                               ("clock-back", "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED"),
                               ("revoked", "PROCESS_REVIEW_REVOKED")):
            with self.subTest(change=change):
                state, env, _, _, uses, admit = self.scoped_review([app], "report")

                def run(backend):
                    attempt = admit(backend)
                    self.assertEqual(attempt.scan()["status"], "PROCESS_CLEAR_FIXTURE")
                    before = list(self.queries)
                    if change == "master":
                        state["master"] = OTHER
                    elif change == "boot":
                        state["boot_id"] = "22345678-9abc-4def-8123-123456789abc"
                    elif change == "record":
                        state["record"]["epoch"] += 1
                    elif change == "expiry":
                        state["boot"] = env["expires_boot_ns"]
                    elif change == "clock-back":
                        state["wall"] -= 1  # still within TTL, but rollback disallowed
                    else:
                        uses.revoke(env["nonce"])
                    result = attempt.scan()
                    self.assertEqual((result.get("status"), result.get("reason")), ("HOLD", reason))
                    self.assertEqual(self.queries, before)
                    self.assertEqual(attempt.remaining, 0)
                    self.assertIn(env["nonce"], uses.consumed)

                self.scan([app], reviewed=run)

    def test_scoped_process_review_checks_after_scope_and_consumes_even_if_process_holds(self):
        app = self.proof(self.APP)
        for change, reason in (("unknown", "PROCESS_CHECK_UNAVAILABLE"),
                               ("reused-readable", "PROCESS_REVIEW_IDENTITY_CHANGED"),
                               ("changed-scope-readable", "PROCESS_CHECK_UNAVAILABLE"),
                               ("relevant-cwd", "RELEVANT_PROCESS_ACTIVE"),
                               ("relevant-exe", "RELEVANT_PROCESS_ACTIVE"),
                               ("missing-live", "PROCESS_CHECK_UNAVAILABLE"),
                               ("midscan-binding", "PROCESS_REVIEW_BINDING_CHANGED"),
                               ("midscan-revoked", "PROCESS_REVIEW_REVOKED"),
                               ("midscan-expiry", "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED")):
            with self.subTest(change=change):
                self.observed(app)
                state, env, _, _, uses, admit = self.scoped_review([app])
                if change == "unknown":
                    self.observed(self.proof(self.UNKNOWN))
                elif change == "reused-readable":
                    self.observed(app, cwd=self.unrelated, exe=self.unrelated / "helper",
                                  start_ticks=app["start_ticks"] + 1)
                elif change == "changed-scope-readable":
                    self.observed(app, cwd=self.unrelated, exe=self.unrelated / "helper")
                    self.scopes[(True, self.app_unit)]["ControlGroup"] += "/changed"
                elif change == "relevant-cwd":
                    self.observed(app, cwd=self.worktree)
                elif change == "relevant-exe":
                    self.observed(app, exe=self.target / "fixture-bin")
                elif change == "missing-live":
                    self.links[self.proc / str(self.APP) / "cwd"] = FileNotFoundError()
                elif change == "midscan-binding":
                    self.systemctl_hook = lambda: state.update(evidence_tip=OTHER)
                elif change == "midscan-revoked":
                    self.systemctl_hook = lambda: uses.revoke(env["nonce"])
                elif change == "midscan-expiry":
                    self.systemctl_hook = lambda: state.update(boot=env["expires_boot_ns"])

                def run(backend):
                    attempt = admit(backend)
                    result = attempt.scan()
                    self.assertEqual((result.get("status"), result.get("reason")), ("HOLD", reason))
                    self.assertIn(env["nonce"], uses.consumed)
                    self.assertEqual(attempt.remaining, 0)
                    self.assertEqual(attempt.scan().get("reason"), "PROCESS_REVIEW_ATTEMPT_CLOSED")

                self.scan([app], reviewed=run)
                self.systemctl_hook = None
                self.scopes[(True, self.app_unit)]["ControlGroup"] = self.app_group
                if change == "unknown":
                    (self.proc / str(self.UNKNOWN)).rename(self.root / "opaque-unreviewed-fixture")

    def test_scoped_process_review_even_exact_listed_build_process_stays_held(self):
        app = self.proof(self.APP, comm="cargo")
        self.observed(app, cwd=self.unrelated, exe=self.unrelated / "cargo")
        _, _, _, _, uses, admit = self.scoped_review([app])

        def run(backend):
            return admit(backend).scan()

        result, _ = self.scan([app], reviewed=run)
        self.assertEqual(result.get("reason"), "COMPETING_BUILD_OR_EDITOR")
        self.assertEqual(len(uses.consumed), 1)

    def test_scoped_process_review_never_reads_fixture_proc_aliases(self):
        app = self.proof(self.APP)
        proc = self.proc / str(self.APP)
        for alias in ("numeric-directory", "metadata-file"):
            with self.subTest(alias=alias):
                self.observed(app)
                _, env, _, _, uses, admit = self.scoped_review([app])
                if alias == "numeric-directory":
                    external = self.unrelated / "numeric-alias-fixture"
                    proc.rename(external)
                    proc.symlink_to(external, target_is_directory=True)
                else:
                    metadata = proc / "stat"
                    external = self.unrelated / "metadata-alias-fixture"
                    metadata.rename(external)
                    metadata.symlink_to(external)

                def run(backend):
                    result = admit(backend).scan()
                    self.assertEqual(result.get("status"), "HOLD", result)
                    self.assertIn(result.get("reason"), ("PROCESS_REVIEW_FIXTURE_PATH_UNAVAILABLE",
                                                         "PROCESS_CHECK_UNAVAILABLE"))
                    self.assertIn(env["nonce"], uses.consumed)
                    self.assertFalse(self.queries, "must not verify a scope using aliased metadata")

                self.scan([app], reviewed=run)
                # Only our isolated fixture is restored for the second distinct case.
                if alias == "numeric-directory":
                    proc.unlink()
                    external.rename(proc)
                else:
                    metadata.unlink()
                    external.rename(metadata)

    def test_scoped_process_review_last_unit_query_cannot_hide_new_relevant_path(self):
        app = self.proof(self.APP)
        self.observed(app)
        _, env, _, _, uses, admit = self.scoped_review([app])

        def change_on_late_query():
            if len(self.queries) >= 3:
                self.observed(app, cwd=self.worktree)

        self.systemctl_hook = change_on_late_query

        def run(backend):
            result = admit(backend).scan()
            self.assertEqual((result.get("status"), result.get("reason")), ("HOLD", "RELEVANT_PROCESS_ACTIVE"))
            self.assertIn(env["nonce"], uses.consumed)

        self.scan([app], reviewed=run)
        self.assertGreaterEqual(len(self.queries), 3)

    def test_scoped_process_review_exact_rejected_nonce_cannot_retry_restored_binding(self):
        app = self.proof(self.APP)
        self.observed(app)
        state, env, _, _, uses, admit = self.scoped_review([app])
        original = cleanup.canonical(env)
        approved = digest(original)

        def run(backend):
            state["master"] = OTHER
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_BINDING_MISMATCH"):
                admit(backend, raw=original, approved=approved)
            self.assertEqual(uses.consumed[env["nonce"]], approved)
            state["master"] = MASTER
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_ALREADY_CONSUMED"):
                admit(backend, raw=original, approved=approved)

        self.scan([app], reviewed=run)
        self.assertFalse(self.queries)

    def test_scoped_process_review_exact_nonce_burned_before_fixture_path_failure(self):
        app = self.proof(self.APP)
        self.observed(app)
        _, env, _, _, uses, admit = self.scoped_review([app])
        original = cleanup.canonical(env)
        approved = digest(original)
        hidden = self.root / "temporarily-missing-fixture-proc"

        def run(backend):
            self.proc.rename(hidden)
            try:
                with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_FIXTURE_PATH_UNAVAILABLE"):
                    admit(backend, raw=original, approved=approved)
                self.assertEqual(uses.consumed.get(env["nonce"]), approved)
            finally:
                hidden.rename(self.proc)
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_ALREADY_CONSUMED"):
                admit(backend, raw=original, approved=approved)

        self.scan([app], reviewed=run)
        self.assertFalse(self.queries)

    def test_scoped_process_review_bound_root_and_target_identity_must_match_at_each_scan(self):
        app = self.proof(self.APP)
        self.observed(app, cwd=self.worktree)
        _, env, _, _, uses, admit = self.scoped_review([app])
        other = self.root.parent / "other-cache-fixture"
        other_proc = other / "proc"
        other_proc.mkdir(parents=True)
        (other / "worktrees/fixture/desktop/target/debug").mkdir(parents=True)
        other_backend = self.ProofBackend(root=other, fixture_proc_root=other_proc,
                                          fixture_process_proofs=[app])
        with mock.patch.object(other_backend, "run", side_effect=AssertionError("must not scan alias")):
            with self.assertRaisesRegex(cleanup.Hold, "PROCESS_REVIEW_TARGET_IDENTITY_CHANGED"):
                admit(other_backend)
        self.assertIn(env["nonce"], uses.consumed)

        _, env, _, _, uses, admit = self.scoped_review([app])

        def run(backend):
            attempt = admit(backend)
            self.target.rename(self.target.with_name("target-original-fixture"))
            (self.target / "debug").mkdir(parents=True)
            result = attempt.scan()
            self.assertEqual((result.get("status"), result.get("reason")),
                             ("HOLD", "PROCESS_REVIEW_TARGET_IDENTITY_CHANGED"))
            self.assertIn(env["nonce"], uses.consumed)
            self.assertFalse(self.queries)

        self.scan([app], reviewed=run)

    def test_exact_inaccessible_manager_child_and_app_scope_are_fixture_only_proved(self):
        manager = self.proof(self.MANAGER, kind="manager")
        child = self.proof(self.CHILD, kind="manager-child")
        app = self.proof(self.APP)
        self.observed(manager, exe=self.unrelated / "systemd")
        self.observed(child)
        self.observed(app, cwd=self.unrelated)
        disposition, backend = self.scan([app, child, manager])
        self.assertIsNone(disposition)
        self.assertEqual(backend.fixture_process_proofs_used, {self.MANAGER, self.CHILD, self.APP})
        self.assertIn((False, self.manager_unit), self.queries)
        self.assertIn((True, self.app_unit), self.queries)
        self.assertRegex(backend.fixture_process_proofs_sha256, r"^[0-9a-f]{64}$")

    def test_unknown_and_reused_or_changed_process_identity_still_hold(self):
        app = self.proof(self.APP)
        self.observed(app)
        unknown = self.proof(self.UNKNOWN, comm="unknown-fixture")
        self.observed(unknown)
        disposition, _ = self.scan([app])
        self.assertEqual(disposition, "PROCESS_CHECK_UNAVAILABLE")
        # The unknown was not rendered benign by a nearby known app scope.
        (self.proc / str(self.UNKNOWN)).rename(self.root / "unlisted-process-fixture")
        for change in ({"start_ticks": app["start_ticks"] + 1},
                       {"cgroup": app["cgroup"] + "/changed.scope"},
                       {"ppid": app["ppid"] + 1},
                       {"comm": "different-fixture-app"}):
            with self.subTest(change=change):
                self.observed(app, **change)
                disposition, backend = self.scan([app])
                self.assertEqual(disposition, "PROCESS_CHECK_UNAVAILABLE")
                self.assertNotIn(self.APP, backend.fixture_process_proofs_used)

    def test_live_systemd_unit_proof_cannot_be_stale_or_unknown(self):
        manager = self.proof(self.MANAGER, kind="manager")
        self.observed(manager)
        original = dict(self.scopes[(False, self.manager_unit)])
        for changes in ({"ActiveState": "inactive"},
                        {"MainPID": str(self.MANAGER + 1)},
                        {"ControlGroup": self.manager_group + "/changed"},
                        {"Id": "unrelated.service"}):
            with self.subTest(changes=changes):
                self.scopes[(False, self.manager_unit)] = {**original, **changes}
                disposition, backend = self.scan([manager])
                self.assertEqual(disposition, "PROCESS_CHECK_UNAVAILABLE")
                self.assertNotIn(self.MANAGER, backend.fixture_process_proofs_used)
        self.scopes[(False, self.manager_unit)] = original
        self.systemctl_exit = 1
        self.assertEqual(self.scan([manager])[0], "PROCESS_CHECK_UNAVAILABLE")
        self.systemctl_exit = 0
        self.systemctl_output = b"unexpected systemd unit output\n"
        self.assertEqual(self.scan([manager])[0], "PROCESS_CHECK_UNAVAILABLE")
        self.systemctl_output = None
        # Even the initially exact PID may be reused during the live unit query.
        self.systemctl_hook = lambda: self.observed(manager, start_ticks=manager["start_ticks"] + 1)
        disposition, backend = self.scan([manager])
        self.assertEqual(disposition, "PROCESS_CHECK_UNAVAILABLE")
        self.assertNotIn(self.MANAGER, backend.fixture_process_proofs_used)

    def test_approved_process_still_holds_readable_relevant_cwd_or_executable(self):
        app = self.proof(self.APP)
        for cwd, exe in ((self.worktree, None), (None, self.target / "fixture-bin")):
            with self.subTest(cwd=cwd, exe=exe):
                self.observed(app, cwd=cwd, exe=exe)
                disposition, _ = self.scan([app])
                self.assertEqual(disposition, "RELEVANT_PROCESS_ACTIVE")
        # Also catch a relevant path that becomes readable during scope proof.
        self.observed(app)
        self.systemctl_hook = lambda: self.observed(app, cwd=self.worktree)
        disposition, backend = self.scan([app])
        self.assertEqual(disposition, "RELEVANT_PROCESS_ACTIVE")
        self.assertNotIn(self.APP, backend.fixture_process_proofs_used)

    def test_competing_build_editor_still_holds_even_with_exact_fixture_proof(self):
        for comm in ("cargo", "rustup", "rustc", "clippy-driver", "bdrpg-editor"):
            with self.subTest(comm=comm):
                app = self.proof(self.APP, comm=comm)
                self.observed(app, cwd=self.unrelated, exe=self.unrelated / comm)
                disposition, backend = self.scan([app])
                self.assertEqual(disposition, "COMPETING_BUILD_OR_EDITOR")
                self.assertNotIn(self.APP, backend.fixture_process_proofs_used)

    def test_fixture_proof_set_digest_is_bound_to_plan_and_persisted_attempt(self):
        case = ApplyTests("test_valid_exact_selected_profiles_and_full_target_apply_once")
        case.prepare()
        self.addCleanup(case.doCleanups)
        # Keep the earlier fake apply runner and fake external facts. Inject
        # the new proof manifest via the real backend constructor only; its
        # process_hold override deliberately claims no usage of this list.
        app = self.proof(self.APP)
        isolated_proc = case.fixture.root / "proc-fixture"
        isolated_proc.mkdir()
        def initialize(proofs):
            cleanup.Backend.__init__(case.fixture, root=case.fixture.root,
                                     fixture_process_proofs=proofs, fixture_proc_root=isolated_proc)
        initialize([app])
        first = case.case.assert_eligible(case.record_id)
        self.assertEqual(first["fixture_process_proofs_sha256"],
                         digest(json.dumps([app], sort_keys=True, separators=(",", ":")).encode()))
        changed = {**app, "start_ticks": app["start_ticks"] + 1}
        initialize([changed])
        second = case.case.assert_eligible(case.record_id)
        self.assertNotEqual(first["plan_sha256"], second["plan_sha256"])
        self.assertNotEqual(first["fixture_process_proofs_sha256"],
                            second["fixture_process_proofs_sha256"])
        unchanged = case.registry.read_bytes()
        rc, out, err = case.apply(sha=first["plan_sha256"])
        self.assertNotEqual(rc, 0, (out, err))
        self.assertIn("APPLY_PLAN_CHANGED_OR_NOT_EXECUTABLE", err + out)
        self.assertEqual(case.registry.read_bytes(), unchanged)
        self.assertFalse(case.fixture.cleanup_calls)
        case.plan = second
        case.fixture.prepare(case.record_id, case.path, "dev", second)
        rc, result = case.apply_body()
        self.assertEqual(rc, 0, result)
        observed = {"approved_sha256": second["fixture_process_proofs_sha256"],
                    "used_count": 0, "used_pid_set_sha256": digest(b"[]")}
        self.assertEqual(result["attempt"]["fixture_process_proof_use"], observed)
        self.assertEqual(case.attempt()["fixture_process_proof_use"], observed)
        # A mismatching persisted proof-set receipt must never be trusted or
        # cause another invocation. This is a wholly synthetic ledger edit.
        ledger = case.ledger()
        ledger["attempts"][case.record_id]["fixture_process_proof_use"]["approved_sha256"] = first["fixture_process_proofs_sha256"]
        case.registry.write_text(json.dumps(ledger, sort_keys=True) + "\n")
        calls = list(case.fixture.cleanup_calls)
        rc, out, err = case.case.invoke("report", "--id", case.record_id)
        self.assertNotEqual(rc, 0, (out, err))
        self.assertIn("INVALID_FIXTURE_PROCESS_PROOF_USE", err + out)
        self.assertEqual(case.fixture.cleanup_calls, calls)

    def test_production_backend_cannot_opt_into_fixture_proofs(self):
        app = self.proof(self.APP)
        self.observed(app)
        with self.assertRaises(cleanup.Hold):
            cleanup.Backend(root=self.root, fixture_process_proofs=[app],
                            fixture_proc_root=self.proc)


    def test_missing_links_require_stat_confirmed_zombie_not_live_or_opaque_task(self):
        app = self.proof(self.APP)
        self.observed(app)
        proc = self.proc / str(self.APP)
        self.links[proc / "cwd"] = FileNotFoundError("synthetic missing live cwd")
        self.links[proc / "exe"] = FileNotFoundError("synthetic missing live exe")
        # An unlisted task has no cgroup proof. The fallback may only read
        # stat for its state; do not require or inspect an unknown cgroup.
        (proc / "cgroup").rename(self.root / "unlisted-cgroup-fixture")
        disposition, _ = self.scan([])
        self.assertEqual(disposition, "PROCESS_CHECK_UNAVAILABLE")
        stat_path = proc / "stat"
        original = stat_path.read_text()
        self.assertIn(") S ", original)
        stat_path.write_text(original.replace(") S ", ") Z ", 1))
        disposition, backend = self.scan([])
        self.assertIsNone(disposition)
        self.assertFalse(backend.fixture_process_proofs_used)
        # Even exact approved identity cannot excuse a missing link in a
        # still-live task or a second link denied by permissions.
        self.observed(app)
        self.links[proc / "cwd"] = FileNotFoundError("synthetic missing live cwd")
        disposition, backend = self.scan([app])
        self.assertEqual(disposition, "PROCESS_CHECK_UNAVAILABLE")
        self.assertFalse(backend.fixture_process_proofs_used)
        self.assertFalse(self.queries)


class GuardedReviewTests(unittest.TestCase):
    """Actual CLI, private journal and reviewed reader, only synthetic transports."""

    class ReviewBackend(FakeBackend):
        def __init__(self, root, proc_fixture):
            super().__init__(root)
            self.proc_fixture = proc_fixture
            self.boot_id = "12345678-9abc-4def-8123-123456789abc"
            self.namespace = "pid:[12345]"
            self.boottime = 123 * 10**9
            self.scan_count = 0
            self.scan_hook = None
            self.proc = "PROCESS_CHECK_UNAVAILABLE"  # ordinary default remains HOLD

        def review_host(self):
            return {"boot_id": self.boot_id, "pid_namespace": self.namespace, "uid": os.getuid()}

        def review_clock(self):
            return self.clock, self.boottime

        def reviewed_process_scan(self, paths, proofs, check_live, final_context):
            self.scan_count += 1
            if self.scan_hook:
                self.scan_hook(self.scan_count)
            fixture = self.proc_fixture

            def readlink(name, *args, **kwargs):
                self_fd = kwargs.get("dir_fd")
                if self_fd is None:
                    raise AssertionError("unexpected actual path readlink")
                st = os.fstat(self_fd)
                matches = [p for p in fixture.links if p.name == name and p.parent.exists() and
                           cleanup.identity(p.parent.lstat()) == cleanup.identity(st)]
                fixture.assertEqual(len(matches), 1, "unexpected nonfixture process link")
                value = fixture.links[matches[0]]
                if isinstance(value, BaseException):
                    raise value
                return str(value)

            # Exercise the actual descriptor-relative LiveProcReader on a
            # deliberately synthetic numeric tree. No /proc or real systemctl.
            with cleanup.fixture_directory(fixture.root, "proc") as fd, \
                 mock.patch.object(cleanup.os, "readlink", side_effect=readlink), \
                 mock.patch.object(self, "run", side_effect=fixture.run_unit):
                return cleanup.reviewed_process_scan_with_reader(self, paths, proofs,
                    cleanup.LiveProcReader(fd), check_live, final_context)

    def setUp(self):
        self.case = RetirementTests("test_disabled_does_not_create_registry")
        self.case.setUp()
        self.addCleanup(self.case.doCleanups)
        self.procfx = FixtureProcessProofTests("test_exact_inaccessible_manager_child_and_app_scope_are_fixture_only_proved")
        self.procfx.setUp()
        self.addCleanup(self.procfx.doCleanups)
        self.backend = self.ReviewBackend(self.case.root, self.procfx)
        self.case.fixture = self.backend
        self.id = self.case.register(profile="dev")
        self.target = self.case.seal(self.id)
        rc, receipt, err = self.case.proposal(self.id)
        self.assertEqual(rc, 0, err)
        self.receipt = self.case.publish(receipt)
        self.context_receipt = (*self.receipt[:-2], "--receipt-sha256", self.receipt[-1])
        self.folder = self.case.root / cleanup.REGISTRY / "process-reviews"
        self.folder.mkdir(mode=0o700)
        self.app = self.procfx.proof(self.procfx.APP)
        self.procfx.observed(self.app)
        self.nonces = 0
        self.activation_tokens = {}

    def ledger(self):
        return json.loads((self.case.root / cleanup.REGISTRY / "registry.json").read_text())

    def make_proof(self, operation="handback", *, proofs=None, alter=None):
        self.nonces += 1
        nonce = f"{self.nonces:032x}"
        args = self.context_receipt if operation == "handback" else ()
        context = self.case.succeed("process-review-context", self.id, "--operation", operation, *args)
        proofs = [self.app] if proofs is None else proofs
        env = {"schema": cleanup.LIVE_PROCESS_REVIEW_SCHEMA, "nonce": nonce,
               "binding": context["binding"], "issued_at": context["wall_seconds"],
               "expires_at": context["wall_seconds"] + 60, "issued_boot_ns": context["boottime_ns"],
               "expires_boot_ns": context["boottime_ns"] + 60 * 10**9, "processes": copy.deepcopy(proofs),
               "reviewed_reasons": [{"pid": p["pid"], "reason": "independently reviewed synthetic unrelated helper"}
                                    for p in proofs]}
        if alter:
            alter(env)
        raw = cleanup.canonical(env) + b"\n"
        name = f"review-{nonce}.json"
        path = self.folder / name
        with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "wb") as stream:
            stream.write(raw)
        return nonce, path, digest(raw), args

    def authorize(self, spec, operation="handback", *, confirm=True, expected=True):
        _, path, sha, args = spec
        call = ("authorize-review", self.id, "--operation", operation, "--proof", path.name, "--sha256", sha, *args)
        if confirm:
            call += ("--confirm",)
        if expected:
            scans = self.backend.scan_count
            result = self.case.succeed(*call)
            self.assertEqual(result["stage"], "AUTHORIZED")
            token = result["activation_token"]
            self.assertTrue(cleanup.valid_hex(token, cleanup.HEX64))
            self.assertEqual(self.grant(spec)["activation_token_sha256"], digest(token.encode("ascii")))
            self.assertNotIn(token, json.dumps(self.ledger()))
            self.activation_tokens[sha] = token
            self.assertEqual(self.backend.scan_count, scans, "authorization never inspects process list")
            return result
        return self.case.reject(*call)

    def attempt(self, spec, operation="handback"):
        sha = spec[2]
        args = ("handback", self.id, *self.receipt) if operation == "handback" else ("report", "--id", self.id)
        with mock.patch.object(cleanup.sys, "stdin", io.StringIO(self.activation_tokens.get(sha, "f" * 64) + "\n")):
            return self.case.invoke(*args, "--process-review-sha256", sha, "--process-review-token-stdin")

    def grant(self, spec):
        return self.ledger()["process_reviews"][spec[0]]

    def pass_handback(self):
        spec = self.make_proof()
        self.authorize(spec)
        rc, out, err = self.attempt(spec)
        self.assertEqual(rc, 0, err)
        self.assertEqual(json.loads(out)["status"], "HANDED_BACK")
        self.assertEqual(self.grant(spec)["reason"], "HANDBACK_COMPLETED")
        return spec

    def assert_held(self, spec, reason, operation="handback"):
        rc, out, err = self.attempt(spec, operation)
        self.assertEqual(self.grant(spec)["stage"], "CONSUMED")
        self.assertNotEqual(rc, 0, (out, err))
        self.assertIn(reason, err)
        self.assertEqual(self.ledger()["records"][self.id]["lease"], "active")
        self.assertFalse(out.strip())

    def test_review_grants_exact_handback_then_different_report_two_scans_default_unchanged(self):
        _, err = self.case.reject("handback", self.id, *self.receipt)
        self.assertIn("PROCESS_CHECK_UNAVAILABLE", err)
        handback = self.pass_handback()
        self.assertEqual(self.backend.scan_count, 1)
        self.assertEqual(self.ledger()["version"], 3)
        rc, _, err = self.attempt(handback)
        self.assertNotEqual(rc, 0)
        self.assertIn("PROCESS_REVIEW_CONSUMED", err)
        self.assertEqual(self.case.row(self.id)["reason"], "PROCESS_CHECK_UNAVAILABLE")
        report = self.make_proof("report")
        self.authorize(report, "report")
        rc, out, err = self.attempt(report, "report")
        self.assertEqual(rc, 0, err)
        row = json.loads(out)["records"][0]
        self.assertEqual((row["status"], row["reason"]), ("ELIGIBLE", "VERIFIED_REVIEWED_REPORT_ONLY"))
        self.assertEqual(row["process_review_sha256"], report[2])
        self.assertEqual(self.backend.scan_count, 3)
        self.assertEqual(self.grant(report)["reason"], "REPORT_ELIGIBLE_ONLY")
        _, err = self.case.reject("apply", self.id, "--plan-sha256", row["plan_sha256"], "--confirm")
        self.assertIn("LIVE_APPLY_DISABLED", err)
        self.assertTrue(self.target.exists())

    def test_review_grant_consumed_before_missing_or_replaced_proof_and_never_replayed(self):
        for replaced in (False, True):
            with self.subTest(replaced=replaced):
                spec = self.make_proof()
                self.authorize(spec)
                path = spec[1]
                saved = path.with_suffix(".saved")
                path.rename(saved)
                if replaced:
                    raw = saved.read_bytes()
                    with os.fdopen(os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), "wb") as out:
                        out.write(raw)
                self.assert_held(spec, "PROCESS_REVIEW_FILE_CHANGED" if replaced else "CHECK_FAILED")
                if replaced:
                    path.unlink()
                saved.rename(path)
                rc, _, err = self.attempt(spec)
                self.assertNotEqual(rc, 0)
                self.assertIn("PROCESS_REVIEW_CONSUMED", err)
        self.assertEqual(self.backend.scan_count, 0)

    def test_review_grant_durable_burn_on_interruption_before_any_live_check(self):
        spec = self.make_proof()
        self.authorize(spec)

        class SimulatedCrash(BaseException):
            pass

        with mock.patch.object(cleanup, "private_review_file", side_effect=SimulatedCrash()):
            with self.assertRaises(SimulatedCrash):
                self.attempt(spec)
        self.assertEqual((self.grant(spec)["stage"], self.grant(spec)["reason"]), ("CONSUMED", "ATTEMPT_STARTED"))
        rc, _, err = self.attempt(spec)
        self.assertNotEqual(rc, 0)
        self.assertIn("PROCESS_REVIEW_CONSUMED", err)
        self.assertEqual(self.backend.scan_count, 0)

    def test_review_grant_private_file_and_confirmation_checks_no_grant_on_untrusted_bytes(self):
        spec = self.make_proof()
        _, path, sha, args = spec
        _, err = self.authorize(spec, confirm=False, expected=False)
        self.assertIn("PROCESS_REVIEW_CONFIRMATION_REQUIRED", err)
        raw = path.read_bytes()
        for bad in ("mode", "hardlink", "symlink", "digest", "traversal"):
            with self.subTest(bad=bad):
                name = path.name
                approved = sha
                if bad == "mode":
                    path.chmod(0o644)
                elif bad == "hardlink":
                    os.link(path, path.with_suffix(".link"))
                elif bad == "symlink":
                    path.rename(path.with_suffix(".real"))
                    path.symlink_to(path.with_suffix(".real"))
                elif bad == "digest":
                    approved = "a" * 64
                else:
                    name = "../" + name
                self.case.reject("authorize-review", self.id, "--operation", "handback", "--proof", name,
                                 "--sha256", approved, "--confirm", *args)
                self.assertNotIn("process_reviews", self.ledger())
                if bad == "mode":
                    path.chmod(0o600)
                elif bad == "hardlink":
                    path.with_suffix(".link").unlink()
                elif bad == "symlink":
                    path.unlink()
                    path.with_suffix(".real").rename(path)
        self.assertEqual(path.read_bytes(), raw)
        self.assertEqual(self.backend.scan_count, 0)

    def test_review_grant_revocation_and_wrong_operation_do_not_authorize_other_scope(self):
        spec = self.make_proof()
        self.authorize(spec)
        rc, _, err = self.attempt(spec, "report")
        self.assertNotEqual(rc, 0)
        self.assertIn("PROCESS_REVIEW_NOT_AUTHORIZED", err)
        self.assertEqual(self.grant(spec)["stage"], "AUTHORIZED")
        self.case.reject("report", "--id", "e" * 32, "--process-review-sha256", spec[2])
        self.case.reject("handback", self.id, *self.receipt, "--process-review-sha256", "a" * 64)
        self.assertEqual(self.grant(spec)["stage"], "AUTHORIZED")
        _, err = self.case.reject("report", "--process-review-sha256", spec[2])
        self.assertIn("PROCESS_REVIEW_EXACT_ID_AND_DIGEST_REQUIRED", err)
        self.case.reject("revoke-review", self.id, "--sha256", spec[2])
        self.case.succeed("revoke-review", self.id, "--sha256", spec[2], "--confirm")
        self.assertEqual(self.grant(spec)["stage"], "REVOKED")
        rc, _, err = self.attempt(spec)
        self.assertNotEqual(rc, 0)
        self.assertIn("PROCESS_REVIEW_REVOKED", err)
        self.assertEqual(self.backend.scan_count, 0)

    def test_review_grant_refused_authorization_nonce_burns_even_if_scope_restored(self):
        spec = self.make_proof()
        original = self.backend.review_host()
        self.backend.boot_id = "22345678-9abc-4def-8123-123456789abc"
        _, err = self.authorize(spec, expected=False)
        self.assertIn("PROCESS_REVIEW_BINDING_MISMATCH", err)
        self.assertEqual(self.grant(spec)["stage"], "REFUSED")
        self.backend.boot_id = original["boot_id"]
        _, err = self.authorize(spec, expected=False)
        self.assertIn("PROCESS_REVIEW_ALREADY_RECORDED", err)
        self.assertEqual(self.backend.scan_count, 0)

    def test_review_grant_live_changed_epoch_pr_evidence_boot_clock_consumed_before_scan(self):
        for bad, reason in (("master", "PROCESS_REVIEW_BINDING_MISMATCH"),
                            ("tip", "PROCESS_REVIEW_BINDING_MISMATCH"),
                            ("boot", "PROCESS_REVIEW_BINDING_MISMATCH"),
                            ("namespace", "PROCESS_REVIEW_BINDING_MISMATCH"),
                            ("expiry", "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED"),
                            ("pr", "PR_NOT_MERGED")):
            with self.subTest(bad=bad):
                spec = self.make_proof()
                self.authorize(spec)
                if bad == "master":
                    # Advance to a different valid master still containing merge.
                    self.backend.commits[OTHER] = {"tree": TREE, "parents": [MASTER]}
                    self.backend.refs["master"] = OTHER
                elif bad == "tip":
                    self.backend.commits[OTHER] = {"tree": TREE, "parents": [EVIDENCE]}
                    self.backend.refs["z-stack-evidence"] = OTHER
                elif bad == "boot":
                    self.backend.boot_id = "22345678-9abc-4def-8123-123456789abc"
                elif bad == "namespace":
                    self.backend.namespace = "pid:[54321]"
                elif bad == "expiry":
                    self.backend.boottime += 61 * 10**9
                else:
                    self.backend.pull.update(state="open", merged=False)
                self.assert_held(spec, reason)
                self.backend.refs.update(master=MASTER, **{"z-stack-evidence": EVIDENCE})
                self.backend.boot_id = "12345678-9abc-4def-8123-123456789abc"
                self.backend.namespace = "pid:[12345]"
                self.backend.pull.update(state="closed", merged=True)
        # Epoch change is a valid normal claim even while an unused old grant exists.
        spec = self.make_proof()
        self.authorize(spec)
        self.case.succeed("claim", self.id)
        self.assert_held(spec, "PROCESS_REVIEW_RECORD_CHANGED")
        self.assertEqual(self.backend.scan_count, 0)

    def test_review_grant_scanner_relevant_reused_changed_unknown_and_compiler_hold(self):
        for bad, reason in (("cwd", "RELEVANT_PROCESS_ACTIVE"), ("exe", "RELEVANT_PROCESS_ACTIVE"),
                            ("reuse", "PROCESS_REVIEW_IDENTITY_CHANGED"), ("scope", "PROCESS_CHECK_UNAVAILABLE"),
                            ("mid-reuse", "PROCESS_REVIEW_IDENTITY_CHANGED"),
                            ("unknown", "PROCESS_CHECK_UNAVAILABLE"), ("cargo", "COMPETING_BUILD_OR_EDITOR")):
            with self.subTest(bad=bad):
                self.procfx.observed(self.app)
                spec = self.make_proof()
                self.authorize(spec)
                if bad == "cwd":
                    self.procfx.observed(self.app, cwd=self.target)
                elif bad == "exe":
                    self.procfx.observed(self.app, exe=self.target / "debug/fixture-bin")
                elif bad == "reuse":
                    self.procfx.observed(self.app, cwd=self.procfx.unrelated, exe=self.procfx.unrelated / "app",
                                         start_ticks=self.app["start_ticks"] + 1)
                elif bad == "scope":
                    self.procfx.scopes[(True, self.procfx.app_unit)]["ControlGroup"] += "/changed"
                elif bad == "mid-reuse":
                    self.procfx.systemctl_hook = lambda: self.procfx.observed(self.app,
                        start_ticks=self.app["start_ticks"] + 1)
                else:
                    unknown = self.procfx.proof(self.procfx.UNKNOWN, comm="cargo" if bad == "cargo" else "unreviewed")
                    self.procfx.observed(unknown)
                self.assert_held(spec, reason)
                self.procfx.systemctl_hook = None
                self.procfx.scopes[(True, self.procfx.app_unit)]["ControlGroup"] = self.procfx.app_group
                if bad in ("unknown", "cargo"):
                    (self.procfx.proc / str(self.procfx.UNKNOWN)).rename(self.procfx.root / ("retired-" + bad))

    def test_review_grant_report_late_second_scan_hold_has_no_plan(self):
        self.pass_handback()
        spec = self.make_proof("report")
        self.authorize(spec, "report")
        self.backend.scan_hook = lambda count: self.procfx.observed(self.app, cwd=self.target) if count == 3 else None
        rc, out, err = self.attempt(spec, "report")
        self.assertEqual(rc, 0, err)
        row = json.loads(out)["records"][0]
        self.assertEqual((row["status"], row["reason"]), ("HOLD", "RELEVANT_PROCESS_ACTIVE"))
        self.assertFalse(any(k in row for k in ("plan_sha256", "dry_run_argv", "proposed_clean_argv")))
        self.assertEqual(self.backend.scan_count, 3)
        self.assertEqual(self.grant(spec)["stage"], "CONSUMED")
        self.assertEqual(self.grant(spec)["reason"], "RELEVANT_PROCESS_ACTIVE")

    def test_review_grant_descriptor_reader_new_opaque_deleted_path_and_exact_manager_helpers(self):
        spec = self.make_proof()
        self.authorize(spec)
        initial_queries = len(self.procfx.queries)

        def late_unknown():
            if len(self.procfx.queries) >= initial_queries + 3:
                self.procfx.observed(self.procfx.proof(self.procfx.UNKNOWN))

        self.procfx.systemctl_hook = late_unknown
        self.assert_held(spec, "PROCESS_CHECK_UNAVAILABLE")
        self.procfx.systemctl_hook = None
        (self.procfx.proc / str(self.procfx.UNKNOWN)).rename(self.procfx.root / "late-unknown-fixture")
        spec = self.make_proof()
        self.authorize(spec)
        self.procfx.observed(self.app, cwd=Path(str(self.target) + " (deleted)"))
        self.assert_held(spec, "RELEVANT_PROCESS_ACTIVE")
        # Exact independent manager/child plus known app opaque identities all
        # take the same live-reader code path, against synthetic descriptors.
        manager = self.procfx.proof(self.procfx.MANAGER, kind="manager")
        child = self.procfx.proof(self.procfx.CHILD, kind="manager-child")
        self.procfx.observed(manager, exe=self.procfx.unrelated / "systemd")
        self.procfx.observed(child)
        self.procfx.observed(self.app, cwd=self.procfx.unrelated)
        spec = self.make_proof(proofs=[manager, child, self.app])
        self.authorize(spec)
        rc, out, err = self.attempt(spec)
        self.assertEqual(rc, 0, err)
        self.assertEqual(json.loads(out)["reviewed_process_count"], 3)

    def test_review_grant_proof_and_live_ref_change_during_scope_fail_closed(self):
        for change, reason in (("file", "PROCESS_REVIEW_FILE_CHANGED"),
                               ("ref", "PROCESS_REVIEW_BINDING_MISMATCH")):
            with self.subTest(change=change):
                spec = self.make_proof()
                self.authorize(spec)
                if change == "file":
                    # After the actual scoped reader has started, modify the
                    # synthetic approved file in place (not any real receipt).
                    self.procfx.systemctl_hook = lambda: spec[1].write_bytes(b"changed fixture proof")
                else:
                    self.backend.commits[OTHER] = {"tree": TREE, "parents": [EVIDENCE]}
                    self.procfx.systemctl_hook = lambda: self.backend.refs.update({"z-stack-evidence": OTHER})
                self.assert_held(spec, reason)
                self.procfx.systemctl_hook = None
                self.backend.refs["z-stack-evidence"] = EVIDENCE

    def test_review_grant_late_remote_context_cannot_hide_relevant_process(self):
        # Independently derived late-arrival witness: the same reviewed app
        # becomes relevant during an ordinary post-predicate ref check, not
        # during a unit query. Both handback and report must still see it.
        for operation in ("handback", "report"):
            with self.subTest(operation=operation):
                if operation == "report":
                    self.procfx.observed(self.app)
                    self.pass_handback()
                spec = self.make_proof(operation)
                self.authorize(spec, operation)
                pending = []
                injected = []
                target_scan = self.backend.scan_count + (1 if operation == "handback" else 2)
                predicate = self.backend._reviewed_process_hold
                ref = self.backend.ref

                def after_predicate(*args, **kwargs):
                    result = predicate(*args, **kwargs)
                    if self.backend.scan_count == target_scan:
                        pending.append(True)
                    return result

                def late_ref(*args, **kwargs):
                    if pending and not injected:
                        injected.append(True)
                        self.procfx.observed(self.app, cwd=self.target)
                    return ref(*args, **kwargs)

                with mock.patch.object(self.backend, "_reviewed_process_hold", side_effect=after_predicate), \
                     mock.patch.object(self.backend, "ref", side_effect=late_ref):
                    if operation == "handback":
                        self.assert_held(spec, "RELEVANT_PROCESS_ACTIVE")
                    else:
                        rc, out, err = self.attempt(spec, operation)
                        self.assertEqual(rc, 0, err)
                        row = json.loads(out)["records"][0]
                        self.assertEqual((row["status"], row["reason"]),
                                         ("HOLD", "RELEVANT_PROCESS_ACTIVE"))
                        self.assertFalse(any(k in row for k in ("plan_sha256", "dry_run_argv", "proposed_clean_argv")))
                        self.assertEqual(self.grant(spec)["reason"], "RELEVANT_PROCESS_ACTIVE")
                self.assertEqual(injected, [True])
                self.assertEqual(self.grant(spec)["stage"], "CONSUMED")

    def test_review_grant_final_paths_after_all_remote_space_queries(self):
        for operation in ("handback", "report"):
            with self.subTest(operation=operation):
                spec = self.make_proof(operation)
                self.authorize(spec, operation)
                final_pass = []
                final_scan = self.backend.scan_count + (1 if operation == "handback" else 2)
                final_paths = cleanup.final_reviewed_paths
                ref, source, space = self.backend.ref, self.backend.source, self.backend.free_space

                def mark_final(*args, **kwargs):
                    result = final_paths(*args, **kwargs)
                    if self.backend.scan_count == final_scan:
                        final_pass.append(True)
                    return result

                def guard(call):
                    def checked(*args, **kwargs):
                        self.assertFalse(final_pass, "slow context query after final process paths")
                        return call(*args, **kwargs)
                    return checked

                with mock.patch.object(cleanup, "final_reviewed_paths", side_effect=mark_final), \
                     mock.patch.object(self.backend, "ref", side_effect=guard(ref)), \
                     mock.patch.object(self.backend, "source", side_effect=guard(source)), \
                     mock.patch.object(self.backend, "free_space", side_effect=guard(space)):
                    rc, out, err = self.attempt(spec, operation)
                self.assertEqual(rc, 0, err)
                result = json.loads(out)
                self.assertEqual(result["status"], "HANDED_BACK" if operation == "handback" else "OK")
                if operation == "report":
                    self.assertEqual(result["records"][0]["status"], "ELIGIBLE")
                self.assertEqual(final_pass, [True])

    def test_review_grant_failed_authorize_save_never_releases_activation_token(self):
        spec = self.make_proof()
        fsync = os.fsync
        calls = []

        def fail_final_sync(fd):
            calls.append(True)
            if len(calls) == 4:
                raise OSError("synthetic final directory fsync failure")
            return fsync(fd)

        with mock.patch.object(cleanup.os, "fsync", side_effect=fail_final_sync):
            out, err = self.authorize(spec, expected=False)
        self.assertIn("CHECK_FAILED", err)
        self.assertFalse(out.strip(), "failure must not emit private activation capability")
        self.assertEqual(len(calls), 4)
        # Rename preceded the failed fsync, so authorization may be visible;
        # the proof digest is known, but the unavailable capability is not.
        self.assertEqual(self.grant(spec)["stage"], "AUTHORIZED")
        self.assertNotIn("activation_token", self.grant(spec))
        self.assertNotIn(spec[2], self.activation_tokens)
        rc, _, err = self.attempt(spec)
        self.assertNotEqual(rc, 0)
        self.assertIn("PROCESS_REVIEW_ACTIVATION_TOKEN_INVALID", err)
        _, err = self.case.reject("handback", self.id, *self.receipt, "--process-review-sha256", spec[2])
        self.assertIn("PROCESS_REVIEW_ACTIVATION_TOKEN_REQUIRED", err)
        self.assertEqual(self.ledger()["records"][self.id]["lease"], "active")
        self.assertEqual(self.backend.scan_count, 0)
        # A separate approved operation requires a fresh nonce/digest after
        # explicit revocation, not reuse of the uncertain old authorization.
        self.case.succeed("revoke-review", self.id, "--sha256", spec[2], "--confirm")
        fresh = self.make_proof()
        self.authorize(fresh)
        rc, out, err = self.attempt(fresh)
        self.assertEqual(rc, 0, err)
        self.assertEqual(json.loads(out)["status"], "HANDED_BACK")

    def test_review_grant_uncertain_terminal_save_burned_never_retried(self):
        spec = self.make_proof()
        self.authorize(spec)
        fsync = os.fsync
        calls = []
        def fail_final_sync(fd):
            calls.append(True)
            if len(calls) == 4:
                raise OSError("synthetic terminal directory fsync failure")
            return fsync(fd)
        with mock.patch.object(cleanup.os, "fsync", side_effect=fail_final_sync):
            rc, out, err = self.attempt(spec)
        self.assertNotEqual(rc, 0)
        self.assertFalse(out.strip())
        self.assertIn("CHECK_FAILED", err)
        self.assertEqual(len(calls), 4)
        self.assertEqual(self.grant(spec)["stage"], "CONSUMED")
        # Journal rename happened; HOLD does NOT promise the lease is active.
        self.assertEqual(self.ledger()["records"][self.id]["lease"], "handed-back")
        self.assertEqual(self.backend.scan_count, 1)
        rc, _, err = self.attempt(spec)
        self.assertNotEqual(rc, 0)
        self.assertIn("PROCESS_REVIEW_CONSUMED", err)
        self.assertEqual(self.backend.scan_count, 1)

    def test_review_grant_counts_distinct_opaque_identities_across_report_scans(self):
        self.pass_handback()
        second = self.procfx.proof(self.procfx.UNKNOWN)
        self.procfx.observed(second, cwd=self.procfx.unrelated,
                             exe=self.procfx.unrelated / "helper")
        spec = self.make_proof("report", proofs=[self.app, second])
        self.authorize(spec, "report")
        first_scan = self.backend.scan_count + 1
        def alternating(count):
            if count == first_scan:
                self.procfx.observed(self.app)
                self.procfx.observed(second, cwd=self.procfx.unrelated,
                                     exe=self.procfx.unrelated / "helper")
            else:
                self.procfx.observed(second)
                self.procfx.observed(self.app, cwd=self.procfx.unrelated,
                                     exe=self.procfx.unrelated / "helper")
        self.backend.scan_hook = alternating
        rc, out, err = self.attempt(spec, "report")
        self.assertEqual(rc, 0, err)
        row = json.loads(out)["records"][0]
        self.assertEqual(row["status"], "ELIGIBLE")
        self.assertEqual(row["reviewed_process_count"], 2)
        self.assertFalse(any(k in row for k in ("processes", "reviewed_reasons", "activation_token")))

    def test_review_grant_visible_proc_mount_parser_refuses_restricted_or_ambiguous(self):
        standard = "25 1 0:42 / /proc rw,nosuid,nodev,noexec - proc proc rw\n"
        allowed = (standard, standard.replace("proc rw", "proc rw,hidepid=0"),
                   standard.replace("proc rw", "proc rw,hidepid=off"))
        for value in allowed:
            cleanup.verify_visible_proc_mount(value, "0:42")
        rejected = (standard.replace("proc rw", "proc rw,hidepid=2"),
                    standard.replace("proc rw", "proc rw,hidepid=ptraceable"),
                    standard.replace("proc rw", "proc rw,subset=pid"),
                    standard.replace("0:42", "0:43"), standard.replace("/ /proc", "/sub /proc"),
                    standard.replace("- proc proc", "- tmpfs tmpfs"),
                    standard + standard, standard.replace("/proc", "/other"), "malformed")
        for value in rejected:
            with self.subTest(value=value):
                with self.assertRaisesRegex(cleanup.Hold, "PROCESS_CHECK_UNAVAILABLE"):
                    cleanup.verify_visible_proc_mount(value, "0:42")

    def test_review_grant_overlapping_authorization_and_other_active_lease_hold(self):
        first = self.make_proof()
        self.authorize(first)
        rejected = self.make_proof()
        _, err = self.authorize(rejected, expected=False)
        self.assertIn("OVERLAPPING_PROCESS_REVIEW_GRANTS", err)
        self.assertEqual(self.grant(rejected)["stage"], "REFUSED")
        self.case.succeed("revoke-review", self.id, "--sha256", first[2], "--confirm")
        _, err = self.authorize(rejected, expected=False)
        self.assertIn("PROCESS_REVIEW_ALREADY_RECORDED", err)
        blocked = self.make_proof()
        wt = "worktrees/second-fixture"
        self.case.make_source(wt)
        self.case.register(wt=wt, target=wt + "/desktop/target", profile="dev")
        _, err = self.authorize(blocked, expected=False)
        self.assertIn("OTHER_ACTIVE_LEASE", err)
        self.assertEqual(self.grant(blocked)["stage"], "REFUSED")
        self.assertEqual(self.backend.scan_count, 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
