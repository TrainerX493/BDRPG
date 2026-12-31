#!/usr/bin/env python3
"""Explicit local execution witness; only a fresh agent-owned synthetic target.

The retirement registry and GitHub facts here are synthetic. The Git tree,
normal pinned Cargo builds (which create the marker), guarded dry-run/apply,
filesystem identities, output files and actual free-space readings are real.
Never point this harness at an existing target. Its scratch is kept for review.
"""
from __future__ import annotations

from contextlib import nullcontext
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import re
import selectors
import stat
import subprocess
import sys
import tempfile
import time

TOOL = Path(__file__).resolve().parents[1] / "tools/generated-cleanup.py"
SPEC = importlib.util.spec_from_file_location("generated_cleanup", TOOL)
cleanup = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = cleanup
SPEC.loader.exec_module(cleanup)

PR = 42  # Synthetic fixture PR identity, never queried on GitHub.
PROFILE = "dev"
PIN = "1.100.1"


def need(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def json_bytes(data):
    return (json.dumps(data, sort_keys=True, indent=2) + "\n").encode()


def file_hashes(directory):
    files = {}
    for p in sorted(directory.rglob("*")):
        need(not p.is_symlink(), "unexpected symlink in synthetic release")
        if p.is_file():
            files[str(p.relative_to(directory))] = sha(p.read_bytes())
        else:
            need(p.is_dir(), "unexpected special file in synthetic release")
    return files


def fixture_git_env():
    env = dict(os.environ, GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL="/dev/null",
               GIT_TERMINAL_PROMPT="0", GIT_NO_REPLACE_OBJECTS="1")
    for key in ("GIT_CONFIG_COUNT", "GIT_CONFIG_PARAMETERS", "GIT_DIR",
                "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR",
                "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"):
        env.pop(key, None)
    return env


def git(worktree, *args, data=None):
    return subprocess.check_output(
        ["git", "-c", "core.hooksPath=/dev/null", "-C", str(worktree), *args],
        input=data, env=fixture_git_env(), stderr=subprocess.STDOUT, timeout=20,
    )


class SyntheticBackend(cleanup.Backend):
    """Use real local Git, source metadata, space and process checks.

    Only GH state and raw evidence transport are replaced by local fixture refs
    and commit bytes. The real runner has a hard two-call limit (dry-run,
    normal apply) so even a faulty retry cannot launch a third clean.
    """
    live_apply = True

    def __init__(self, root, toolchain_root, worktree, proofs, *, managed=False):
        super().__init__(root=root, fixture_toolchain_root=toolchain_root,
                         fixture_process_proofs=proofs)
        self.live_apply = True
        self.managed = managed
        need(not managed or proofs is None, "managed witness must use ordinary process visibility")
        self.worktree = worktree
        self.source_head = None
        self.evidence_pin = None
        self.executions = []

    def pr(self, number):
        need(number == PR and self.source_head, "synthetic PR identity unavailable")
        return {
            "number": PR, "state": "closed", "merged": True,
            "merge_commit_sha": self.source_head,
            "head": {"sha": self.source_head, "ref": "fixture-source",
                     "repo": {"full_name": cleanup.REPO, "fork": False}},
            "base": {"sha": self.source_head, "ref": "master",
                     "repo": {"full_name": cleanup.REPO, "fork": False}},
        }

    def ref(self, branch):
        if branch == "master" and self.source_head:
            return self.source_head
        if branch == "z-stack-evidence" and self.evidence_pin:
            return self.evidence_pin
        raise cleanup.Hold("SYNTHETIC_REF_UNAVAILABLE")

    def api(self, endpoint, raw=False):
        m = re.fullmatch(r"contents/(pr-42/(?:producer|build-receipt|handback)\.json)\?ref=([0-9a-f]{40})",
                         endpoint)
        need(raw and m and m[2] == self.evidence_pin,
             "unexpected synthetic GitHub request; no network allowed")
        return git(self.worktree, "show", m[2] + ":" + m[1])

    def run_cleanup(self, argv, cwd, log):
        # Independent safety boundary for the real witness. Do not trust the
        # candidate tool to produce a safe command merely because it is being
        # tested. Only this one new dev target, never a production path.
        need(len(self.executions) < 2, "unexpected additional cleanup command")
        desktop = self.worktree / "desktop"
        target = desktop / "target"
        need(target.resolve(strict=True) == target and self.root in target.parents,
             "synthetic target moved or aliased")
        real_cache = self.fixture_toolchain_root
        expected = [
            "systemd-run", "--user", "--scope", "-p", "MemoryMax=6G",
            "-p", "MemorySwapMax=0", "--", "env",
            "-u", "CARGO_TARGET_DIR", "-u", "CARGO_BUILD_TARGET_DIR",
            "-u", "CARGO_BUILD_BUILD_DIR", "-u", "CARGO_BUILD_TARGET",
            f"CARGO_HOME={real_cache / 'cargo'}", f"RUSTUP_HOME={real_cache / 'rustup'}",
            "CARGO_BUILD_JOBS=4", "CARGO_NET_OFFLINE=true",
            str(real_cache / "cargo/bin/rustup"), "run", PIN, "cargo", "clean",
            "--verbose", "--locked", "--offline", "--manifest-path",
            str(desktop / "Cargo.toml"), "--target-dir", str(target), "--profile", "dev",
        ]
        if not self.executions:
            expected.append("--dry-run")
        need(list(argv) == expected and Path(cwd) == desktop,
             "unexpected synthetic cleanup argv or cwd")
        if self.managed:
            need(self._manager_slot_fd is not None and
                 cleanup.identity(os.fstat(self._manager_slot_fd)) ==
                 cleanup.identity((self.root / cleanup.REGISTRY / "manager-slot").stat()),
                 "ordinary managed runner did not inherit its slot")
        self.executions.append(list(argv))
        return super().run_cleanup(argv, cwd, log)


def invoke(backend, *args):
    out, err = io.StringIO(), io.StringIO()
    rc = cleanup.main(list(map(str, args)), backend=backend, stdout=out, stderr=err)
    need(rc == 0, f"fixture command failed: {args[0]}: {err.getvalue()} {out.getvalue()}")
    return json.loads(out.getvalue())


def build(backend, scratch, worktree, real_cache, target, name, options):
    scan = backend.manager_process_hold if backend.managed else backend.process_hold
    reason = scan([worktree, target])
    need(reason is None, "process guard: " + str(reason))
    space = backend.free_space()
    need(space.get("conservative_available_bytes") is not None and
         space["conservative_available_bytes"] >= cleanup.FLOOR + 128 * 1024**2,
         "insufficient guarded fixture budget")
    argv = [
        "systemd-run", "--user", "--scope", "-p", "MemoryMax=6G",
        "-p", "MemorySwapMax=0", "--", "env",
        "-u", "CARGO_TARGET_DIR", "-u", "CARGO_BUILD_TARGET_DIR",
        "-u", "CARGO_BUILD_BUILD_DIR", "-u", "CARGO_BUILD_TARGET",
        f"CARGO_HOME={real_cache / 'cargo'}", f"RUSTUP_HOME={real_cache / 'rustup'}",
        "CARGO_BUILD_JOBS=4", "CARGO_NET_OFFLINE=true", "CARGO_TERM_COLOR=never",
        "CARGO_TERM_PROGRESS_WHEN=never", "LC_ALL=C",
        str(real_cache / "cargo/bin/rustup"), "run", PIN, "cargo", *options,
    ]
    log = scratch / f"{name}.log"
    started = time.time()
    slot = (cleanup.manager_slot(backend) if backend.managed and name != "lock"
            else nullcontext((None, None)))
    with slot as (guard, fd), log.open("xb") as handle:
        os.chmod(log, 0o600)
        env = {key: os.environ[key] for key in ("HOME", "USER", "LOGNAME",
               "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS") if key in os.environ}
        env.update(PATH="/usr/bin:/bin", LC_ALL="C", LANG="C",
                   CARGO_TERM_COLOR="never", CARGO_TERM_PROGRESS_WHEN="never")
        if guard is not None:
            guard()
        result = subprocess.run(argv, cwd=worktree / "desktop", env=env,
                                stdin=subprocess.DEVNULL, stdout=handle,
                                stderr=subprocess.STDOUT, check=False, timeout=120,
                                pass_fds=() if fd is None else (fd,))
    receipt = {"command": argv, "exit": result.returncode,
               "log_sha256": sha(log.read_bytes()), "started_at": started,
               "finished_at": time.time(), "free_before": space,
               "free_after": backend.free_space()}
    (scratch / f"{name}.json").write_bytes(json_bytes(receipt))
    need(result.returncode == 0, f"actual guarded {name} failed; fixture preserved")
    need(receipt["free_after"].get("conservative_available_bytes") is not None
         and receipt["free_after"]["conservative_available_bytes"] >= cleanup.FLOOR,
         "fixture space guard after command")
    return receipt


def verify_managed_scope_slot(backend, scratch, worktree):
    """Harmless normal systemd scope: retain the slot after wrapper FD closes."""
    proc = None
    script = ("import os,sys; s=os.fstat(int(sys.argv[1])); "
              "assert (s.st_dev,s.st_ino)==tuple(map(int,sys.argv[2:])); "
              "print('scope-slot-ready',flush=True); sys.stdin.read()")
    try:
        with (scratch / "scope-slot.log").open("xb") as log:
            os.fchmod(log.fileno(), 0o600)
            with cleanup.manager_slot(backend) as (guard, fd):
                guard()
                identity = cleanup.identity(os.fstat(fd))
                env = {k: os.environ[k] for k in ("HOME", "USER", "LOGNAME",
                       "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS") if k in os.environ}
                env.update(PATH="/usr/bin:/bin", LC_ALL="C", LANG="C")
                proc = subprocess.Popen(
                    ["systemd-run", "--user", "--scope", "-p", "MemoryMax=6G",
                     "-p", "MemorySwapMax=0", "--", sys.executable, "-IB", "-c", script,
                     str(fd), *map(str, identity)], cwd=worktree, env=env, pass_fds=(fd,),
                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log)
                with selectors.DefaultSelector() as selector:
                    selector.register(proc.stdout, selectors.EVENT_READ)
                    need(selector.select(10) and proc.stdout.readline() == b"scope-slot-ready\n",
                         "actual scope did not retain the exact inherited slot")
            # Close the wrapper's descriptor while the guarded child is still
            # waiting. Its own retained lock must prohibit another launch.
            try:
                with cleanup.manager_slot(backend):
                    raise RuntimeError("running guarded scope lost its slot")
            except cleanup.Hold as error:
                need(str(error) == "MANAGER_SLOT_BUSY", "unexpected scope guard failure")
            proc.communicate(timeout=10)
            need(proc.returncode == 0, "harmless guarded scope failed")
            with cleanup.manager_slot(backend):
                pass
    finally:
        if proc is not None and proc.poll() is None:
            proc.kill()
            proc.communicate()


def load_reviewed_process_proofs(real_cache, path_text, expected_hash):
    path = Path(path_text)
    need(re.fullmatch(r"[0-9a-f]{64}", expected_hash) is not None,
         "missing exact reviewed process proof hash")
    need(path.is_absolute() and path.parent.parent == real_cache and
         path.parent.name.startswith("review-i410-process-proof.") and
         path.name == "approved-processes.json" and path.resolve(strict=True) == path,
         "process proof must be a dedicated private reviewed fixture file")
    st = path.parent.lstat()
    need(stat.S_ISDIR(st.st_mode) and st.st_uid == os.getuid() and
         stat.S_IMODE(st.st_mode) == 0o700, "process proof parent not private")
    st = path.lstat()
    need(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid() and
         stat.S_IMODE(st.st_mode) == 0o600 and st.st_nlink == 1,
         "process proof file not private")
    data = cleanup.own_file(path)
    need(sha(data) == expected_hash, "reviewed process proof hash changed")
    proofs = cleanup.strict_json(data)
    need(isinstance(proofs, list), "expected reviewed identity list")
    return proofs, data


def main():
    args = sys.argv[1:]
    managed = args == ["--run-new-managed-synthetic-fixture"]
    if not managed and (len(args) != 5 or args[0:2] != ["--run-new-synthetic-fixture", "--approved-processes"]
                        or args[3] != "--sha256"):
        print("Not run. For a fresh isolated managed witness: "
              "python3 -IB tests/generated-cleanup-cargo-fixture.py --run-new-managed-synthetic-fixture\n"
              "Legacy fixture: --run-new-synthetic-fixture --approved-processes PRIVATE_REVIEWED_FILE "
              "--sha256 EXACT_REVIEWED_SHA", file=sys.stderr)
        return 2
    real_cache = Path.home() / ".cache/bdrpg"
    need(real_cache.is_dir() and not real_cache.is_symlink(), "installed cache unavailable")
    proofs, proof_bytes = (None, None) if managed else load_reviewed_process_proofs(real_cache, args[2], args[4])
    prefix = "generated-cleanup-fixture-managed." if managed else "review-i410-actual-fixture."
    scratch = Path(tempfile.mkdtemp(prefix=prefix, dir=real_cache))
    if not managed:
        proof_copy = scratch / "approved-processes.json"
        with proof_copy.open("xb") as handle:
            os.chmod(proof_copy, 0o600)
            handle.write(proof_bytes)
    print(f"New synthetic fixture: {scratch}", flush=True)
    root = scratch / "fixture-root"
    worktree = root / "worktrees/fixture"
    (worktree / "desktop/src").mkdir(parents=True, mode=0o700)
    (worktree / "rust-toolchain.toml").write_text(f'[toolchain]\nchannel = "{PIN}"\n')
    (worktree / ".gitignore").write_text("/desktop/target/\n")
    (worktree / "desktop/Cargo.toml").write_text(
        '[package]\nname = "generated_retirement_fixture"\nversion = "0.1.0"\nedition = "2024"\n')
    (worktree / "desktop/src/lib.rs").write_text("pub fn value() -> u32 { 42 }\n")
    target = worktree / "desktop/target"
    backend = SyntheticBackend(root, real_cache, worktree, proofs, managed=managed)

    # Real fixture metadata. The remote configuration is an identity string only;
    # no remote is contacted. All Git writes and Cargo output are under scratch.
    git(worktree, "init", "--initial-branch=fixture-source")
    git(worktree, "config", "user.name", "Synthetic Cleanup Fixture")
    git(worktree, "config", "user.email", "fixture@example.invalid")
    git(worktree, "config", "commit.gpgsign", "false")
    git(worktree, "remote", "add", "origin", "https://github.com/TrainerX493/BDRPG.git")
    lock = build(backend, scratch, worktree, real_cache, target, "lock",
                 ["generate-lockfile", "--offline", "--manifest-path", "Cargo.toml"])
    git(worktree, "add", ".gitignore", "rust-toolchain.toml", "desktop/Cargo.toml",
        "desktop/Cargo.lock", "desktop/src/lib.rs")
    git(worktree, "commit", "--no-gpg-sign", "-m", "Synthetic fixture source")
    backend.source_head = git(worktree, "rev-parse", "HEAD").decode().strip()

    need(not target.exists(), "target was not newly dedicated")
    if managed:
        # The only enabled policy in this witness is the newly created
        # synthetic registry. No real production registry is opened.
        activated = invoke(backend, "manager-policy", "enable",
                           "--tool-sha256", sha(TOOL.read_bytes()))
        need(activated["status"] == "ENABLED", "synthetic manager policy unavailable")
    record = invoke(backend, "register", "--worktree", "worktrees/fixture", "--target",
                    "worktrees/fixture/desktop/target", "--manifest", "desktop/Cargo.toml",
                    "--profile", PROFILE, "--role", "build", "--pr", PR,
                    *(["--managed"] if managed else []))
    record_id = record["id"]
    if managed:
        verify_managed_scope_slot(backend, scratch, worktree)
    dev = build(backend, scratch, worktree, real_cache, target, "dev",
                ["build", "--locked", "--offline", "--jobs", "4", "--target-dir", str(target)])
    release = build(backend, scratch, worktree, real_cache, target, "release",
                    ["build", "--locked", "--offline", "--jobs", "4", "--release",
                     "--target-dir", str(target)])
    need((target / "CACHEDIR.TAG").is_file() and (target / ".rustc_info.json").is_file(),
         "normal Cargo-created metadata missing")
    protected = file_hashes(target / "release")
    need(protected and (target / "debug").is_dir(), "both normal profiles required")
    marker_before = {key: sha((target / key).read_bytes())
                     for key in ("CACHEDIR.TAG", ".rustc_info.json")}
    producer = json_bytes({
        "schema": "bdrpg-generated-producer-v1", "id": record_id, "epoch": record["epoch"],
        "source_head": record["source"]["head"], "source_tree": record["source"]["tree"],
        "pin": record["source"]["pin"], "manifest": record["manifest"],
        "profile": PROFILE, "command": "cargo build --locked --offline --jobs 4 dev and release",
        "exit": 0, "finished_at": int(time.time()),
    })
    (scratch / "producer.json").write_bytes(producer)
    build_receipt = json_bytes({
        "fixture_only": True, "source": backend.source_head, "profile": PROFILE,
        "actual_log_hashes": [r["log_sha256"] for r in (lock, dev, release)],
        "actual_exits": [r["exit"] for r in (lock, dev, release)],
        "marker_sha256": marker_before, "protected_release_hashes": protected,
    })
    (scratch / "build-receipt.json").write_bytes(build_receipt)
    invoke(backend, "seal", record_id, "--producer-sha", sha(producer))
    proposal = invoke(backend, "receipt", record_id, "--recoverability", 3,
                      "--recipe", "Pinned Rust locked offline synthetic fixture",
                      "--file", "pr-42/producer.json", sha(producer),
                      "--file", "pr-42/build-receipt.json", sha(build_receipt))
    handback = json_bytes(proposal)
    (scratch / "handback.json").write_bytes(handback)

    # Real local regular blobs on a synthetic protected evidence commit.
    entries = []
    for name, data in (("producer.json", producer), ("build-receipt.json", build_receipt),
                       ("handback.json", handback)):
        obj = git(worktree, "hash-object", "-w", "--stdin", data=data).decode().strip()
        entries.append(f"100644 blob {obj}\t{name}\n")
    tree = git(worktree, "mktree", data="".join(sorted(entries)).encode()).decode().strip()
    evidence = git(worktree, "mktree", data=f"040000 tree {tree}\tpr-42\n".encode()).decode().strip()
    backend.evidence_pin = git(worktree, "commit-tree", evidence, "-m",
                               "Synthetic evidence pin").decode().strip()
    invoke(backend, "handback", record_id, "--ref", "z-stack-evidence", "--pin",
           backend.evidence_pin, "--path", "pr-42/handback.json", "--sha256", sha(handback),
           *(["--manager-disposition", "retire"] if managed else []))
    report = invoke(backend, "sweep") if managed else invoke(backend, "report", "--id", record_id)
    (scratch / "eligible.json").write_bytes(json_bytes(report))
    row = report["records"][0]
    need(row["status"] == "ELIGIBLE", f"fixture not eligible: {row.get('reason')}")
    if managed:
        result = invoke(backend, "sweep", "--execute", "--limit", 1)
        need(result["status"] == "OK" and result["applied"] == 1, "managed retirement not successful")
        applied = result["records"][0]
    else:
        result = invoke(backend, "apply", record_id, "--plan-sha256", row["plan_sha256"], "--confirm")
        applied = result
    (scratch / "apply-result.json").write_bytes(json_bytes(result))
    need(applied["status"] == "SUCCESS" and applied.get("reason") == "APPLIED",
         "guarded fixture apply not successful")
    attempt = applied["attempt"]
    need(attempt["stage"] == "SUCCESS" and attempt["plan_sha256"] == row["plan_sha256"],
         "wrong durable attempt identity")
    for kind in ("dryrun", "clean"):
        log = attempt[kind]
        data = (root / cleanup.REGISTRY / "apply-logs" / log["name"]).read_bytes()
        need(log["exit"] == 0 and sha(data) == log["sha256"] and len(data) == log["bytes"],
             "actual cleanup log receipt mismatch")
    need(len(backend.executions) == 2 and "--dry-run" in backend.executions[0]
         and "--dry-run" not in backend.executions[1], "expected exactly one dryrun and one apply")
    need(not (target / "debug").exists(), "selected profile remains")
    need(file_hashes(target / "release") == protected, "protected release changed")
    if managed:
        need(sha((target / "CACHEDIR.TAG").read_bytes()) == marker_before["CACHEDIR.TAG"]
             and attempt["metadata_refresh"]["before_sha256"] == marker_before[".rustc_info.json"]
             and attempt["metadata_refresh"]["after_clean_sha256"] == sha((target / ".rustc_info.json").read_bytes()),
             "managed metadata observation mismatch")
    else:
        need({k: sha((target / k).read_bytes()) for k in marker_before} == marker_before,
             "protected normal marker or rustc info changed")
    need(not git(worktree, "status", "--porcelain"), "source changed")
    # A repeated call may only replay the verified receipt, not execute anything.
    if managed:
        repeated = invoke(backend, "sweep", "--execute")
        need(repeated["status"] == "NO_WORK" and repeated["applied"] == 0
             and repeated["records"][0]["attempt"] == attempt and len(backend.executions) == 2,
             "managed repeat invoked cleanup again or lost original receipt")
        final = invoke(backend, "sweep")
    else:
        repeated = invoke(backend, "apply", record_id, "--plan-sha256", row["plan_sha256"], "--confirm")
        need(repeated["status"] == "SUCCESS" and repeated.get("reason") == "APPLIED_REPLAY"
             and repeated["attempt"] == attempt and len(backend.executions) == 2,
             "idempotence invoked cleanup again or lost original receipt")
        final = invoke(backend, "report", "--id", record_id)
    (scratch / "repeated-result.json").write_bytes(json_bytes(repeated))
    (scratch / "post-report.json").write_bytes(json_bytes(final))
    need(final["records"][0]["status"] == "ABSENT" and final["records"][0]["reason"] == "APPLIED",
         "expected recorded absence")
    summary = {"fixture_only": True, "no_live_github_or_registry": True,
               "managed_ordinary_process_route": managed,
               "actual_cleanup_invocations": len(backend.executions),
               "plan_sha256": row["plan_sha256"], "selected_profile_absent": True,
               "protected_release_hashes_match": True, "marker_hashes_match": True,
               "source_clean": True, "idempotence_no_new_command": True,
               "actual_free_before": attempt["before"], "actual_free_after": attempt["after"]}
    if managed:
        need(not backend.fixture_process_proofs_used and backend._fixture_process_proofs is None,
             "manager witness used a forbidden process exception")
        summary["metadata_refresh"] = attempt["metadata_refresh"]
        summary["actual_scope_retained_slot"] = True
        invoke(backend, "manager-policy", "disable")
    else:
        summary["actual_free_before"] = report["free_space"]
        summary["actual_free_after"] = final["free_space"]
        used = sorted(backend.fixture_process_proofs_used)
        need(set(used) <= {proof["pid"] for proof in proofs}, "unreviewed process observed")
        (scratch / "used-process-proofs.json").write_bytes(json_bytes(used))
        os.chmod(scratch / "used-process-proofs.json", 0o600)
        summary.update(approved_process_proof_file_sha256=sha(proof_bytes),
                       approved_process_proof_set_sha256=backend.fixture_process_proofs_sha256,
                       approved_process_count=len(proofs), used_process_count=len(used),
                       used_process_ids_sha256=sha(json_bytes(used)))
    (scratch / "summary.json").write_bytes(json_bytes(summary))
    print(json.dumps(summary, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
