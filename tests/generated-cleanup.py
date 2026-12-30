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

    def register(self, *, wt=None, target=None, role="build", profile="all", group=None):
        args = ["register", "--worktree", wt or self.wt,
                "--target", target or self.target, "--manifest", "desktop/Cargo.toml",
                "--profile", profile, "--role", role, "--pr", str(PR)]
        if group:
            args += ["--baseline-group", group]
        record = self.succeed(*args)
        self.assertIsInstance(record, dict)
        self.assertIsInstance(record.get("id"), str)
        self.assertTrue(record["id"])
        self.registrations[record["id"]] = record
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
        return f"pr-42/artifacts/producer-{record_id}.json"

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
        path = path or self.repo_path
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

    def handback(self, record_id, *, path=None):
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
        result = self.succeed("handback", record_id, *self.publish(receipt, path=path))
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
            self.assertNotEqual(run("apply").returncode, 0)
            self.assertNotEqual(run("report", "--apply").returncode, 0)
            self.assertNotEqual(run("report", "--root", str(home)).returncode, 0)
            self.assertFalse(sentinel.exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
