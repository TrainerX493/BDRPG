#!/usr/bin/env python3
"""Opt-in ledger and non-executing retirement plans for dedicated Cargo targets.

Ordinary reports and the legacy apply interface remain non-executing on
production. An explicitly activated manager policy may sweep eligible new
registered profiles after terminal handback. Process exit is not handback.
"""
from __future__ import annotations

import argparse
from collections import Counter
from contextlib import contextmanager, nullcontext
import fcntl
import hashlib
import hmac
import json
import os
from pathlib import Path, PurePosixPath
import re
import selectors
import secrets
import signal
import stat
import subprocess
import sys
import tempfile
import time
import tomllib
from urllib.parse import quote
import uuid

REPO = "TrainerX493/BDRPG"
REGISTRY = "generated-retirement"
ROLES = ("build", "control", "baseline")
PROFILES = ("all", "dev", "release")
HOLDS = ("prior-refusal", "protected", "unique", "unknown", "owner")
MANAGER_SLOTS = ("baseline", "candidate", "owner-acceptance")
MANAGER_DISPOSITIONS = ("pending", "retire", "kept", "baseline-replaced", "retained-unqualified")
MANAGER_BATCH_LIMIT = 8
MANIFESTS = ("Cargo.toml", "desktop/Cargo.toml")
BRANCHES = ("master", "z-stack-evidence")
TAG_SIGNATURE = b"Signature: 8a477f597d28d172789f06886806bc55"
TAG_CARGO = b"# This file is a cache directory tag created by cargo."
ROOT_ENTRIES = {"CACHEDIR.TAG", ".rustc_info.json", "debug", "release", "tmp", "doc"}
FLOOR = 6 * 1024**3
HEX40 = re.compile(r"[0-9a-f]{40}\Z")
HEX64 = re.compile(r"[0-9a-f]{64}\Z")
ID = re.compile(r"[0-9a-f]{32}\Z")
COMPONENT = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,127}\Z")
SLUG = re.compile(r"[a-z0-9][a-z0-9-]{0,63}\Z")
PIN = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+\Z")
MAX_METADATA = 1024 * 1024
MAX_CLEAN_LOG = 16 * MAX_METADATA
MAX_CLEAN_PATHS = 100_000
CLEAN_TIMEOUT = 180
APPLY_PROTOCOL = "bdrpg-generated-apply-draft-v1"
ATTEMPT_STAGES = ("PREPARED", "DRYRUN_OK", "STARTED", "SUCCESS",
                  "REFUSED_PRE_APPLY", "FAILED_UNCERTAIN")
INTERLOCK_STAGES = ("PREPARED", "DRYRUN_OK", "STARTED", "FAILED_UNCERTAIN")


class Hold(Exception):
    """A missing or failed proof; deliberately not repairable by this tool."""


def need(condition, reason):
    if not condition:
        raise Hold(reason)


def valid_hex(value, pattern):
    return isinstance(value, str) and pattern.fullmatch(value) is not None


def integer(value, minimum=0):
    return type(value) is int and value >= minimum


def safe_rel(value):
    need(isinstance(value, str) and len(value) <= 512, "UNSAFE_PATH")
    parts = value.split("/")
    need(parts and all(COMPONENT.fullmatch(p) for p in parts), "UNSAFE_PATH")
    return PurePosixPath(value)


def contains(parent, child):
    return child == parent or parent in child.parents


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode()


def strict_json(data):
    def object_pairs(pairs):
        out = {}
        for key, value in pairs:
            need(key not in out, "DUPLICATE_JSON_KEY")
            out[key] = value
        return out
    try:
        return json.loads(data, object_pairs_hook=object_pairs,
                          parse_constant=lambda _: (_ for _ in ()).throw(Hold("NONFINITE_JSON")))
    except (ValueError, UnicodeError):
        raise Hold("INVALID_JSON") from None


def identity(st):
    return [st.st_dev, st.st_ino]


def own_dir(path):
    st = path.lstat()
    need(stat.S_ISDIR(st.st_mode) and st.st_uid == os.getuid(), "UNSAFE_DIRECTORY")
    return st


def own_file(path, limit=MAX_METADATA, *, dir_fd=None):
    """Read bounded, regular, singly-linked metadata without following a final symlink."""
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC
    with os.fdopen(os.open(path, flags, dir_fd=dir_fd), "rb") as f:
        st = os.fstat(f.fileno())
        need(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid() and st.st_nlink == 1,
             "UNSAFE_METADATA_FILE")
        need(st.st_size <= limit, "METADATA_TOO_LARGE")
        data = f.read(limit + 1)
        need(len(data) <= limit and len(data) == st.st_size, "METADATA_CHANGED")
        after = os.fstat(f.fileno())
        need((st.st_mtime_ns, st.st_ctime_ns, st.st_size) ==
             (after.st_mtime_ns, after.st_ctime_ns, after.st_size), "METADATA_CHANGED")
        return data


def mount_paths():
    """Mount metadata only; bind mounts may share st_dev."""
    result = set()
    try:
        for line in Path("/proc/self/mountinfo").read_text().splitlines():
            fields = line.split()
            need(len(fields) >= 6, "MOUNT_INFO_UNAVAILABLE")
            name = re.sub(r"\\([0-7]{3})", lambda m: chr(int(m[1], 8)), fields[4])
            result.add(Path(name))
    except (OSError, UnicodeError):
        raise Hold("MOUNT_INFO_UNAVAILABLE") from None
    return result


PROCESS_PROOF_FIELDS = {"pid", "uid", "ppid", "start_ticks", "comm", "cgroup",
                        "kind", "unit", "control_group", "manager_pid"}
BUILD_OR_EDITOR_COMM = {"cargo", "rustup", "rustc", "clippy-driver", "bdrpg-editor"}


def cgroup_path(value):
    return (isinstance(value, str) and 1 < len(value) <= 4096 and
            value.startswith("/") and all(part not in ("", ".", "..")
                                           for part in value[1:].split("/")) and
            all(ch.isprintable() for ch in value))


def validate_process_proofs(proofs):
    """Private exact identities only; never a wildcard/name allowlist."""
    need(isinstance(proofs, list) and len(proofs) <= 128, "INVALID_FIXTURE_PROCESS_PROOFS")
    result = {}
    for entry in proofs:
        need(isinstance(entry, dict) and set(entry) == PROCESS_PROOF_FIELDS and
             integer(entry["pid"], 1) and entry["pid"] not in result and
             type(entry["uid"]) is int and entry["uid"] == os.getuid() and
             integer(entry["ppid"]) and integer(entry["start_ticks"], 1) and
             isinstance(entry["comm"], str) and 0 < len(entry["comm"]) <= 128 and
             all(ch.isprintable() for ch in entry["comm"]) and
             cgroup_path(entry["cgroup"]) and cgroup_path(entry["control_group"]) and
             contains(PurePosixPath(entry["control_group"]), PurePosixPath(entry["cgroup"])) and
             isinstance(entry["unit"], str) and
             len(entry["unit"]) <= 255 and
             re.fullmatch(r"(?:[A-Za-z0-9_:@.-]|\\x[0-9a-fA-F]{2})+\.(service|scope)",
                          entry["unit"]) and
             not entry["unit"].startswith("-"), "INVALID_FIXTURE_PROCESS_PROOFS")
        kind = entry["kind"]
        if kind in ("manager", "manager-child"):
            need(entry["unit"] == f'user@{entry["uid"]}.service' and
                 integer(entry["manager_pid"], 1), "INVALID_FIXTURE_PROCESS_PROOFS")
            if kind == "manager":
                need(entry["comm"] == "systemd" and entry["pid"] == entry["manager_pid"],
                     "INVALID_FIXTURE_PROCESS_PROOFS")
            else:
                need(entry["comm"] == "(sd-pam)" and entry["ppid"] == entry["manager_pid"] and
                     entry["pid"] != entry["manager_pid"], "INVALID_FIXTURE_PROCESS_PROOFS")
        else:
            need(kind == "user-unit" and entry["manager_pid"] is None,
                 "INVALID_FIXTURE_PROCESS_PROOFS")
        result[entry["pid"]] = dict(entry)
    return result


def parse_process_stat(pid, raw, comm, uid):
    """Shared parser for actual and private fixture process metadata."""
    # comm can contain spaces or closing parentheses. The final delimiter
    # separates it from the numeric/tail stat fields (state is field 3).
    prefix, sep, tail = raw.partition(" (")
    command, end, rest = tail.rpartition(") ")
    fields = rest.split()
    need(sep and end and prefix == str(pid) and command == comm and len(fields) >= 20 and
         len(fields[0]) == 1 and fields[1].isascii() and fields[1].isdecimal() and
         fields[19].isascii() and fields[19].isdecimal(), "PROCESS_CHECK_UNAVAILABLE")
    return {"pid": pid, "uid": uid, "ppid": int(fields[1]),
            "start_ticks": int(fields[19]), "comm": comm, "state": fields[0]}


def process_stat(proc):
    """Read only PID/state/parent/start identity and comm from proc."""
    return parse_process_stat(int(proc.name), (proc / "stat").read_text(),
                              (proc / "comm").read_text().removesuffix("\n"), proc.stat().st_uid)


def with_process_cgroup(observed, cgroup):
    need(cgroup.startswith("0::") and (cgroup[3:] == "/" or cgroup_path(cgroup[3:])),
         "PROCESS_CHECK_UNAVAILABLE")
    return {**observed, "cgroup": cgroup[3:]}


def process_identity(proc):
    """Exact approved identity metadata; no command arguments or environment."""
    observed = process_stat(proc)
    cgroup = (proc / "cgroup").read_text().removesuffix("\n")
    return with_process_cgroup(observed, cgroup)


class FixtureProcReader:
    """Existing #410 fixture behavior; scoped review uses a stricter reader below."""

    def __init__(self, root):
        self.root = root

    def entries(self):
        return self.root.iterdir()

    def uid(self, proc):
        return proc.stat().st_uid

    def comm(self, proc):
        return (proc / "comm").read_text().removesuffix("\n")

    def identity(self, proc):
        return process_identity(proc)

    def stat(self, proc):
        return process_stat(proc)

    def link(self, proc, item):
        return Path(os.readlink(proc / item))


class Backend:
    """External facts and the guarded command runner.

    The legacy fixture apply capability is separate from the explicitly
    enabled manager sweep. The latter is bound to its policy and held slot.
    """
    live_apply = False

    def __init__(self, root=None, *, fixture_toolchain_root=None,
                 fixture_process_proofs=None, fixture_proc_root=None):
        self.root = Path.home() / ".cache/bdrpg" if root is None else Path(root)
        self.fixture_toolchain_root = (Path(fixture_toolchain_root)
                                       if fixture_toolchain_root is not None else None)
        need(fixture_process_proofs is None and fixture_proc_root is None or
             self.fixture_apply_allowed(), "LIVE_APPLY_DISABLED")
        self._fixture_process_proofs = (None if fixture_process_proofs is None else
                                        validate_process_proofs(fixture_process_proofs))
        need(fixture_proc_root is None or fixture_process_proofs is not None,
             "INVALID_FIXTURE_PROCESS_PROOFS")
        self._fixture_proc_root = Path("/proc") if fixture_proc_root is None else Path(fixture_proc_root)
        self.fixture_process_proofs_used = set()
        self._manager_execution = False
        self._manager_slot_fd = None

    @property
    def fixture_process_proofs_sha256(self):
        proofs = self._fixture_process_proofs or {}
        return sha(canonical([proofs[pid] for pid in sorted(proofs)]))

    def fixture_process_proof_use(self):
        return {"approved_sha256": self.fixture_process_proofs_sha256,
                "used_count": len(self.fixture_process_proofs_used),
                "used_pid_set_sha256": sha(canonical(sorted(self.fixture_process_proofs_used)))}

    def fixture_apply_allowed(self):
        production = Path.home() / ".cache/bdrpg"
        return (self.live_apply is True and self.root.is_absolute() and
                self.root != production and not contains(self.root, production) and
                any(part.startswith(("review-i410-", "generated-cleanup-fixture-"))
                    for part in self.root.parts))

    def manager_execution_allowed(self):
        # Set only during an explicit, live policy-bound sweep under the
        # private slot and registry locks. Never accept fixture process proof
        # or an alternate cache root as a production capability.
        return (self._manager_execution and self._manager_slot_fd is not None
                and self.root == Path.home() / ".cache/bdrpg"
                and self.fixture_toolchain_root is None
                and self._fixture_process_proofs is None)

    def run_cleanup(self, argv, cwd, log):
        """Execute the pinned plan; bound private merged logs."""
        need((self.fixture_apply_allowed() and self.fixture_toolchain_root is not None)
             or self.manager_execution_allowed(), "LIVE_APPLY_DISABLED")
        # The inherited process can have arbitrary Cargo configuration/target
        # overrides. The fixture runner uses the exact plan with minimal env.
        env = {key: os.environ[key] for key in ("HOME", "USER", "LOGNAME",
               "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS") if key in os.environ}
        env.update(PATH="/usr/bin:/bin", LC_ALL="C", LANG="C",
                   CARGO_TERM_COLOR="never", CARGO_TERM_PROGRESS_WHEN="never")
        # The cleanup child inherits the cooperative slot as well. If the
        # parent dies, its unresolved intent also interlocks the next launch.
        pass_fds = () if self._manager_slot_fd is None else (self._manager_slot_fd,)
        try:
            with subprocess.Popen(argv, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                  start_new_session=True, pass_fds=pass_fds) as proc:
                total = 0
                deadline = time.monotonic() + CLEAN_TIMEOUT
                try:
                    with selectors.DefaultSelector() as selector:
                        selector.register(proc.stdout, selectors.EVENT_READ)
                        while True:
                            remaining = deadline - time.monotonic()
                            need(remaining > 0, "CLEAN_TIMEOUT")
                            ready = selector.select(remaining)
                            need(bool(ready), "CLEAN_TIMEOUT")
                            chunk = os.read(proc.stdout.fileno(), 65536)
                            if not chunk:
                                break
                            room = MAX_CLEAN_LOG - total
                            log.write(chunk[:room])
                            total += len(chunk)
                            need(total <= MAX_CLEAN_LOG, "CLEAN_LOG_LIMIT")
                    return proc.wait(timeout=max(0.01, deadline - time.monotonic()))
                except BaseException:
                    # Never retry a possibly started cleanup. Terminate only
                    # this new child process group; the journal stays uncertain.
                    if proc.poll() is None:
                        try:
                            os.killpg(proc.pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                    raise
        except (OSError, subprocess.TimeoutExpired):
            raise Hold("CLEAN_RUNNER_FAILED_OR_TIMEOUT") from None

    def run(self, argv, cwd=None, allow_failure=False):
        env = dict(os.environ, GIT_OPTIONAL_LOCKS="0", GIT_TERMINAL_PROMPT="0",
                   GH_PROMPT_DISABLED="1", GIT_NO_REPLACE_OBJECTS="1", LC_ALL="C")
        # Ignore inherited object/index/worktree overrides. No commands here need
        # a custom Git directory, index, or user-configured fsmonitor.
        for key in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR",
                    "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES",
                    "GIT_CONFIG_COUNT", "GIT_CONFIG_PARAMETERS"):
            env.pop(key, None)
        try:
            result = subprocess.run(argv, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    check=False, timeout=25)
        except (OSError, subprocess.TimeoutExpired):
            raise Hold("EXTERNAL_CHECK_UNAVAILABLE") from None
        if not allow_failure:
            need(result.returncode == 0, "EXTERNAL_CHECK_FAILED")
        return result

    def git(self, worktree, *args, allow_failure=False):
        return self.run(["git", "-c", "core.fsmonitor=false", "-c", "core.untrackedCache=false",
                         *args], worktree, allow_failure=allow_failure)

    def git_text(self, worktree, *args):
        return self.git(worktree, *args).stdout.decode("utf-8").rstrip("\n")

    def commit(self, worktree, revision):
        need(valid_hex(revision, HEX40), "INVALID_COMMIT")
        lines = self.git_text(worktree, "show", "-s", "--format=%H%n%T%n%P", revision).splitlines()
        need(len(lines) in (2, 3) and lines[0] == revision and valid_hex(lines[1], HEX40),
             "COMMIT_NOT_VERIFIED")
        parents = lines[2].split() if len(lines) == 3 else []
        need(all(valid_hex(p, HEX40) for p in parents), "INVALID_COMMIT")
        return {"tree": lines[1], "parents": parents}

    def ancestor(self, worktree, old, new):
        need(valid_hex(old, HEX40) and valid_hex(new, HEX40), "INVALID_COMMIT")
        result = self.git(worktree, "merge-base", "--is-ancestor", old, new, allow_failure=True)
        need(result.returncode in (0, 1), "ANCESTRY_UNAVAILABLE")
        return result.returncode == 0

    def source(self, worktree):
        urls = self.git_text(worktree, "config", "--get-all", "remote.origin.url").splitlines()
        need(len(urls) == 1 and urls[0] in {
            "git@github.com:TrainerX493/BDRPG.git",
            "https://github.com/TrainerX493/BDRPG.git",
            "https://github.com/TrainerX493/BDRPG",
            "ssh://git@github.com/TrainerX493/BDRPG.git",
        }, "UNKNOWN_REPOSITORY")
        need(self.git_text(worktree, "rev-parse", "--show-toplevel") == str(worktree),
             "NOT_EXACT_WORKTREE")
        entries = self.git(worktree, "worktree", "list", "--porcelain", "-z").stdout
        groups = [g.split(b"\0") for g in entries.split(b"\0\0")]
        matched = [g for g in groups if b"worktree " + os.fsencode(worktree) in g]
        need(len(matched) == 1, "UNREGISTERED_WORKTREE")
        need(not any(v.split(b" ", 1)[0] in (b"locked", b"prunable", b"bare")
                     for v in matched[0]), "LOCKED_OR_PRUNABLE_WORKTREE")
        need(not self.git(worktree, "status", "--porcelain=v1", "-z",
                          "--untracked-files=all").stdout, "DIRTY_WORKTREE")
        entries = self.git(worktree, "ls-files", "-v", "-z").stdout.split(b"\0")
        need(all(not v or v[:1] == b"H" for v in entries), "UNSAFE_INDEX_FLAGS")
        git_dir = Path(self.git_text(worktree, "rev-parse", "--absolute-git-dir"))
        need(not any(os.path.lexists(git_dir / name) for name in (
            "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "BISECT_LOG",
            "rebase-merge", "rebase-apply", "sequencer", "index.lock",
        )), "PRIVATE_GIT_OPERATION")
        need(not self.git(worktree, "for-each-ref", "--format=%(refname)",
                          "refs/worktree/", "refs/replace/").stdout, "PRIVATE_GIT_REFS")
        grafts = Path(self.git_text(worktree, "rev-parse", "--path-format=absolute",
                                     "--git-path", "info/grafts"))
        need(not os.path.lexists(grafts), "PRIVATE_GIT_GRAFTS")
        evidence = worktree / ".evidence"
        if os.path.lexists(evidence):
            own_dir(evidence)
            need(not any(evidence.iterdir()), "UNPUBLISHED_EVIDENCE")
        head = self.git_text(worktree, "rev-parse", "HEAD")
        info = self.commit(worktree, head)
        # Both ends of every reflog record matter, including a discarded tip.
        references = ["HEAD"]
        branch = self.git(worktree, "symbolic-ref", "-q", "HEAD", allow_failure=True)
        need(branch.returncode in (0, 1), "BRANCH_UNKNOWN")
        if branch.returncode == 0:
            ref = branch.stdout.decode("utf-8").strip()
            need(ref.startswith("refs/heads/") and ref not in
                 ("refs/heads/master", "refs/heads/z-stack-evidence"), "PROTECTED_WORKTREE")
            references.append(ref)
        history = []
        for reference in references:
            log = Path(self.git_text(worktree, "rev-parse", "--path-format=absolute",
                                     "--git-path", "logs/" + reference))
            raw = own_file(log, 8 * MAX_METADATA)
            for line in raw.splitlines():
                old, new, *_ = line.split(b" ", 2)
                for value in (old.decode("ascii"), new.decode("ascii")):
                    need(valid_hex(value, HEX40), "INVALID_REFLOG")
                    if value != "0" * 40:
                        history.append(value)
        need(history, "REFLOG_UNAVAILABLE")
        toolchain = tomllib.loads(own_file(worktree / "rust-toolchain.toml").decode())
        pin = toolchain.get("toolchain", {}).get("channel")
        need(isinstance(pin, str) and PIN.fullmatch(pin), "UNPINNED_TOOLCHAIN")
        return {"head": head, "tree": info["tree"], "parents": info["parents"],
                "pin": pin, "reflog": history,
                "registered_paths": [os.fsdecode(field.removeprefix(b"worktree "))
                                     for group in groups for field in group
                                     if field.startswith(b"worktree ")]}

    def api(self, endpoint, raw=False):
        argv = ["gh", "api", "--hostname", "github.com"]
        if raw:
            argv += ["-H", "Accept: application/vnd.github.raw+json"]
        return self.run([*argv, f"repos/{REPO}/{endpoint}"]).stdout

    def pr(self, number):
        return strict_json(self.api(f"pulls/{number}"))

    def ref(self, branch):
        need(branch in BRANCHES, "UNKNOWN_PROTECTED_REF")
        data = strict_json(self.api("git/ref/heads/" + branch))
        need(data.get("ref") == "refs/heads/" + branch and
             data.get("object", {}).get("type") == "commit", "INVALID_PROTECTED_REF")
        return data["object"]["sha"]

    def evidence_file(self, worktree, pin, path):
        # Require a regular Git blob, not a symlink or submodule resolved by the
        # contents API. Missing local protected-ref objects => HOLD; never fetch.
        entry = self.git_text(worktree, "ls-tree", pin, "--", path)
        match = re.fullmatch(r"100(?:644|755) blob ([0-9a-f]{40})\t" + re.escape(path), entry)
        need(match is not None, "NOT_REGULAR_EVIDENCE_BLOB")
        size = self.git_text(worktree, "cat-file", "-s", match[1])
        need(size.isascii() and size.isdecimal() and len(size) <= 20 and
             int(size) <= MAX_METADATA, "EVIDENCE_TOO_LARGE")
        data = self.api("contents/" + quote(path, safe="/") + "?ref=" + pin, raw=True)
        need(len(data) == int(size), "EVIDENCE_BLOB_SIZE_MISMATCH")
        return data

    def verify_fixture_process_scope(self, proof):
        """Verify exact approved unit against the live systemd manager."""
        manager = proof["kind"] != "user-unit"
        args = ["systemctl", *([] if manager else ["--user"]), "show", proof["unit"],
                "--property=Id,ActiveState,ControlGroup" + (",MainPID" if manager else "")]
        fields = {}
        for line in self.run(args).stdout.decode("utf-8").splitlines():
            key, sep, value = line.partition("=")
            need(sep and key not in fields, "PROCESS_CHECK_UNAVAILABLE")
            fields[key] = value
        expected = {"Id": proof["unit"], "ActiveState": "active",
                    "ControlGroup": proof["control_group"]}
        if manager:
            expected["MainPID"] = str(proof["manager_pid"])
        need(fields == expected, "PROCESS_CHECK_UNAVAILABLE")

    def fixture_process_hold(self, paths, *, reader=None):
        """Only the isolated synthetic witness may prove opaque nonproject identities.

        Inspect both accessible path fields before considering an exception.
        An unknown identity, reused PID, changed unit, unreadable live path of
        another kind, or any build/editor/relevant path remains a HOLD.
        """
        need(self.fixture_apply_allowed() and self._fixture_process_proofs is not None,
             "LIVE_APPLY_DISABLED")
        reader = FixtureProcReader(self._fixture_proc_root) if reader is None else reader
        need(reader.root == self._fixture_proc_root, "PROCESS_CHECK_UNAVAILABLE")
        return self._reviewed_process_hold(paths, self._fixture_process_proofs,
                                           reader, self.fixture_process_proofs_used)

    def _reviewed_process_hold(self, paths, proofs, reader, used):
        """Shared exact per-process predicate; caller owns grant/capability checks."""
        identity_fields = ("pid", "uid", "ppid", "start_ticks", "comm", "cgroup")
        try:
            for proc in reader.entries():
                if not proc.name.isdecimal() or int(proc.name) == os.getpid():
                    continue
                try:
                    if reader.uid(proc) != os.getuid():
                        continue
                    comm = reader.comm(proc)
                    if comm in BUILD_OR_EDITOR_COMM:
                        return "COMPETING_BUILD_OR_EDITOR"
                    proof = proofs.get(int(proc.name))
                    # Read exact full identity only for explicitly approved
                    # PIDs. Unlisted readable processes need no cgroup probe.
                    before = reader.identity(proc) if proof is not None else None
                    if before is not None:
                        if before["uid"] != os.getuid():
                            return "PROCESS_CHECK_UNAVAILABLE"
                        if before["comm"] in BUILD_OR_EDITOR_COMM:
                            return "COMPETING_BUILD_OR_EDITOR"
                    inaccessible = False
                    missing = False
                    for item in ("cwd", "exe"):
                        try:
                            observed = reader.link(proc, item)
                            if reviewed_relevant_path(paths, observed):
                                return "RELEVANT_PROCESS_ACTIVE"
                        except FileNotFoundError:
                            missing = True
                        except PermissionError:
                            inaccessible = True
                    if missing:
                        # Only a confirmed gone task or still identical zombie
                        # lacks these links legitimately. Do not excuse live
                        # missing metadata with an opaque-process proof.
                        if not inaccessible:
                            after = reader.identity(proc) if before is not None else reader.stat(proc)
                            if (after["state"] == "Z" and after["uid"] == os.getuid() and
                                    after["comm"] == comm and (before is None or
                                    all(before[key] == after[key] for key in identity_fields))):
                                continue
                        return "PROCESS_CHECK_UNAVAILABLE"
                    if not inaccessible:
                        continue
                    if proof is None or any(before[key] != proof[key] for key in identity_fields):
                        return "PROCESS_CHECK_UNAVAILABLE"
                    self.verify_fixture_process_scope(proof)
                    after = reader.identity(proc)
                    if any(after[key] != before[key] for key in identity_fields):
                        return "PROCESS_CHECK_UNAVAILABLE"
                    # Recheck both paths: a process that changed directory/exe
                    # while we checked its unit may have become readable and
                    # relevant. At least originally denied metadata must still
                    # be denied to record a used exception.
                    denied_again = False
                    for item in ("cwd", "exe"):
                        try:
                            observed = reader.link(proc, item)
                            if reviewed_relevant_path(paths, observed):
                                return "RELEVANT_PROCESS_ACTIVE"
                        except PermissionError:
                            denied_again = True
                        except FileNotFoundError:
                            return "PROCESS_CHECK_UNAVAILABLE"
                    final = reader.identity(proc)
                    if any(final[key] != before[key] for key in identity_fields):
                        return "PROCESS_CHECK_UNAVAILABLE"
                    if denied_again:
                        used.add(before["pid"])
                except FileNotFoundError:
                    # A task which really left /proc is harmless; partial
                    # metadata failure on a still-existing entry is not.
                    try:
                        reader.uid(proc)
                    except FileNotFoundError:
                        continue
                    return "PROCESS_CHECK_UNAVAILABLE"
        except (Hold, OSError, ValueError, UnicodeError):
            return "PROCESS_CHECK_UNAVAILABLE"
        return None

    def process_hold(self, paths):
        """No cmdline/env/history reads. CWD/executable and comm only, same UID."""
        if self._fixture_process_proofs is not None:
            return self.fixture_process_hold(paths)
        try:
            for proc in Path("/proc").iterdir():
                if not proc.name.isdecimal() or int(proc.name) == os.getpid():
                    continue
                try:
                    if proc.stat().st_uid != os.getuid():
                        continue
                    comm = (proc / "comm").read_text().strip()
                    if comm in BUILD_OR_EDITOR_COMM:
                        return "COMPETING_BUILD_OR_EDITOR"
                    for item in ("cwd", "exe"):
                        try:
                            observed = Path(os.readlink(proc / item))
                            if any(contains(path, observed) for path in paths):
                                return "RELEVANT_PROCESS_ACTIVE"
                        except FileNotFoundError:
                            continue  # exited/zombie
                        except PermissionError:
                            return "PROCESS_CHECK_UNAVAILABLE"
                except FileNotFoundError:
                    continue
                except (OSError, UnicodeError):
                    return "PROCESS_CHECK_UNAVAILABLE"
        except OSError:
            return "PROCESS_CHECK_UNAVAILABLE"
        return None

    def manager_process_hold(self, paths):
        """Ordinary, pinned live observation; no approved-process exceptions."""
        try:
            need(self._fixture_process_proofs is None, "MANAGER_ORDINARY_PROCESS_REQUIRED")
            with live_proc_directory(ordinary=True) as fd:
                reader = LiveProcReader(fd, ordinary=True)
                # Two passes through the same pinned reader; a disappeared
                # identity cannot silently reappear between observations.
                for _ in range(2):
                    final_reviewed_paths(paths, {}, reader, set(),
                                         check_references=reader.check_references)
        except Hold as error:
            return str(error)
        except (OSError, ValueError, TypeError, KeyError, UnicodeError):
            return "PROCESS_CHECK_UNAVAILABLE"
        return None

    def reviewed_process_scan(self, paths, proofs, check_live, final_context):
        """For a durably consumed exact review only; never authorizes a lease/apply."""
        try:
            check_live()
            with live_proc_directory() as fd:
                return reviewed_process_scan_with_reader(self, paths, proofs,
                                                         LiveProcReader(fd), check_live, final_context)
        except (OSError, ValueError, TypeError, KeyError, UnicodeError):
            raise Hold("PROCESS_CHECK_UNAVAILABLE") from None

    def review_host(self, *, ordinary=False):
        """Machine/namespace facts, not proof of complete host visibility."""
        try:
            with live_proc_directory(ordinary=ordinary) as fd:
                with proc_subdirectory(fd, ("sys", "kernel", "random")) as boot_fd:
                    boot_id = read_proc_text(boot_fd, "boot_id").removesuffix("\n")
                with proc_subdirectory(fd, (str(os.getpid()), "ns")) as ns_fd:
                    pid_namespace = os.readlink("pid", dir_fd=ns_fd)
                    mount_namespace = os.readlink("mnt", dir_fd=ns_fd) if ordinary else None
                    user_namespace = os.readlink("user", dir_fd=ns_fd) if ordinary else None
                need(valid_hex(boot_id, BOOT_ID) and PID_NAMESPACE.fullmatch(pid_namespace) is not None,
                     "PROCESS_REVIEW_HOST_IDENTITY_UNAVAILABLE")
                observed = {"boot_id": boot_id, "pid_namespace": pid_namespace, "uid": os.getuid()}
                if ordinary:
                    need(re.fullmatch(r"mnt:\[[0-9]+\]", mount_namespace) is not None and
                         re.fullmatch(r"user:\[[0-9]+\]", user_namespace) is not None,
                         "MANAGER_HOST_CONTEXT_UNAVAILABLE")
                    observed.update(mount_namespace=mount_namespace, user_namespace=user_namespace,
                                    root_identity=identity(Path("/").lstat()),
                                    cache_identity=identity(own_dir(self.root)))
            return observed
        except (OSError, ValueError, UnicodeError):
            raise Hold("PROCESS_REVIEW_HOST_IDENTITY_UNAVAILABLE") from None

    def review_clock(self):
        """Real dual clock; a missing within-boot clock is a HOLD, not a fallback."""
        try:
            return int(time.time()), time.clock_gettime_ns(time.CLOCK_BOOTTIME)
        except (OSError, AttributeError, ValueError, OverflowError):
            raise Hold("PROCESS_REVIEW_CLOCK_UNAVAILABLE") from None

    def now(self):
        return int(time.time())

    def free_space(self):
        fs = os.statvfs(self.root)
        available = fs.f_bavail * fs.f_frsize
        minimum = None
        try:
            kind = self.run(["stat", "-f", "-c", "%T", str(self.root)]).stdout.strip()
            if kind == b"btrfs":
                raw = self.run(["btrfs", "filesystem", "usage", "-b", str(self.root)]).stdout
                match = re.search(rb"Free \(estimated\):\s*\d+\s*\(min:\s*(\d+)\)", raw)
                need(match is not None, "FREE_SPACE_UNAVAILABLE")
                minimum = int(match[1])
        except Hold:
            # If the filesystem or its conservative bound is unknown, do not
            # replace it with an optimistic estimate.
            return {"statfs_available_bytes": available, "btrfs_min_bytes": None,
                    "conservative_available_bytes": None}
        return {"statfs_available_bytes": available, "btrfs_min_bytes": minimum,
                "conservative_available_bytes": min(available, minimum)
                if minimum is not None else available}


def checked_path(root, relative, *, absent=False):
    """Strict cache-relative path and existing ancestors, never follows symlinks."""
    relative = safe_rel(relative)
    need(root.is_absolute(), "UNSAFE_CACHE_ROOT")
    for parent in reversed(root.parents):
        need(stat.S_ISDIR(parent.lstat().st_mode), "UNSAFE_CACHE_ROOT")
    root_st = own_dir(root)
    mounts = mount_paths()
    path = root
    for idx, part in enumerate(relative.parts):
        path = path / part
        need(path not in mounts, "MOUNTED_TARGET_PATH")
        if idx == len(relative.parts) - 1 and absent and not os.path.lexists(path):
            return path, None
        st = own_dir(path)
        need(st.st_dev == root_st.st_dev, "CROSS_DEVICE_TARGET_PATH")
    return path, st


def path_scope(worktree, target, manifest):
    wt, dst = safe_rel(worktree), safe_rel(target)
    need(len(wt.parts) == 2 and wt.parts[0] == "worktrees", "UNSAFE_WORKTREE_SCOPE")
    need(manifest in MANIFESTS, "UNSUPPORTED_MANIFEST")
    conventional = wt / ("desktop" if manifest.startswith("desktop/") else "") / "target"
    iteration = wt / "desktop/target-iteration"
    dedicated = (len(dst.parts) >= 2 and
                 re.fullmatch(r"(review|probe)-[A-Za-z0-9][A-Za-z0-9_.-]*", dst.parts[0]))
    need(dst == conventional or
         (manifest.startswith("desktop/") and dst == iteration) or dedicated,
         "UNSAFE_TARGET_SCOPE")
    need(not re.search(r"(?i)(?:^|[-_/])(?:i|pr|issue-)?391(?:$|[-_/])",
                       f"{worktree}/{target}"), "PROTECTED_391")
    return wt, dst


def check_source(backend, record):
    wt, dst = path_scope(record["worktree"], record["target"], record["manifest"])
    worktree, st = checked_path(backend.root, str(wt))
    need(identity(own_dir(backend.root)) == record["cache_identity"], "CACHE_ROOT_REPLACED")
    need(identity(st) == record["worktree_identity"], "WORKTREE_REPLACED")
    parent, st = checked_path(backend.root, str(dst.parent))
    need(identity(st) == record["parent_identity"], "TARGET_PARENT_REPLACED")
    if dst.parts[0].startswith(("review-", "probe-")):
        # A scratch target cannot be buried in another source checkout.
        for p in list(parent.parents) + [parent]:
            if contains(backend.root / dst.parts[0], p):
                need(not os.path.lexists(p / ".git"), "NESTED_CHECKOUT")
    manifest = worktree / record["manifest"]
    if record["manifest"].startswith("desktop/"):
        own_dir(worktree / "desktop")
    need(sha(own_file(manifest)) == record["manifest_sha256"], "MANIFEST_CHANGED")
    observed = backend.source(worktree)
    current = source_facts(observed)
    target = backend.root / dst
    for registered in observed.get("registered_paths", []):
        other = Path(registered)
        need(other == worktree or
             not (contains(other, target) or contains(target, other)),
             "OTHER_REGISTERED_WORKTREE")
    need(current == record["source"], "SOURCE_OR_REFLOG_CHANGED")
    need(sha(own_file(worktree / "rust-toolchain.toml")) == record["toolchain_sha256"],
         "TOOLCHAIN_CHANGED")
    return worktree


def source_facts(data):
    need(isinstance(data, dict), "INVALID_SOURCE_FACTS")
    need(valid_hex(data.get("head"), HEX40) and valid_hex(data.get("tree"), HEX40),
         "INVALID_SOURCE_FACTS")
    need(isinstance(data.get("parents"), list) and
         all(valid_hex(v, HEX40) for v in data["parents"]), "INVALID_SOURCE_FACTS")
    need(isinstance(data.get("reflog"), list) and data["reflog"] and
         all(valid_hex(v, HEX40) for v in data["reflog"]), "INVALID_SOURCE_FACTS")
    need(isinstance(data.get("pin"), str) and PIN.fullmatch(data["pin"]), "UNPINNED_TOOLCHAIN")
    return {k: data[k] for k in ("head", "tree", "parents", "pin", "reflog")}


def target_state(backend, record, *, allow_absent=False, inspection=None, after_clean=False):
    root = backend.root
    target, st = checked_path(root, record["target"], absent=allow_absent)
    if st is None:
        return None
    previous = record.get("seal")
    if previous is not None:
        need(identity(st) == previous["identity"], "TARGET_REPLACED")
    selected = {"all": None, "dev": "debug", "release": "release"}[record["profile"]]
    all_mounts = mount_paths()
    need(not any(contains(target, mount) for mount in all_mounts), "MOUNTED_TARGET_PATH")
    directory_flags = os.O_DIRECTORY | os.O_NOFOLLOW | os.O_RDONLY | os.O_CLOEXEC
    target_fd = os.open(target, directory_flags)
    try:
        need(identity(os.fstat(target_fd)) == identity(st), "TARGET_REPLACED")
        entries = set(os.listdir(target_fd))
        if after_clean:
            need(selected is not None and selected not in entries, "SELECTED_PROFILE_REMAINS")
        elif selected and selected not in entries and allow_absent:
            return None
        need(set(entries) <= ROOT_ENTRIES, "UNEXPLAINED_TARGET_ROOT_ENTRY")
        for entry in entries - {"CACHEDIR.TAG", ".rustc_info.json"}:
            item = os.stat(entry, dir_fd=target_fd, follow_symlinks=False)
            need(stat.S_ISDIR(item.st_mode), "UNEXPLAINED_TARGET_ROOT_ENTRY")
        need(after_clean or bool(entries & {"debug", "release"}), "NO_CARGO_PROFILE")
        profile_st = (os.stat(selected, dir_fd=target_fd, follow_symlinks=False)
                      if selected and not after_clean else os.fstat(target_fd))
        need(stat.S_ISDIR(profile_st.st_mode), "PROFILE_REPLACED")
        if previous is not None and not after_clean:
            need(identity(profile_st) == previous["profile_identity"], "PROFILE_REPLACED")
        marker = own_file("CACHEDIR.TAG", dir_fd=target_fd)
        need(marker.splitlines()[:2] == [TAG_SIGNATURE, TAG_CARGO], "INVALID_CARGO_MARKER")
        rustc = own_file(".rustc_info.json", dir_fd=target_fd)
        metadata = strict_json(rustc)
        need(isinstance(metadata, dict) and integer(metadata.get("rustc_fingerprint")) and
             isinstance(metadata.get("outputs"), dict) and isinstance(metadata.get("successes"), dict),
             "INVALID_RUSTC_INFO")
        digest = hashlib.sha256()
        complement = hashlib.sha256()
        # Manager execution may observe only a scoped in-place refresh of
        # Cargo's generated rustc metadata during the normal command. These
        # additional digests omit that one exact root file, never any profile
        # path or sibling. The ordinary seal digest above remains unchanged.
        normalized = hashlib.sha256()
        normalized_complement = hashlib.sha256()
        rustc_mark = None
        selected_paths = []
        selected_files = 0
        selected_inodes = set()
        protected_inodes = set()
        links = Counter()
        expected_links = {}

        def metadata_fields(rel, item):
            need(rel.count("/") <= 64, "TARGET_SCAN_DEPTH_LIMIT")
            need(not any(ord(c) < 32 or ord(c) == 127 for c in rel), "UNSAFE_TARGET_ENTRY")
            need(rel.rsplit("/", 1)[-1] not in (".git", ".evidence", ".hg", ".svn"),
                 "NESTED_CHECKOUT_OR_EVIDENCE")
            need(item.st_dev == st.st_dev and item.st_uid == os.getuid(), "FOREIGN_TARGET_ENTRY")
            need(stat.S_ISDIR(item.st_mode) or stat.S_ISREG(item.st_mode),
                 "SYMLINK_OR_SPECIAL_TARGET_ENTRY")
            return [rel, item.st_mode, item.st_dev, item.st_ino, item.st_size,
                    item.st_mtime_ns, item.st_ctime_ns, item.st_nlink]

        def include(fields):
            nonlocal selected_files, rustc_mark
            encoded = canonical(fields) + b"\n"
            digest.update(encoded)
            if inspection is not None:
                rel, mode = fields[:2]
                if rel == ".rustc_info.json":
                    rustc_mark = fields
                else:
                    normalized.update(encoded)
                inside = selected is None or rel == selected or rel.startswith(selected + "/")
                if inside:
                    need(len(selected_paths) < MAX_CLEAN_PATHS, "CLEAN_PATH_LIMIT")
                    selected_paths.append(str(target / rel))
                    selected_files += int(stat.S_ISREG(mode))
                    if stat.S_ISREG(mode):
                        selected_inodes.add(tuple(fields[2:4]))
                elif rel != ".":
                    complement.update(encoded)
                    if rel != ".rustc_info.json":
                        normalized_complement.update(encoded)
                    if stat.S_ISREG(mode):
                        protected_inodes.add(tuple(fields[2:4]))

        def scan(fd, rel, item):
            # All descendant directory walks are descriptor-relative and
            # O_NOFOLLOW. A concurrent replacement cannot redirect this scan
            # into an unrelated user directory.
            fields = metadata_fields(rel, item)
            need(fields == metadata_fields(rel, os.fstat(fd)), "TARGET_CHANGED_DURING_SCAN")
            include(fields)
            for name in sorted(os.listdir(fd)):
                name_rel = name if rel == "." else rel + "/" + name
                child = os.stat(name, dir_fd=fd, follow_symlinks=False)
                child_fields = metadata_fields(name_rel, child)
                if stat.S_ISDIR(child.st_mode):
                    child_fd = os.open(name, directory_flags, dir_fd=fd)
                    try:
                        scan(child_fd, name_rel, child)
                    finally:
                        os.close(child_fd)
                else:
                    include(child_fields)
                    inode = (child.st_dev, child.st_ino)
                    links[inode] += 1
                    expected_links[inode] = child.st_nlink
            need(fields == metadata_fields(rel, os.fstat(fd)), "TARGET_CHANGED_DURING_SCAN")

        scan(target_fd, ".", os.fstat(target_fd))
        need(all(links[k] == n for k, n in expected_links.items()), "EXTERNAL_HARDLINK")
        need(identity(target.lstat()) == identity(st), "TARGET_REPLACED")
        if inspection is not None:
            need(not (selected_inodes & protected_inodes), "PROTECTED_PROFILE_HARDLINK")
            # Bind the observed metadata bytes to the descriptor-relative
            # scan's regular, singly linked file. No moving-file snapshot.
            need(rustc_mark is not None and
                 metadata_fields(".rustc_info.json", os.stat(".rustc_info.json", dir_fd=target_fd,
                                                             follow_symlinks=False)) == rustc_mark and
                 sha(own_file(".rustc_info.json", dir_fd=target_fd)) == sha(rustc),
                 "RUSTC_INFO_CHANGED_DURING_SCAN")
            inspection.update(paths=sorted(selected_paths), files=selected_files,
                              complement_sha256=complement.hexdigest(),
                              marker_sha256=sha(marker), rustc_info_sha256=sha(rustc),
                              metadata_without_rustc_sha256=normalized.hexdigest(),
                              complement_without_rustc_sha256=normalized_complement.hexdigest(),
                              rustc_info_mark=rustc_mark)
        return {"identity": identity(st), "profile_identity": identity(profile_st),
                "marker_sha256": sha(marker), "rustc_info_sha256": sha(rustc),
                "metadata_sha256": digest.hexdigest()}
    finally:
        os.close(target_fd)


def pr_facts(backend, number):
    need(number != 391, "PROTECTED_391")
    data = backend.pr(number)
    try:
        need(data["number"] == number and
             data["head"]["repo"]["full_name"] == REPO and
             data["base"]["repo"]["full_name"] == REPO and data["base"]["ref"] == "master" and
             data["head"]["repo"].get("fork") is not True and
             data["base"]["repo"].get("fork") is not True, "FOREIGN_OR_UNKNOWN_PR")
        need(valid_hex(data["head"]["sha"], HEX40), "INVALID_PR_HEAD")
        need(data["state"] in ("open", "closed") and type(data["merged"]) is bool,
             "INVALID_PR_STATE")
        # Compare stable identity/state fields, not unrelated API counters or
        # comment updates while this check runs.
        return {"number": number, "head": {"sha": data["head"]["sha"], "ref": data["head"]["ref"]},
                "state": data["state"], "merged": data["merged"],
                "merge_commit_sha": data.get("merge_commit_sha")}
    except (KeyError, TypeError, AttributeError):
        raise Hold("FOREIGN_OR_UNKNOWN_PR") from None


def allowed_evidence_path(path, pr, branch=None):
    p = safe_rel(path)
    under_master = len(p.parts) > 3 and p.parts[:3] == ("docs", "reviews", "evidence")
    under_evidence = len(p.parts) > 1 and p.parts[0] == f"pr-{pr}"
    need((under_master and branch in (None, "master")) or
         (under_evidence and branch in (None, "z-stack-evidence")), "UNSUPPORTED_EVIDENCE_PATH")
    return str(p)


def validate_files(files, record, branch=None):
    need(isinstance(files, list) and 0 < len(files) <= 32, "MISSING_DURABLE_EVIDENCE")
    seen = set()
    for item in files:
        need(isinstance(item, dict) and set(item) == {"path", "sha256"}, "INVALID_EVIDENCE")
        path = allowed_evidence_path(item["path"], record["pr"], branch)
        need(path not in seen and valid_hex(item["sha256"], HEX64), "INVALID_EVIDENCE")
        seen.add(path)
    need(record["seal"]["producer_sha256"] in [item["sha256"] for item in files],
         "PRODUCER_RECEIPT_NOT_PINNED")


def safe_recipe(value):
    return isinstance(value, str) and bool(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9 ._=-]{0,239}", value))


def verify_producer(raw, record):
    """A reviewed compact producer record must bind the exact sealed generation.

    This verifies claimed provenance, not that a command actually ran: the
    independent manager still checks actual execution evidence and completeness.
    """
    producer = strict_json(raw)
    need(isinstance(producer, dict), "INVALID_PRODUCER_RECEIPT")
    expected = {"schema": "bdrpg-generated-producer-v1", "id": record["id"],
                "epoch": record["epoch"], "source_head": record["source"]["head"],
                "source_tree": record["source"]["tree"], "pin": record["source"]["pin"],
                "manifest": record["manifest"], "profile": record["profile"], "exit": 0,
                "command": producer.get("command"), "finished_at": producer.get("finished_at")}
    need(producer == expected and integer(producer.get("exit")) and
         integer(producer.get("epoch"), 1) and safe_recipe(producer.get("command")) and
         integer(producer.get("finished_at")) and
         record["epoch_started_at"] <= producer["finished_at"] <= record["seal"]["sealed_at"],
         "PRODUCER_RECEIPT_BINDING_MISMATCH")


def target_commitment(record):
    # Opaque binding to the exact private paths and filesystem identities fixed
    # by registration/seal. Public receipts disclose only the digest, and a
    # handback cannot be transposed onto a different local target with the same
    # ID/source. The lease can change state without rewriting this commitment.
    keys = ("id", "epoch", "epoch_started_at", "created_at", "pr", "worktree", "target",
            "cache_identity", "worktree_identity", "parent_identity", "seal", "source",
            "manifest", "manifest_sha256", "toolchain_sha256", "profile", "role",
            "baseline_group")
    return sha(canonical({key: record[key] for key in keys}))


# #416: deliberately unconnected, isolated-fixture prototype. This does not
# change the production process predicate, registry schema, CLI or apply path.
PROCESS_REVIEW_SCHEMA = "bdrpg-generated-process-review-fixture-v1"
LIVE_PROCESS_REVIEW_SCHEMA = "bdrpg-generated-process-review-v1"
PROCESS_REVIEW_TTL = 120  # seconds, on both wall and within-boot clocks
BOOT_ID = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}\Z")
PID_NAMESPACE = re.compile(r"pid:\[[1-9][0-9]{0,19}\]\Z")


def validate_process_review_binding(binding, record):
    keys = {"operation", "id", "epoch", "record_sha256", "target_commitment", "pr",
            "pr_head", "merge", "master", "evidence_tip", "evidence_ref", "evidence_pin",
            "evidence_path", "receipt_sha256", "uid", "boot_id", "pid_namespace", "verifier_sha256"}
    need(isinstance(binding, dict) and set(binding) == keys and
         binding["operation"] in ("handback", "report") and
         binding["id"] == record["id"] and integer(binding["epoch"], 1) and
         binding["epoch"] == record["epoch"] and integer(binding["pr"], 1) and
         binding["pr"] == record["pr"] and binding["uid"] == os.getuid() and
         integer(binding["uid"]) and binding["record_sha256"] == sha(canonical(record)) and
         binding["target_commitment"] == target_commitment(record) and
         all(valid_hex(binding[k], HEX40) for k in ("pr_head", "merge", "master", "evidence_tip", "evidence_pin")) and
         valid_hex(binding["receipt_sha256"], HEX64) and binding["evidence_ref"] in BRANCHES and
         valid_hex(binding["boot_id"], BOOT_ID) and isinstance(binding["pid_namespace"], str) and
         PID_NAMESPACE.fullmatch(binding["pid_namespace"]) is not None and
         binding["verifier_sha256"] == sha(Path(__file__).read_bytes()),
         "PROCESS_REVIEW_BINDING_MISMATCH")
    allowed_evidence_path(binding["evidence_path"], record["pr"], binding["evidence_ref"])
    need(record["role"] in ("build", "control") and record["hold"] is None,
         "PROCESS_REVIEW_PROTECTED_RECORD")
    if binding["operation"] == "handback":
        active_sealed(record)
    else:
        hb = record["handback"]
        need(record["lease"] == "handed-back" and hb is not None and
             (binding["pr_head"], binding["evidence_ref"], binding["evidence_pin"],
              binding["evidence_path"], binding["receipt_sha256"]) ==
             (hb["pr_head"], hb["ref"], hb["pin"], hb["path"], hb["sha256"]),
             "PROCESS_REVIEW_WRONG_LEASE")


def process_review_binding(record, operation, pr, master, evidence_tip, proof,
                           boot_id, pid_namespace):
    """Construct scope from trusted current facts, not from a review envelope.

    A future caller must obtain these facts using the *normal* live checks under
    the registry lock. This constructor alone is not a source/receipt verifier.
    """
    need(operation in ("handback", "report"), "PROCESS_REVIEW_WRONG_OPERATION")
    need(isinstance(record, dict) and valid_hex(record.get("id"), ID),
         "INVALID_REGISTRY_RECORD")
    validate_record(record, record["id"])
    need(record["role"] in ("build", "control") and record["hold"] is None,
         "PROCESS_REVIEW_PROTECTED_RECORD")
    if operation == "handback":
        active_sealed(record)
    else:
        need(record["lease"] == "handed-back" and record["handback"] == proof,
             "PROCESS_REVIEW_WRONG_LEASE")
    need(isinstance(pr, dict) and set(pr) ==
         {"number", "head", "state", "merged", "merge_commit_sha"} and
         pr["number"] == record["pr"] and pr["state"] == "closed" and
         pr["merged"] is True and valid_hex(pr["merge_commit_sha"], HEX40) and
         isinstance(pr["head"], dict) and set(pr["head"]) == {"sha", "ref"} and
         valid_hex(pr["head"]["sha"], HEX40) and isinstance(pr["head"]["ref"], str) and
         valid_hex(master, HEX40) and valid_hex(evidence_tip, HEX40),
         "PROCESS_REVIEW_PR_NOT_VERIFIED_MERGED")
    need(isinstance(proof, dict) and set(proof) ==
         {"epoch", "completed_at", "pr_head", "ref", "pin", "path", "sha256"} and
         integer(proof["epoch"], 1) and proof["epoch"] == record["epoch"] and
         integer(proof["completed_at"]) and proof["pr_head"] == pr["head"]["sha"] and
         proof["ref"] in BRANCHES and valid_hex(proof["pin"], HEX40) and
         valid_hex(proof["sha256"], HEX64), "PROCESS_REVIEW_EVIDENCE_MISMATCH")
    path = allowed_evidence_path(proof["path"], record["pr"], proof["ref"])
    need(valid_hex(boot_id, BOOT_ID) and isinstance(pid_namespace, str) and
         PID_NAMESPACE.fullmatch(pid_namespace) is not None,
         "PROCESS_REVIEW_HOST_IDENTITY_UNAVAILABLE")
    binding = {"operation": operation, "id": record["id"], "epoch": record["epoch"],
            "record_sha256": sha(canonical(record)), "target_commitment": target_commitment(record),
            "pr": record["pr"], "pr_head": pr["head"]["sha"],
            "merge": pr["merge_commit_sha"], "master": master, "evidence_tip": evidence_tip,
            "evidence_ref": proof["ref"], "evidence_pin": proof["pin"],
            "evidence_path": path, "receipt_sha256": proof["sha256"],
            "uid": os.getuid(), "boot_id": boot_id, "pid_namespace": pid_namespace,
            "verifier_sha256": sha(Path(__file__).read_bytes())}
    validate_process_review_binding(binding, record)
    return binding


class FixtureProcessReviewUses:
    """Synthetic in-memory nonce consumption/revocation, never the real ledger.

    Future live review needs durable, locked consumption before a first scan.
    One report attempt may scan twice; review cannot be used in a new attempt.
    """

    def __init__(self):
        self.consumed = {}
        self.revoked = set()

    def consume(self, nonce, digest):
        need(nonce not in self.revoked, "PROCESS_REVIEW_REVOKED")
        need(nonce not in self.consumed, "PROCESS_REVIEW_ALREADY_CONSUMED")
        self.consumed[nonce] = digest

    def revoke(self, nonce):
        need(valid_hex(nonce, ID), "INVALID_PROCESS_REVIEW_NONCE")
        self.revoked.add(nonce)


FIXTURE_DIR_FLAGS = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC


@contextmanager
def fixture_directory(root, relative=None):
    """No symlink traversal, even for a replaced ancestor or synthetic /proc child."""
    need(root.is_absolute() and not any(p in (".", "..") for p in root.parts),
         "LIVE_PROCESS_REVIEW_DISABLED")
    fd = os.open("/", FIXTURE_DIR_FLAGS)
    try:
        for part in root.parts[1:]:
            next_fd = os.open(part, FIXTURE_DIR_FLAGS, dir_fd=fd)
            os.close(fd)
            fd = next_fd
        root_stat = os.fstat(fd)
        need(root_stat.st_uid == os.getuid(), "LIVE_PROCESS_REVIEW_DISABLED")
        if relative is not None:
            for part in safe_rel(str(relative)).parts:
                next_fd = os.open(part, FIXTURE_DIR_FLAGS, dir_fd=fd)
                os.close(fd)
                fd = next_fd
                st = os.fstat(fd)
                need(st.st_uid == os.getuid() and st.st_dev == root_stat.st_dev,
                     "LIVE_PROCESS_REVIEW_DISABLED")
        yield fd
    finally:
        os.close(fd)


def fixture_review_capability(backend):
    """Check only the injected synthetic capability, with no filesystem inspection."""
    root, proc = backend.root, backend._fixture_proc_root
    need(backend.fixture_apply_allowed() and backend._fixture_process_proofs is not None and
         root.is_absolute() and proc.is_absolute() and proc != root and contains(root, proc),
         "LIVE_PROCESS_REVIEW_DISABLED")
    return root, proc


def fixture_review_scope(backend, record=None):
    """Reject identity aliases; bind the actual synthetic paths."""
    root, proc = fixture_review_capability(backend)
    try:
        if record is not None:
            wt, dst = path_scope(record["worktree"], record["target"], record["manifest"])
            profile = dst if record["profile"] == "all" else dst / {"dev": "debug", "release": "release"}[record["profile"]]
            for rel, expected in ((None, record["cache_identity"]), (wt, record["worktree_identity"]),
                                  (dst.parent, record["parent_identity"]), (dst, record["seal"]["identity"]),
                                  (profile, record["seal"]["profile_identity"])):
                with fixture_directory(root, rel) as fd:
                    need(identity(os.fstat(fd)) == expected, "PROCESS_REVIEW_TARGET_IDENTITY_CHANGED")
        with fixture_directory(root, proc.relative_to(root)) as fd:
            return identity(os.fstat(fd))
    except OSError:
        raise Hold("PROCESS_REVIEW_FIXTURE_PATH_UNAVAILABLE") from None


class ScopedFixtureProcReader(FixtureProcReader):
    """Descriptor-relative private synthetic metadata, sharing #410's parser/predicate."""

    def __init__(self, root, fd):
        super().__init__(root)
        self.fd = fd
        self.device = os.fstat(fd).st_dev
        self.snapshot = self.identities()

    def identities(self):
        result = {}
        for name in os.listdir(self.fd):
            if not name.isascii() or not name.isdecimal() or int(name) == os.getpid():
                continue
            st = os.stat(name, dir_fd=self.fd, follow_symlinks=False)
            need(stat.S_ISDIR(st.st_mode) and st.st_dev == self.device, "PROCESS_REVIEW_FIXTURE_PATH_UNAVAILABLE")
            result[name] = (identity(st), st.st_uid)
        return result

    def entries(self):
        need(self.identities() == self.snapshot, "PROCESS_REVIEW_FIXTURE_PROCESSES_CHANGED")
        return [self.root / name for name in sorted(self.snapshot)]

    @contextmanager
    def process_fd(self, proc):
        need(proc.parent == self.root and proc.name in self.snapshot, "PROCESS_REVIEW_FIXTURE_PATH_UNAVAILABLE")
        fd = os.open(proc.name, FIXTURE_DIR_FLAGS, dir_fd=self.fd)
        try:
            st = os.fstat(fd)
            expected = self.snapshot[proc.name]
            need((identity(st), st.st_uid) == expected, "PROCESS_REVIEW_FIXTURE_PROCESSES_CHANGED")
            yield fd, st
        finally:
            os.close(fd)
            after = os.stat(proc.name, dir_fd=self.fd, follow_symlinks=False)
            need((identity(after), after.st_uid) == self.snapshot[proc.name],
                 "PROCESS_REVIEW_FIXTURE_PROCESSES_CHANGED")

    def uid(self, proc):
        with self.process_fd(proc) as (_, st):
            return st.st_uid

    def comm(self, proc):
        with self.process_fd(proc) as (fd, _):
            return own_file("comm", dir_fd=fd).decode().removesuffix("\n")

    def metadata(self, proc, include_cgroup):
        with self.process_fd(proc) as (fd, st):
            observed = parse_process_stat(int(proc.name), own_file("stat", dir_fd=fd).decode(),
                own_file("comm", dir_fd=fd).decode().removesuffix("\n"), st.st_uid)
            if include_cgroup:
                return with_process_cgroup(observed, own_file("cgroup", dir_fd=fd).decode().removesuffix("\n"))
            return observed

    def stat(self, proc):
        return self.metadata(proc, False)

    def identity(self, proc):
        return self.metadata(proc, True)

    def link(self, proc, item):
        with self.process_fd(proc) as (fd, _):
            return Path(os.readlink(item, dir_fd=fd))


def reviewed_relevant_path(paths, path):
    # proc appends this suffix to deleted cwd/exe links. Even an exact target
    # with that suffix is conservatively relevant, not an opaque exception.
    if any(contains(parent, path) for parent in paths):
        return True
    if path.name.endswith(" (deleted)") and path.name != " (deleted)":
        original = path.with_name(path.name.removesuffix(" (deleted)"))
        return any(contains(parent, original) for parent in paths)
    return False


def verify_visible_proc_mount(mountinfo, device, *, ordinary=False):
    """Reject restricted/ambiguous procfs views before an exact review scan."""
    mounts = []
    for line in mountinfo.splitlines():
        fields = line.split()
        need(len(fields) >= 10 and "-" in fields, "PROCESS_CHECK_UNAVAILABLE")
        separator = fields.index("-")
        need(separator >= 6 and len(fields) == separator + 4, "PROCESS_CHECK_UNAVAILABLE")
        if fields[4] == "/proc":
            mounts.append((fields, separator))
        elif ordinary:
            need(not fields[4].startswith("/proc/"), "PROCESS_CHECK_UNAVAILABLE")
    need(len(mounts) == 1, "PROCESS_CHECK_UNAVAILABLE")
    fields, separator = mounts[0]
    need(fields[2] == device and fields[3] == "/" and fields[separator + 1] == "proc",
         "PROCESS_CHECK_UNAVAILABLE")
    options = fields[5].split(",") + fields[separator + 3].split(",")
    need(all(not x.startswith("hidepid=") or x in ("hidepid=0", "hidepid=off")
             for x in options) and "subset=pid" not in options, "PROCESS_CHECK_UNAVAILABLE")


@contextmanager
def live_proc_directory(*, ordinary=False):
    """Fixed actual procfs, pinned to the caller's PID namespace during a scan."""
    fd = os.open("/proc", FIXTURE_DIR_FLAGS)
    try:
        expected = identity(os.fstat(fd))

        def verify():
            need(identity(os.lstat("/proc")) == expected and
                 os.readlink("self", dir_fd=fd) == str(os.getpid()),
                 "PROCESS_CHECK_UNAVAILABLE")
            device = os.fstat(fd).st_dev
            with proc_subdirectory(fd, (str(os.getpid()),)) as self_fd:
                verify_visible_proc_mount(read_proc_text(self_fd, "mountinfo"),
                                          f"{os.major(device)}:{os.minor(device)}",
                                          ordinary=ordinary)

        verify()
        yield fd
        verify()
    finally:
        os.close(fd)


@contextmanager
def proc_subdirectory(fd, parts):
    """Fixed descriptor-relative subdirectories of the already pinned proc root."""
    if not parts:
        yield fd
        return
    child = os.open(parts[0], FIXTURE_DIR_FLAGS, dir_fd=fd)
    try:
        observed = os.fstat(child)
        need(observed.st_dev == os.fstat(fd).st_dev, "PROCESS_CHECK_UNAVAILABLE")
        expected = identity(observed)
        with proc_subdirectory(child, parts[1:]) as leaf:
            yield leaf
        need(identity(os.stat(parts[0], dir_fd=fd, follow_symlinks=False)) == expected,
             "PROCESS_CHECK_UNAVAILABLE")
    finally:
        os.close(child)


def read_proc_text(fd, name, *, maximum=65536):
    """Bound dynamic procfs text. proc files report st_size=0, not empty content."""
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC
    with os.fdopen(os.open(name, flags, dir_fd=fd), "rb") as stream:
        observed = os.fstat(stream.fileno())
        need(stat.S_ISREG(observed.st_mode) and observed.st_dev == os.fstat(fd).st_dev,
             "PROCESS_CHECK_UNAVAILABLE")
        data = stream.read(maximum + 1)
        need(len(data) <= maximum and
             identity(os.fstat(stream.fileno())) == identity(observed) and
             identity(os.stat(name, dir_fd=fd, follow_symlinks=False)) == identity(observed),
             "PROCESS_CHECK_UNAVAILABLE")
        return data.decode("utf-8")


class LiveProcReader(FixtureProcReader):
    """Pinned actual procfs metadata for exact process observations.

    Ordinary manager checks additionally require readable credential and
    open-file/mapping metadata; neither path reads cmdline or environment.
    The separate consumed-review path retains its existing exact scope.
    """

    def __init__(self, fd, *, ordinary=False):
        super().__init__(Path("/proc"))
        self.fd = fd
        self.device = os.fstat(fd).st_dev
        self.ordinary = ordinary
        self.directories = {}
        self.metadata_seen = {}
        self.gone = set()

    def observe(self, name, st):
        need(stat.S_ISDIR(st.st_mode) and st.st_dev == self.device,
             "PROCESS_CHECK_UNAVAILABLE")
        exact = identity(st), st.st_uid
        if name in self.directories:
            need(self.directories[name] == exact, "PROCESS_REVIEW_IDENTITY_CHANGED")
        if st.st_uid == os.getuid():
            need(name not in self.gone, "PROCESS_REVIEW_IDENTITY_CHANGED")
            self.directories[name] = exact
        return exact

    def entries(self):
        current = set()
        for name in os.listdir(self.fd):
            if not name.isascii() or not name.isdecimal() or int(name) == os.getpid():
                continue
            try:
                st = os.stat(name, dir_fd=self.fd, follow_symlinks=False)
            except FileNotFoundError:
                continue
            self.observe(name, st)
            if self.ordinary:
                # Nondumpable same-user tasks may have root-owned proc
                # directories. Directory ownership alone cannot exclude them.
                try:
                    with proc_subdirectory(self.fd, (name,)) as fd:
                        status = read_proc_text(fd, "status")
                        match = re.search(r"^Uid:[ \t]+([0-9]+)[ \t]+([0-9]+)[ \t]+([0-9]+)[ \t]+([0-9]+)$",
                                          status, re.MULTILINE)
                        need(match is not None, "PROCESS_CHECK_UNAVAILABLE")
                        ours = os.getuid() in map(int, match.groups())
                        need(not ours or st.st_uid == os.getuid(), "PROCESS_CHECK_UNAVAILABLE")
                        need(identity(os.fstat(fd)) == identity(st), "PROCESS_CHECK_UNAVAILABLE")
                except FileNotFoundError:
                    # Accept only a genuinely vanished entry. A partial
                    # credential failure for a still-live task is a HOLD.
                    try:
                        os.stat(name, dir_fd=self.fd, follow_symlinks=False)
                    except FileNotFoundError:
                        continue
                    raise Hold("PROCESS_CHECK_UNAVAILABLE") from None
            if st.st_uid == os.getuid():
                current.add(name)
        # Exits are normal; a PID already observed and then absent may not
        # silently reappear under that name, even if procfs recycles an inode.
        self.gone.update(set(self.directories) - current)
        return [self.root / name for name in sorted(current)]

    @contextmanager
    def process_fd(self, proc):
        need(proc.parent == self.root and proc.name.isascii() and proc.name.isdecimal(),
             "PROCESS_CHECK_UNAVAILABLE")
        try:
            fd = os.open(proc.name, FIXTURE_DIR_FLAGS, dir_fd=self.fd)
        except FileNotFoundError:
            self.gone.add(proc.name)
            raise
        try:
            st = os.fstat(fd)
            expected = self.observe(proc.name, st)
            try:
                yield fd, st
            finally:
                try:
                    named = os.stat(proc.name, dir_fd=self.fd, follow_symlinks=False)
                    need(self.observe(proc.name, named) == expected and
                         self.observe(proc.name, os.fstat(fd)) == expected,
                         "PROCESS_REVIEW_IDENTITY_CHANGED")
                except FileNotFoundError:
                    self.gone.add(proc.name)
                    raise
        finally:
            os.close(fd)

    def uid(self, proc):
        with self.process_fd(proc) as (_, st):
            return st.st_uid

    def metadata(self, proc, include_cgroup):
        with self.process_fd(proc) as (fd, st):
            need(st.st_uid == os.getuid(), "PROCESS_REVIEW_IDENTITY_CHANGED")
            observed = parse_process_stat(int(proc.name), read_proc_text(fd, "stat"),
                read_proc_text(fd, "comm").removesuffix("\n"), st.st_uid)
            if include_cgroup:
                observed = with_process_cgroup(observed, read_proc_text(fd, "cgroup").removesuffix("\n"))
            exact = {k: v for k, v in observed.items() if k != "state"}
            previous = self.metadata_seen.setdefault(proc.name, exact)
            need(all(exact.get(k, v) == v for k, v in previous.items()),
                 "PROCESS_REVIEW_IDENTITY_CHANGED")
            previous.update(exact)
            return observed

    def comm(self, proc):
        return self.metadata(proc, False)["comm"]

    def stat(self, proc):
        return self.metadata(proc, False)

    def identity(self, proc):
        return self.metadata(proc, True)

    def link(self, proc, item):
        need(item in ("cwd", "exe"), "PROCESS_CHECK_UNAVAILABLE")
        with self.process_fd(proc) as (fd, st):
            need(st.st_uid == os.getuid(), "PROCESS_REVIEW_IDENTITY_CHANGED")
            path = Path(os.readlink(item, dir_fd=fd))
            need(path.is_absolute() and ".." not in path.parts, "PROCESS_CHECK_UNAVAILABLE")
            return path


    def check_references(self, paths, proc):
        """Only compare filesystem references in memory; never log a PID or path."""
        with self.process_fd(proc) as (fd, st):
            need(st.st_uid == os.getuid(), "PROCESS_CHECK_UNAVAILABLE")
            # A different root/mount namespace could present an alias of the
            # target instead of the path we compare. Treat it as unknown.
            with proc_subdirectory(self.fd, (str(os.getpid()), "ns")) as own_ns:
                with proc_subdirectory(fd, ("ns",)) as other_ns:
                    need(os.readlink("mnt", dir_fd=own_ns) ==
                         os.readlink("mnt", dir_fd=other_ns), "PROCESS_CHECK_UNAVAILABLE")
            with proc_subdirectory(self.fd, (str(os.getpid()),)) as own_fd:
                need(identity(os.stat("root", dir_fd=own_fd)) ==
                     identity(os.stat("root", dir_fd=fd)), "PROCESS_CHECK_UNAVAILABLE")
            with proc_subdirectory(fd, ("fd",)) as links:
                names = os.listdir(links)
                need(len(names) <= 4096 and all(n.isascii() and n.isdecimal() for n in names),
                     "PROCESS_CHECK_UNAVAILABLE")
                for name in names:
                    observed = os.readlink(name, dir_fd=links)
                    if observed.startswith("/"):
                        need(".." not in Path(observed).parts, "PROCESS_CHECK_UNAVAILABLE")
                        need(not reviewed_relevant_path(paths, Path(observed)),
                             "RELEVANT_PROCESS_ACTIVE")
                    else:
                        # Kernel anonymous handles are not filesystem paths.
                        need(observed.startswith(("socket:[", "pipe:[", "anon_inode:")),
                             "PROCESS_CHECK_UNAVAILABLE")
                need(set(os.listdir(links)) == set(names), "PROCESS_CHECK_UNAVAILABLE")
            # A mapped build artifact can remain live after its fd is closed.
            # Bounds or unavailable maps fail closed rather than assume idle.
            for line in read_proc_text(fd, "maps", maximum=4 * 1024 * 1024).splitlines():
                fields = line.split(None, 5)
                need(len(fields) >= 5, "PROCESS_CHECK_UNAVAILABLE")
                if len(fields) == 6 and fields[5].startswith("/"):
                    need(".." not in Path(fields[5]).parts, "PROCESS_CHECK_UNAVAILABLE")
                    need(not reviewed_relevant_path(paths, Path(fields[5])),
                         "RELEVANT_PROCESS_ACTIVE")
                elif len(fields) == 6:
                    need(fields[5].startswith("["), "PROCESS_CHECK_UNAVAILABLE")


def verify_reviewed_identities(backend, proofs, reader):
    """Every listed identity still matches, even with both links readable."""
    fields = ("pid", "uid", "ppid", "start_ticks", "comm", "cgroup")
    for pid, proof in proofs.items():
        need(pid != os.getpid(), "PROCESS_REVIEW_IDENTITY_CHANGED")
        proc = reader.root / str(pid)
        observed = reader.identity(proc)
        need(all(observed[k] == proof[k] for k in fields), "PROCESS_REVIEW_IDENTITY_CHANGED")
        need(observed["comm"] not in BUILD_OR_EDITOR_COMM, "COMPETING_BUILD_OR_EDITOR")
        backend.verify_fixture_process_scope(proof)
        after = reader.identity(proc)
        need(all(after[k] == observed[k] for k in fields), "PROCESS_REVIEW_IDENTITY_CHANGED")


def final_reviewed_paths(paths, proofs, reader, used, *, check_references=None):
    """After the last unit query, recheck identity and both links, including new tasks."""
    listed = {reader.root / str(pid) for pid in proofs}

    def entries():
        return {proc for proc in reader.entries() if proc.name.isascii() and
                proc.name.isdecimal() and int(proc.name) != os.getpid()}

    checked = set()
    pending = entries() | listed
    # A transient systemctl child or an unrelated process may exit. Evaluate
    # fresh entries rather than require a static global PID set; bound churn.
    for _ in range(3):
        for proc in sorted(pending):
            checked.add(proc)
            proof = proofs.get(int(proc.name))
            try:
                if reader.uid(proc) != os.getuid():
                    need(proof is None, "PROCESS_REVIEW_IDENTITY_CHANGED")
                    continue
                before = reader.identity(proc) if proof is not None else reader.stat(proc)
                need(before["comm"] not in BUILD_OR_EDITOR_COMM, "COMPETING_BUILD_OR_EDITOR")
                fields = ("pid", "uid", "ppid", "start_ticks", "comm", "cgroup") if proof is not None else (
                    "pid", "uid", "ppid", "start_ticks", "comm")
                if proof is not None:
                    need(all(before[k] == proof[k] for k in fields), "PROCESS_REVIEW_IDENTITY_CHANGED")
                denied = missing = False
                for item in ("cwd", "exe"):
                    try:
                        path = reader.link(proc, item)
                        need(not reviewed_relevant_path(paths, path), "RELEVANT_PROCESS_ACTIVE")
                    except PermissionError:
                        denied = True
                    except FileNotFoundError:
                        missing = True
                if check_references is not None and not (missing or denied):
                    check_references(paths, proc)
                after = reader.identity(proc) if proof is not None else reader.stat(proc)
                need(all(before[k] == after[k] for k in fields), "PROCESS_REVIEW_IDENTITY_CHANGED")
                if missing:
                    need(not denied and before["state"] == after["state"] == "Z", "PROCESS_CHECK_UNAVAILABLE")
                elif denied:
                    need(proof is not None, "PROCESS_CHECK_UNAVAILABLE")
                    used.add(before["pid"])
            except FileNotFoundError:
                need(proof is None, "PROCESS_REVIEW_IDENTITY_CHANGED")
                try:
                    reader.uid(proc)
                except FileNotFoundError:
                    continue
                raise Hold("PROCESS_CHECK_UNAVAILABLE") from None
        current = entries()
        need(listed <= current, "PROCESS_REVIEW_IDENTITY_CHANGED")
        pending = current - checked
        if not pending:
            return
    raise Hold("PROCESS_CHECK_UNAVAILABLE")


def reviewed_process_scan_with_reader(backend, paths, proofs, reader, check_live, final_context):
    """Shared #410/#417 scan for an exact already-consumed review, never a grant.

    Unit membership is not evidence against uncooperative absolute-path or open
    FD access. Check readable paths even on exact reviewed identities, and fail
    closed on detected changes. Successful scan is an observation, not a lock.
    """
    used = set()
    try:
        check_live()
        verify_reviewed_identities(backend, proofs, reader)
        check_live()
        reason = backend._reviewed_process_hold(paths, proofs, reader, used)
        need(reason is None, reason)
        check_live()
        # Keep this reader and its identity history pinned across potentially
        # slow final source/ref/receipt/space checks. The last unit and path
        # observations must follow those checks, not precede remote I/O.
        final_context()
        verify_reviewed_identities(backend, proofs, reader)
        check_live()
        final_reviewed_paths(paths, proofs, reader, used)
        check_live()
        # Only this private set crosses into the attempt; public result counts
        # distinct reviewed exceptions over both report scans.
        return frozenset(used)
    except (OSError, ValueError, TypeError, KeyError, UnicodeError):
        raise Hold("PROCESS_CHECK_UNAVAILABLE") from None


class FixtureProcessReviewAttempt:
    """One consumed scoped synthetic operation; no lease or report mutation."""

    def __init__(self, backend, uses, envelope, digest, binding, paths, initial_clock,
                 binding_reader, clock_reader, record, proc_identity):
        self.backend, self.uses, self.envelope, self.digest = backend, uses, envelope, digest
        self.envelope_digest = sha(canonical(envelope))
        self.binding, self.paths = canonical(binding), paths
        self.last_clock = initial_clock
        self.binding_reader, self.clock_reader = binding_reader, clock_reader
        self.record, self.proc_identity = strict_json(canonical(record)), proc_identity
        self.fixture_root, self.fixture_proc = backend.root, backend._fixture_proc_root
        self.remaining = 2 if binding["operation"] == "report" else 1

    def live(self):
        need(self.remaining > 0, "PROCESS_REVIEW_ATTEMPT_CLOSED")
        need(sha(canonical(self.envelope)) == self.envelope_digest, "PROCESS_REVIEW_ENVELOPE_CHANGED")
        need(canonical(self.binding_reader()) == self.binding, "PROCESS_REVIEW_BINDING_CHANGED")
        need(self.envelope["nonce"] not in self.uses.revoked, "PROCESS_REVIEW_REVOKED")
        need(self.uses.consumed.get(self.envelope["nonce"]) == self.digest,
             "PROCESS_REVIEW_NOT_CONSUMED")
        wall, boot = self.clock_reader()
        need(integer(wall) and integer(boot) and
             wall >= self.last_clock[0] and boot >= self.last_clock[1] and
             self.envelope["issued_at"] <= wall < self.envelope["expires_at"] and
             self.envelope["issued_boot_ns"] <= boot < self.envelope["expires_boot_ns"],
             "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED")
        self.last_clock = wall, boot
        need(self.backend.fixture_process_proofs_sha256 ==
             sha(canonical(sorted(self.envelope["processes"], key=lambda p: p["pid"]))),
             "PROCESS_REVIEW_PROOFS_CHANGED")

    def verify_listed(self, reader):
        verify_reviewed_identities(self.backend, self.backend._fixture_process_proofs, reader)

    def final_paths(self, reader):
        final_reviewed_paths(self.paths, self.backend._fixture_process_proofs,
                             reader, self.backend.fixture_process_proofs_used)

    def scan(self):
        """Recheck current scope and expiration before/after each actual fixture scan.

        The existing fixture predicate always inspects readable relevant paths
        and unreviewed processes. Success is only process evidence, not ELIGIBLE.
        """
        try:
            need(self.backend.root == self.fixture_root and self.backend._fixture_proc_root == self.fixture_proc,
                 "PROCESS_REVIEW_FIXTURE_PATH_UNAVAILABLE")
            need(fixture_review_scope(self.backend, self.record) == self.proc_identity,
                 "PROCESS_REVIEW_FIXTURE_PROCESSES_CHANGED")
            self.live()
            with fixture_directory(self.backend.root, self.backend._fixture_proc_root.relative_to(self.backend.root)) as fd:
                need(identity(os.fstat(fd)) == self.proc_identity, "PROCESS_REVIEW_FIXTURE_PROCESSES_CHANGED")
                reader = ScopedFixtureProcReader(self.backend._fixture_proc_root, fd)
                self.verify_listed(reader)
                self.live()  # even expensive preverification cannot admit an expired review
                reason = self.backend.fixture_process_hold(self.paths, reader=reader)
                need(reason is None, reason)
                self.verify_listed(reader)
                self.final_paths(reader)
            need(self.backend.root == self.fixture_root and self.backend._fixture_proc_root == self.fixture_proc,
                 "PROCESS_REVIEW_FIXTURE_PATH_UNAVAILABLE")
            need(fixture_review_scope(self.backend, self.record) == self.proc_identity,
                 "PROCESS_REVIEW_FIXTURE_PROCESSES_CHANGED")
            self.live()
            self.remaining -= 1
            return {"status": "PROCESS_CLEAR_FIXTURE", "remaining_scans": self.remaining,
                    "review_sha256": self.digest,
                    "used_count": len(self.backend.fixture_process_proofs_used)}
        except (Hold, OSError, ValueError, TypeError, KeyError, UnicodeError) as error:
            self.remaining = 0
            return {"status": "HOLD", "reason": str(error) if isinstance(error, Hold) else
                    "PROCESS_CHECK_UNAVAILABLE", "review_sha256": self.digest}


def decode_process_review(raw, approved_sha256, schema):
    """No live fact is learned from these independently reviewed private bytes."""
    need(isinstance(raw, bytes) and 0 < len(raw) <= MAX_METADATA and
         valid_hex(approved_sha256, HEX64) and sha(raw) == approved_sha256,
         "PROCESS_REVIEW_DIGEST_MISMATCH")
    env = strict_json(raw)
    need(isinstance(env, dict) and set(env) ==
         {"schema", "nonce", "binding", "issued_at", "expires_at", "issued_boot_ns",
          "expires_boot_ns", "processes", "reviewed_reasons"} and env["schema"] == schema and
         valid_hex(env["nonce"], ID), "INVALID_PROCESS_REVIEW")
    return env


def validate_review_payload(env, record, current, wall, boot):
    """Check exact scope, dual clock, and private reviewed identities, not authority."""
    need(isinstance(record, dict) and valid_hex(record.get("id"), ID), "INVALID_REGISTRY_RECORD")
    validate_record(record, record["id"])
    validate_process_review_binding(current, record)
    validate_process_review_binding(env["binding"], record)
    need(canonical(env["binding"]) == canonical(current), "PROCESS_REVIEW_BINDING_MISMATCH")
    need(all(integer(env[k]) for k in ("issued_at", "expires_at", "issued_boot_ns", "expires_boot_ns")) and
         integer(wall) and integer(boot) and env["issued_at"] <= wall < env["expires_at"] and
         env["issued_boot_ns"] <= boot < env["expires_boot_ns"] and
         0 < env["expires_at"] - env["issued_at"] <= PROCESS_REVIEW_TTL and
         0 < env["expires_boot_ns"] - env["issued_boot_ns"] <= PROCESS_REVIEW_TTL * 10**9,
         "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED")
    proofs = validate_process_proofs(env["processes"])
    need(bool(proofs), "PROCESS_REVIEW_PROOFS_MISMATCH")
    reasons = env["reviewed_reasons"]
    # A separate reviewer, not this parser, judges each process's irrelevance.
    # These private reasons are included in the exact reviewed byte digest.
    need(isinstance(reasons, list) and len(reasons) == len(proofs) and
         all(isinstance(r, dict) and set(r) == {"pid", "reason"} and
             integer(r["pid"], 1) and isinstance(r["reason"], str) and
             8 <= len(r["reason"]) <= 256 and all(c.isprintable() for c in r["reason"]) and
             r["reason"].strip() == r["reason"] for r in reasons) and
         {r["pid"] for r in reasons} == set(proofs), "PROCESS_REVIEW_MISSING_INDEPENDENT_REASON")
    return proofs


def open_fixture_process_review(backend, record, raw, approved_sha256, binding, clock, uses):
    """Admit exact privately reviewed bytes for an isolated fixture operation.

    `binding` and `clock` are trusted fixture callbacks, never values supplied
    by the envelope. The production CLI does not call this function.
    """
    fixture_review_capability(backend)
    need(isinstance(uses, FixtureProcessReviewUses), "INVALID_PROCESS_REVIEW_USES")
    env = decode_process_review(raw, approved_sha256, PROCESS_REVIEW_SCHEMA)
    # Exact digest + known schema and nonce were approved. Burn the nonce
    # before checking live scope/time/reasons, including a pre-scan HOLD.
    uses.consume(env["nonce"], approved_sha256)
    current = binding()
    wall, boot = clock()
    proofs = validate_review_payload(env, record, current, wall, boot)
    need(backend.fixture_process_proofs_sha256 ==
         sha(canonical([proofs[pid] for pid in sorted(proofs)])), "PROCESS_REVIEW_PROOFS_MISMATCH")
    # Paths are derived from the bound record, not a caller-supplied list.
    wt, dst = path_scope(record["worktree"], record["target"], record["manifest"])
    # A separate
    # attempt needs a distinct, reviewed nonce; report's second scan uses this
    # same object before expiration. No live registry update is attempted here.
    need(not backend.fixture_process_proofs_used, "PROCESS_REVIEW_FIXTURE_BACKEND_ALREADY_USED")
    proc_identity = fixture_review_scope(backend, record)
    return FixtureProcessReviewAttempt(backend, uses, env, approved_sha256, current,
                                       [backend.root / wt, backend.root / dst], (wall, boot), binding, clock,
                                       record, proc_identity)


def public_receipt(record, pr_head, rating, recipe, files):
    need(integer(rating, 1) and rating <= 4, "RECOVERABILITY_UNPROVEN")
    # This is a description, never code to execute. Use a short command/recipe
    # without host paths, URLs, or control characters. Public review is still needed.
    need(safe_recipe(recipe), "UNSAFE_OR_MISSING_RECIPE")
    validate_files(files, record)
    return {"schema": "bdrpg-generated-receipt-v1", "id": record["id"],
            "epoch": record["epoch"], "pr": record["pr"], "pr_head": pr_head,
            "target_commitment": target_commitment(record),
            "source": {k: record["source"][k] for k in ("head", "tree", "parents", "pin")},
            "manifest": record["manifest"], "manifest_sha256": record["manifest_sha256"],
            "profile": record["profile"], "role": record["role"],
            "producer_sha256": record["seal"]["producer_sha256"],
            "recoverability": rating, "recipe": recipe, "files": files}


def verified_receipt(backend, record, worktree, proof, current_pr):
    need(proof["ref"] in BRANCHES and valid_hex(proof["pin"], HEX40) and
         valid_hex(proof["sha256"], HEX64), "INVALID_EVIDENCE_PIN")
    path = allowed_evidence_path(proof["path"], record["pr"], proof["ref"])
    tip = backend.ref(proof["ref"])
    need(valid_hex(tip, HEX40) and backend.ancestor(worktree, proof["pin"], tip),
         "EVIDENCE_NOT_ON_PROTECTED_REF")
    raw = backend.evidence_file(worktree, proof["pin"], path)
    need(sha(raw) == proof["sha256"], "EVIDENCE_RECEIPT_HASH_MISMATCH")
    receipt = strict_json(raw)
    need(isinstance(receipt, dict), "INVALID_EVIDENCE_RECEIPT")
    expected = public_receipt(record, current_pr["head"]["sha"],
                              receipt.get("recoverability"), receipt.get("recipe"),
                              receipt.get("files"))
    need(receipt == expected, "RECEIPT_BINDING_MISMATCH")
    validate_files(receipt["files"], record, proof["ref"])
    for item in receipt["files"]:
        need(item["path"] != path, "SELF_REFERENCING_RECEIPT")
        raw = backend.evidence_file(worktree, proof["pin"], item["path"])
        need(sha(raw) == item["sha256"], "DURABLE_EVIDENCE_HASH_MISMATCH")
        if item["sha256"] == record["seal"]["producer_sha256"]:
            verify_producer(raw, record)
    # Recheck the live protected tip after fetching; no stale pin assumption.
    need(backend.ref(proof["ref"]) == tip, "PROTECTED_REF_MOVED_DURING_CHECK")
    return receipt, tip


def source_recoverable(backend, record, worktree, pr, master):
    merge = pr["merge_commit_sha"]
    head = pr["head"]["sha"]
    need(valid_hex(merge, HEX40) and valid_hex(master, HEX40) and
         backend.ancestor(worktree, merge, master), "MERGE_NOT_ON_LIVE_MASTER")
    # Direct ancestors of a durable tip are reproducible. For a detached GitHub
    # test merge, accept only the exact public-tree equivalent with both parents
    # independently recoverable (no guessed docs-only equivalence).
    def public(commit):
        return any(backend.ancestor(worktree, commit, tip) for tip in (master, head, merge))

    for commit in set(record["source"]["reflog"]) | {record["source"]["head"]}:
        if public(commit):
            continue
        info = backend.commit(worktree, commit)
        parents = info["parents"]
        need(len(parents) == 2 and backend.ancestor(worktree, parents[0], master) and
             backend.ancestor(worktree, parents[1], head) and
             (info["tree"] == backend.commit(worktree, parents[1])["tree"] or
              info["tree"] == backend.commit(worktree, merge)["tree"]),
             "UNPUBLISHED_SOURCE_OR_REFLOG")


def valid_identity(value):
    return isinstance(value, list) and len(value) == 2 and all(integer(v) for v in value)


def validate_record(record, record_id):
    keys = {"id", "worktree", "target", "manifest", "manifest_sha256", "toolchain_sha256",
            "profile", "role", "pr", "baseline_group", "created_at", "epoch", "epoch_started_at", "source",
            "cache_identity", "worktree_identity", "parent_identity", "lease", "seal", "handback", "hold"}
    need(isinstance(record, dict) and set(record) == keys and
         record["id"] == record_id and valid_hex(record_id, ID), "INVALID_REGISTRY_RECORD")
    path_scope(record["worktree"], record["target"], record["manifest"])
    need(record["role"] in ROLES and record["profile"] in PROFILES and
         integer(record["pr"], 1) and record["pr"] != 391 and integer(record["epoch"], 1) and
         integer(record["created_at"]) and integer(record["epoch_started_at"]) and
         record["epoch_started_at"] >= record["created_at"] and
         record["lease"] in ("active", "handed-back"),
         "INVALID_REGISTRY_RECORD")
    need((record["role"] == "baseline" and isinstance(record["baseline_group"], str)
          and SLUG.fullmatch(record["baseline_group"])) or
         (record["role"] != "baseline" and record["baseline_group"] is None),
         "INVALID_BASELINE_GROUP")
    need(valid_identity(record["cache_identity"]) and valid_identity(record["parent_identity"])
         and valid_identity(record["worktree_identity"]) and valid_hex(record["manifest_sha256"], HEX64) and
         valid_hex(record["toolchain_sha256"], HEX64), "INVALID_REGISTRY_RECORD")
    need(source_facts(record["source"]) == record["source"], "INVALID_REGISTRY_RECORD")
    seal = record["seal"]
    if seal is not None:
        need(isinstance(seal, dict) and set(seal) ==
             {"identity", "profile_identity", "marker_sha256", "rustc_info_sha256",
              "metadata_sha256", "producer_sha256", "epoch", "sealed_at"},
             "INVALID_SEAL")
        need(valid_identity(seal["identity"]) and valid_identity(seal["profile_identity"]) and
             all(valid_hex(seal[k], HEX64) for k in ("marker_sha256", "rustc_info_sha256",
                                                    "metadata_sha256", "producer_sha256")) and
             integer(seal["sealed_at"]) and integer(seal["epoch"], 1) and
             seal["epoch"] <= record["epoch"] and
             (seal["epoch"] != record["epoch"] or seal["sealed_at"] >= record["epoch_started_at"]),
             "INVALID_SEAL")
    hb = record["handback"]
    if hb is not None:
        need(isinstance(hb, dict) and set(hb) ==
             {"epoch", "completed_at", "pr_head", "ref", "pin", "path", "sha256"},
             "INVALID_HANDBACK")
        need(hb["epoch"] == record["epoch"] and record["lease"] == "handed-back" and
             seal is not None and seal["epoch"] == record["epoch"] and
             integer(hb["completed_at"]) and hb["completed_at"] >= seal["sealed_at"] and
             valid_hex(hb["pr_head"], HEX40) and
             hb["ref"] in BRANCHES and valid_hex(hb["pin"], HEX40) and
             valid_hex(hb["sha256"], HEX64), "INVALID_HANDBACK")
        allowed_evidence_path(hb["path"], record["pr"], hb["ref"])
    need(record["lease"] != "handed-back" or hb is not None, "INVALID_HANDBACK")
    need(record["hold"] is None or record["hold"] in HOLDS, "INVALID_HOLD")


def valid_space(value):
    return (isinstance(value, dict) and set(value) == {
        "statfs_available_bytes", "btrfs_min_bytes", "conservative_available_bytes"}
        and integer(value["statfs_available_bytes"])
        and (value["btrfs_min_bytes"] is None or integer(value["btrfs_min_bytes"]))
        and (value["conservative_available_bytes"] is None
             or integer(value["conservative_available_bytes"]))
        and (value["conservative_available_bytes"] is None or
             value["conservative_available_bytes"] == min(
                 value["statfs_available_bytes"], value["btrfs_min_bytes"]
                 if value["btrfs_min_bytes"] is not None else value["statfs_available_bytes"])))


def validate_attempt(attempt, record):
    keys = {"id", "attempt_id", "epoch", "record_sha256", "plan_sha256", "plan",
            "stage", "reason", "created_at", "updated_at", "before", "after",
            "protection", "dryrun", "clean"}
    # Earlier draft journal receipts remain readable; only the new plan
    # format may produce an attempt with this fixture-process observation.
    need(isinstance(attempt, dict) and set(attempt) in
         (keys, keys | {"fixture_process_proof_use"},
          keys | {"fixture_process_proof_use", "manager_metadata"}) and
         attempt["id"] == record["id"] and valid_hex(attempt["attempt_id"], ID) and
         attempt["epoch"] == record["epoch"] and
         attempt["record_sha256"] == sha(canonical(record)) and
         valid_hex(attempt["plan_sha256"], HEX64) and
         attempt["stage"] in ATTEMPT_STAGES and
         isinstance(attempt["reason"], str) and
         re.fullmatch(r"[A-Z0-9_]{1,100}", attempt["reason"]) and
         integer(attempt["created_at"]) and integer(attempt["updated_at"]) and
         attempt["updated_at"] >= attempt["created_at"] and
         valid_space(attempt["before"]) and
         (attempt["after"] is None or valid_space(attempt["after"])), "INVALID_APPLY_ATTEMPT")
    plan_data = attempt["plan"]
    need(isinstance(plan_data, dict) and plan_data.get("plan_sha256") == attempt["plan_sha256"] and
         plan_data.get("record_sha256") == attempt["record_sha256"] and
         plan_data.get("epoch") == attempt["epoch"] and plan_data.get("apply_protocol") == APPLY_PROTOCOL and
         valid_hex(plan_data.get("tool_sha256"), HEX64) and
         sha(canonical({k: v for k, v in plan_data.items() if k != "plan_sha256"})) ==
         attempt["plan_sha256"], "INVALID_APPLY_PLAN")
    if "manager_policy_sha256" in plan_data:
        need(valid_hex(plan_data["manager_policy_sha256"], HEX64) and
             record["profile"] in ("dev", "release") and "manager_metadata" in attempt,
             "INVALID_MANAGER_APPLY_PLAN")
        validate_manager_metadata(attempt)
    else:
        need("manager_metadata" not in attempt, "INVALID_MANAGER_APPLY_PLAN")
    proof_use = attempt.get("fixture_process_proof_use")
    proof_hash = plan_data.get("fixture_process_proofs_sha256")
    need((proof_use is None and proof_hash is None and "fixture_process_proof_use" not in attempt) or
         (isinstance(proof_use, dict) and set(proof_use) ==
          {"approved_sha256", "used_count", "used_pid_set_sha256"} and
          valid_hex(proof_hash, HEX64) and proof_use["approved_sha256"] == proof_hash and
          integer(proof_use["used_count"]) and proof_use["used_count"] <= 128 and
          valid_hex(proof_use["used_pid_set_sha256"], HEX64)), "INVALID_FIXTURE_PROCESS_PROOF_USE")
    protect = attempt["protection"]
    need(isinstance(protect, dict) and set(protect) ==
         {"parent_chain_sha256", "selected_chain_sha256", "complement_sha256",
          "marker_sha256", "rustc_info_sha256", "paths_sha256", "files", "path_count"}
         and all(valid_hex(protect[k], HEX64) for k in protect.keys() - {"files", "path_count"})
         and integer(protect["files"], 1) and integer(protect["path_count"], protect["files"]),
         "INVALID_APPLY_PROTECTION")
    for kind in ("dryrun", "clean"):
        log = attempt[kind]
        if log is not None:
            need(isinstance(log, dict) and set(log) == {"name", "sha256", "bytes", "exit", "started"}
                 and type(log["started"]) is bool
                 and (log["started"] or (log["exit"] is None and log["bytes"] == 0))
                 and log["name"] == log_name(attempt, kind)
                 and valid_hex(log["sha256"], HEX64) and integer(log["bytes"])
                 and log["bytes"] <= MAX_CLEAN_LOG and
                 (log["exit"] is None or type(log["exit"]) is int), "INVALID_APPLY_LOG")
    if attempt["stage"] in ("DRYRUN_OK", "STARTED", "SUCCESS"):
        need(attempt["dryrun"] is not None and attempt["dryrun"]["started"] and attempt["dryrun"]["exit"] == 0,
             "INVALID_APPLY_ATTEMPT")
    if attempt["stage"] == "SUCCESS":
        need(attempt["clean"] is not None and attempt["clean"]["started"] and attempt["clean"]["exit"] == 0 and
             attempt["after"] is not None and
             integer(attempt["after"]["conservative_available_bytes"]), "INVALID_APPLY_SUCCESS")
    if attempt["stage"] == "REFUSED_PRE_APPLY":
        need(attempt["clean"] is None or not attempt["clean"]["started"], "INVALID_APPLY_ATTEMPT")


def validate_manager_metadata(attempt):
    metadata = attempt["manager_metadata"]
    need(isinstance(metadata, dict) and set(metadata) ==
         {"metadata_without_rustc_sha256", "complement_without_rustc_sha256",
          "rustc_identity", "after_dryrun_sha256", "after_clean_sha256",
          "after_clean_complement_sha256"} and
         all(valid_hex(metadata[k], HEX64) for k in
             ("metadata_without_rustc_sha256", "complement_without_rustc_sha256")) and
         isinstance(metadata["rustc_identity"], list) and len(metadata["rustc_identity"]) == 4 and
         all(integer(x) for x in metadata["rustc_identity"]) and
         all(metadata[k] is None or valid_hex(metadata[k], HEX64) for k in
             ("after_dryrun_sha256", "after_clean_sha256", "after_clean_complement_sha256")),
         "INVALID_MANAGER_METADATA")
    if attempt["stage"] in ("DRYRUN_OK", "STARTED", "SUCCESS"):
        need(metadata["after_dryrun_sha256"] is not None, "MANAGER_DRYRUN_METADATA_MISSING")
    if attempt["stage"] == "SUCCESS":
        need(metadata["after_clean_sha256"] is not None and
             metadata["after_clean_complement_sha256"] is not None, "MANAGER_CLEAN_METADATA_MISSING")


def log_name(attempt, kind):
    return f'{attempt["id"]}-{attempt["attempt_id"]}-{kind}.log'


# #418: the private grant journal is an operational opt-in, not a global
# process allowlist. Its tombstones persist even after the related lease moves.
GRANT_STAGES = ("AUTHORIZED", "CONSUMED", "REVOKED", "REFUSED")
REVIEW_FILE = re.compile(r"review-([0-9a-f]{32})\.json\Z")


def review_file_snapshot(st):
    need(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid() and st.st_nlink == 1 and
         stat.S_IMODE(st.st_mode) == 0o600 and 0 < st.st_size <= MAX_METADATA,
         "PROCESS_REVIEW_FILE_NOT_PRIVATE")
    return {"identity": identity(st), "size": st.st_size,
            "mtime_ns": st.st_mtime_ns, "ctime_ns": st.st_ctime_ns}


@contextmanager
def private_review_file(backend, name):
    """One fixed private basename; pinned FD and stable named identity per read."""
    need(isinstance(name, str) and REVIEW_FILE.fullmatch(name) is not None,
         "INVALID_PROCESS_REVIEW_FILE")
    relative = PurePosixPath(REGISTRY) / "process-reviews"
    with fixture_directory(backend.root, relative) as directory:
        directory_st = os.fstat(directory)
        need(stat.S_IMODE(directory_st.st_mode) == 0o700, "PROCESS_REVIEW_FILE_NOT_PRIVATE")
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC
        with os.fdopen(os.open(name, flags, dir_fd=directory), "rb") as handle:
            mark = {"directory": identity(directory_st),
                    **review_file_snapshot(os.fstat(handle.fileno()))}

            def read():
                # Compare the name as well as the held FD and reopened parent.
                with fixture_directory(backend.root, relative) as current:
                    st = os.fstat(current)
                    need(identity(st) == mark["directory"] and stat.S_IMODE(st.st_mode) == 0o700,
                         "PROCESS_REVIEW_FILE_CHANGED")
                expected = {k: v for k, v in mark.items() if k != "directory"}
                need(review_file_snapshot(os.fstat(handle.fileno())) == expected and
                     review_file_snapshot(os.stat(name, dir_fd=directory, follow_symlinks=False)) == expected,
                     "PROCESS_REVIEW_FILE_CHANGED")
                handle.seek(0)
                raw = handle.read(MAX_METADATA + 1)
                need(len(raw) == mark["size"] and
                     review_file_snapshot(os.fstat(handle.fileno())) == expected and
                     review_file_snapshot(os.stat(name, dir_fd=directory, follow_symlinks=False)) == expected,
                     "PROCESS_REVIEW_FILE_CHANGED")
                return raw

            yield mark, read


def validate_process_grant(grant, nonce):
    keys = {"nonce", "id", "operation", "review_sha256", "file", "file_mark", "epoch",
            "record_sha256", "target_commitment", "activation_token_sha256",
            "created_at", "updated_at", "stage", "reason"}
    need(isinstance(grant, dict) and set(grant) == keys and grant["nonce"] == nonce and
         valid_hex(nonce, ID) and valid_hex(grant["id"], ID) and
         grant["operation"] in ("handback", "report") and valid_hex(grant["review_sha256"], HEX64) and
         grant["file"] == f"review-{nonce}.json" and grant["stage"] in GRANT_STAGES and
         integer(grant["created_at"]) and integer(grant["updated_at"]) and
         isinstance(grant["reason"], str) and re.fullmatch(r"[A-Z0-9_]{1,100}", grant["reason"]),
         "INVALID_PROCESS_REVIEW_GRANT")
    need((grant["stage"] == "REFUSED" and grant["activation_token_sha256"] is None) or
         (grant["stage"] != "REFUSED" and valid_hex(grant["activation_token_sha256"], HEX64)),
         "INVALID_PROCESS_REVIEW_GRANT")
    mark = grant["file_mark"]
    need(isinstance(mark, dict) and set(mark) == {"directory", "identity", "size", "mtime_ns", "ctime_ns"} and
         valid_identity(mark["directory"]) and valid_identity(mark["identity"]) and
         integer(mark["size"], 1) and mark["size"] <= MAX_METADATA and
         integer(mark["mtime_ns"]) and integer(mark["ctime_ns"]), "INVALID_PROCESS_REVIEW_GRANT")
    need((grant["stage"] == "REFUSED" and grant["epoch"] is None and grant["record_sha256"] is None and
          grant["target_commitment"] is None) or
         (integer(grant["epoch"], 1) and valid_hex(grant["record_sha256"], HEX64) and
          valid_hex(grant["target_commitment"], HEX64)), "INVALID_PROCESS_REVIEW_GRANT")


def public_process_grant(grant):
    return {k: grant[k] for k in ("id", "epoch", "operation", "review_sha256", "stage", "reason")}


def process_grants(data):
    if data["version"] < 3:
        data["version"] = 3
        data.setdefault("attempts", {})
        data["process_reviews"] = {}
    return data["process_reviews"]


def grant_transition(backend, grant, stage, reason, save):
    grant.update(stage=stage, reason=reason, updated_at=backend.now())
    save()


def find_process_grant(data, record_id, digest, operation=None):
    matches = [g for g in (data or {}).get("process_reviews", {}).values()
               if g["id"] == record_id and g["review_sha256"] == digest and
               (operation is None or g["operation"] == operation)]
    need(len(matches) == 1, "PROCESS_REVIEW_NOT_AUTHORIZED")
    return matches[0]


def consume_process_grant(backend, data, record_id, operation, digest, activation_token, save):
    """Persist before even opening the proof or checking the current record."""
    grant = find_process_grant(data, record_id, digest, operation)
    need(grant["stage"] == "AUTHORIZED", "PROCESS_REVIEW_" + grant["stage"])
    need(valid_hex(activation_token, HEX64) and
         hmac.compare_digest(grant["activation_token_sha256"], sha(activation_token.encode("ascii"))),
         "PROCESS_REVIEW_ACTIVATION_TOKEN_INVALID")
    # Even a failing live clock/context check cannot precede the durable burn.
    # updated_at remains the last observed timestamp until the terminal receipt.
    grant.update(stage="CONSUMED", reason="ATTEMPT_STARTED")
    save()
    return grant


def validate_manager_policy(policy, records):
    need(isinstance(policy, dict) and set(policy) ==
         {"enabled_tool_sha256", "host_context_sha256", "members", "keep"}
         and all(policy[k] is None or valid_hex(policy[k], HEX64)
                 for k in ("enabled_tool_sha256", "host_context_sha256"))
         and isinstance(policy["members"], dict) and isinstance(policy["keep"], dict),
         "INVALID_MANAGER_POLICY")
    members = policy["members"]
    for record_id, disposition in members.items():
        need(record_id in records and disposition in MANAGER_DISPOSITIONS and
             records[record_id]["profile"] in ("dev", "release"), "INVALID_MANAGED_RECORD")
        if records[record_id]["role"] == "baseline":
            need(records[record_id]["profile"] == "release" and
                 records[record_id]["manifest"] == "desktop/Cargo.toml", "INVALID_MANAGED_BASELINE")
        if disposition == "baseline-replaced":
            need(records[record_id]["role"] == "baseline", "INVALID_MANAGED_BASELINE")
        if disposition != "pending":
            need(records[record_id]["lease"] == "handed-back", "INVALID_MANAGED_DISPOSITION")
        if disposition == "retire":
            need(records[record_id]["role"] != "baseline", "INVALID_MANAGED_BASELINE")
    keep = policy["keep"]
    need(set(keep) <= set(MANAGER_SLOTS) and
         all(isinstance(v, str) and members.get(v) == "kept" for v in keep.values()) and
         len(set(keep.values())) == len(keep) and
         set(keep.values()) == {rid for rid, state in members.items() if state == "kept"},
         "INVALID_MANAGER_RETENTION")
    for slot, record_id in keep.items():
        record = records[record_id]
        need(record["role"] == ("baseline" if slot == "baseline" else "build") and
             record["profile"] == "release" and record["manifest"] == "desktop/Cargo.toml",
             "INVALID_MANAGER_RETENTION")


def manager_policy(data):
    return None if data is None else data.get("manager_policy")


def manager_enabled(policy):
    return (policy is not None and
            policy["enabled_tool_sha256"] == sha(Path(__file__).read_bytes()))


def check_manager_host(backend, policy):
    """Match an independently verified host binding; never certify it here."""
    expected = policy["host_context_sha256"]
    if backend.fixture_apply_allowed():
        need(expected is None, "MANAGER_HOST_CONTEXT_MISMATCH")
        return
    need(backend.root == Path.home() / ".cache/bdrpg" and valid_hex(expected, HEX64),
         "MANAGER_HOST_CONTEXT_UNVERIFIED")
    try:
        observed = sha(canonical(backend.review_host(ordinary=True)))
    except (Hold, OSError, ValueError, UnicodeError):
        raise Hold("MANAGER_HOST_CONTEXT_UNAVAILABLE") from None
    need(observed == expected, "MANAGER_HOST_CONTEXT_CHANGED")


def set_manager_policy(backend, data, args, save):
    if args.operation == "status":
        need(args.tool_sha256 is None and args.host_context_sha256 is None,
             "MANAGER_UNEXPECTED_TOOL_REVISION")
        policy = manager_policy(data)
        result = {"status": "ENABLED" if manager_enabled(policy) else "DISABLED",
                  "policy": policy, "tool_sha256": sha(Path(__file__).read_bytes())}
        if manager_enabled(policy):
            try:
                check_manager_host(backend, policy)
            except Hold as error:
                result.update(status="HOLD", reason=str(error))
        return result
    need(data is not None, "MANAGER_REGISTRY_UNAVAILABLE")
    if args.operation == "enable":
        expected = sha(Path(__file__).read_bytes())
        need(args.tool_sha256 == expected, "MANAGER_TOOL_REVISION_REQUIRED")
        # The activating manager obtains this digest independently from the
        # trusted full-host execution environment. This tool does not emit or
        # attest its own proposed binding; absent/changed context cannot enable.
        check_manager_host(backend, {"host_context_sha256": args.host_context_sha256})
        if data["version"] < 4:
            process_grants(data)
            data["version"] = 4
            data["manager_policy"] = {"enabled_tool_sha256": None, "host_context_sha256": None,
                                      "members": {}, "keep": {}}
        data["manager_policy"].update(enabled_tool_sha256=expected,
                                      host_context_sha256=args.host_context_sha256)
    else:
        need(args.tool_sha256 is None and args.host_context_sha256 is None,
             "MANAGER_UNEXPECTED_TOOL_REVISION")
        if manager_policy(data) is None:
            return {"status": "DISABLED", "policy": None}
        data["manager_policy"]["enabled_tool_sha256"] = None
        data["manager_policy"]["host_context_sha256"] = None
    save()
    return {"status": "ENABLED" if manager_enabled(manager_policy(data)) else "DISABLED",
            "policy": manager_policy(data)}


def validate_registry(data):
    need(isinstance(data, dict) and type(data.get("version")) is int and
         ((data["version"] == 1 and set(data) == {"version", "records"}) or
          (data["version"] == 2 and set(data) == {"version", "records", "attempts"} and
           isinstance(data["attempts"], dict)) or
          (data["version"] == 3 and set(data) == {"version", "records", "attempts", "process_reviews"} and
           isinstance(data["attempts"], dict) and isinstance(data["process_reviews"], dict)) or
          (data["version"] == 4 and set(data) ==
           {"version", "records", "attempts", "process_reviews", "manager_policy"} and
           isinstance(data["attempts"], dict) and isinstance(data["process_reviews"], dict))) and
         isinstance(data["records"], dict),
         "INVALID_REGISTRY")
    targets = []
    for record_id, record in data["records"].items():
        validate_record(record, record_id)
        target = safe_rel(record["target"])
        need(not any(contains(target, old) or contains(old, target) for old in targets),
             "OVERLAPPING_REGISTRATIONS")
        targets.append(target)
    if data["version"] == 4:
        validate_manager_policy(data["manager_policy"], data["records"])
    for record_id, attempt in data.get("attempts", {}).items():
        need(record_id in data["records"], "ORPHAN_APPLY_ATTEMPT")
        validate_attempt(attempt, data["records"][record_id])
    digests, authorized = set(), set()
    for nonce, grant in data.get("process_reviews", {}).items():
        validate_process_grant(grant, nonce)
        need(grant["review_sha256"] not in digests, "DUPLICATE_PROCESS_REVIEW_DIGEST")
        digests.add(grant["review_sha256"])
        if grant["stage"] == "AUTHORIZED":
            key = (grant["id"], grant["operation"])
            need(key not in authorized, "OVERLAPPING_PROCESS_REVIEW_GRANTS")
            authorized.add(key)


@contextmanager
def registry(backend, create=False):
    directory = backend.root / REGISTRY
    if not os.path.lexists(directory):
        if not create:
            yield None, None
            return
        # Cache root must already exist and be safe; registration is the sole
        # explicit opt-in, and does not provision arbitrary parents.
        for parent in reversed(backend.root.parents):
            need(stat.S_ISDIR(parent.lstat().st_mode), "UNSAFE_CACHE_ROOT")
        own_dir(backend.root)
        try:
            directory.mkdir(mode=0o700)
        except FileExistsError:
            pass
    directory, st = checked_path(backend.root, REGISTRY)
    need(stat.S_IMODE(st.st_mode) == 0o700, "REGISTRY_NOT_PRIVATE")
    flags = os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC
    if create:
        flags |= os.O_CREAT
    fd = os.open(directory / "lock", flags, 0o600)
    try:
        st = os.fstat(fd)
        need(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid() and
             st.st_nlink == 1 and stat.S_IMODE(st.st_mode) == 0o600, "UNSAFE_REGISTRY_LOCK")
        lock_st = st
        directory_st = own_dir(directory)
        fcntl.flock(fd, fcntl.LOCK_EX)
        registry_chain = directory_chain(directory)
        path = directory / "registry.json"
        ledger_loaded = False
        persisted_sha = None

        def lock_guard():
            # Cooperative manager lock must still be the named private lock.
            current, current_st = checked_path(backend.root, REGISTRY)
            need(current == directory and identity(current_st) == identity(directory_st) and
                 stat.S_IMODE(current_st.st_mode) == 0o700 and
                 directory_chain(directory) == registry_chain, "REGISTRY_REPLACED")
            named = (directory / "lock").lstat()
            need(identity(named) == identity(lock_st) and identity(os.fstat(fd)) == identity(lock_st)
                 and stat.S_ISREG(named.st_mode) and named.st_uid == os.getuid()
                 and named.st_nlink == 1 and stat.S_IMODE(named.st_mode) == 0o600,
                 "REGISTRY_LOCK_REPLACED")
            if ledger_loaded:
                if persisted_sha is None:
                    need(not os.path.lexists(path), "REGISTRY_CHANGED_WHILE_LOCKED")
                else:
                    need(sha(own_file(path, 8 * MAX_METADATA)) == persisted_sha,
                         "REGISTRY_CHANGED_WHILE_LOCKED")

        lock_guard()
        if os.path.lexists(path):
            st = path.lstat()
            need(stat.S_IMODE(st.st_mode) == 0o600, "REGISTRY_NOT_PRIVATE")
            payload = own_file(path, 8 * MAX_METADATA)
            persisted_sha = sha(payload)
            data = strict_json(payload)
        else:
            need(create, "REGISTRY_UNAVAILABLE")
            data = {"version": 1, "records": {}}
        ledger_loaded = True
        validate_registry(data)

        def save():
            nonlocal persisted_sha
            lock_guard()
            validate_registry(data)
            payload = canonical(data) + b"\n"
            need(len(payload) <= 8 * MAX_METADATA, "REGISTRY_TOO_LARGE")
            fd_tmp, filename = tempfile.mkstemp(prefix=".registry-", dir=directory)
            try:
                with os.fdopen(fd_tmp, "wb") as handle:
                    handle.write(payload)
                    handle.flush()
                    os.fsync(handle.fileno())
                os.replace(filename, path)
                dir_fd = os.open(directory, os.O_DIRECTORY | os.O_NOFOLLOW)
                try:
                    os.fsync(dir_fd)
                finally:
                    os.close(dir_fd)
                persisted_sha = sha(payload)
            finally:
                if os.path.lexists(filename):
                    os.unlink(filename)  # only our private temporary ledger file
        save.lock_guard = lock_guard
        yield data, save
    finally:
        os.close(fd)


@contextmanager
def manager_slot(backend):
    """One cooperative slot: take this before the registry lock.

    A competing manager build or sweep does not wait or start another command.
    An ordinary process check remains mandatory for each deletion, since the
    owner's other tools need not participate in this cooperative lock.
    """
    directory, directory_st = checked_path(backend.root, REGISTRY)
    need(stat.S_IMODE(directory_st.st_mode) == 0o700, "REGISTRY_NOT_PRIVATE")
    chain = directory_chain(directory)
    path = directory / "manager-slot"
    fd = os.open(path, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC,
                 0o600)
    try:
        st = os.fstat(fd)
        need(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid() and st.st_nlink == 1 and
             stat.S_IMODE(st.st_mode) == 0o600, "UNSAFE_MANAGER_SLOT")
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise Hold("MANAGER_SLOT_BUSY") from None

        def guard():
            named = path.lstat()
            need(directory_chain(directory) == chain and
                 identity(named) == identity(st) == identity(os.fstat(fd)) and
                 stat.S_ISREG(named.st_mode) and named.st_uid == os.getuid() and
                 named.st_nlink == 1 and stat.S_IMODE(named.st_mode) == 0o600,
                 "MANAGER_SLOT_CHANGED")

        guard()
        yield guard, fd
    finally:
        os.close(fd)


def register(backend, args, data):
    wt, dst = path_scope(args.worktree, args.target, args.manifest)
    need(integer(args.pr, 1) and args.pr != 391, "PROTECTED_OR_INVALID_PR")
    need((args.role == "baseline" and args.baseline_group and
          SLUG.fullmatch(args.baseline_group)) or
         (args.role != "baseline" and args.baseline_group is None), "INVALID_BASELINE_GROUP")
    for old in data["records"].values():
        path = safe_rel(old["target"])
        need(not contains(path, dst) and not contains(dst, path), "OVERLAPPING_REGISTRATION")
    worktree, wt_st = checked_path(backend.root, str(wt))
    parent, parent_st = checked_path(backend.root, str(dst.parent))
    need(not os.path.lexists(backend.root / dst), "LEGACY_OR_EXISTING_TARGET")
    if args.manifest.startswith("desktop/"):
        own_dir(worktree / "desktop")
    source = source_facts(backend.source(worktree))
    pr_facts(backend, args.pr)
    created = backend.now()
    record = {"id": uuid.uuid4().hex, "worktree": str(wt), "target": str(dst),
              "manifest": args.manifest, "manifest_sha256": sha(own_file(worktree / args.manifest)),
              "toolchain_sha256": sha(own_file(worktree / "rust-toolchain.toml")),
              "profile": args.profile, "role": args.role, "pr": args.pr,
              "baseline_group": args.baseline_group, "created_at": created, "epoch": 1,
              "epoch_started_at": created,
              "source": source, "cache_identity": identity(own_dir(backend.root)),
              "worktree_identity": identity(wt_st), "parent_identity": identity(parent_st), "lease": "active", "seal": None,
              "hold": None, "handback": None}
    check_source(backend, record)
    need(not os.path.lexists(backend.root / dst), "TARGET_APPEARED_DURING_REGISTRATION")
    if getattr(args, "managed", False):
        policy = manager_policy(data)
        need(manager_enabled(policy), "MANAGER_POLICY_DISABLED")
        check_manager_host(backend, policy)
        need(record["profile"] in ("dev", "release"), "MANAGER_PROFILE_REQUIRED")
        if record["role"] == "baseline":
            need(record["profile"] == "release" and record["manifest"] == "desktop/Cargo.toml",
                 "INVALID_MANAGED_BASELINE")
        policy["members"][record["id"]] = "pending"
    data["records"][record["id"]] = record
    return record


def active_sealed(record):
    need(record["hold"] is None, "PERSISTENT_HOLD")
    need(record["lease"] == "active", "LEASE_NOT_ACTIVE")
    need(record["seal"] is not None and record["seal"]["epoch"] == record["epoch"],
         "UNSEALED_GENERATION")


def check_seal(backend, record, state=None):
    current = target_state(backend, record) if state is None else state
    need(current is not None, "TARGET_ABSENT")
    fields = ("identity", "profile_identity", "marker_sha256",
              "rustc_info_sha256", "metadata_sha256")
    need(all(current[k] == record["seal"][k] for k in fields), "TARGET_CHANGED_SINCE_SEAL")


def check_apply_seal(backend, record, state, observed_seal):
    if observed_seal is None:
        check_seal(backend, record, state)
    else:
        # Only the running managed attempt may supply the separately
        # checked post-dry-run metadata snapshot. Do not rewrite the seal.
        current = target_state(backend, record) if state is None else state
        need(current == observed_seal, "TARGET_CHANGED_AFTER_DRYRUN")


def plan(backend, record, worktree, master, evidence_tip, receipt, pr, *, managed_policy=None):
    profile = {"all": [], "dev": ["--profile", "dev"], "release": ["--release"]}[record["profile"]]
    target = backend.root / record["target"]
    manifest = worktree / record["manifest"]
    toolchain_root = backend.fixture_toolchain_root or backend.root
    rustup = (str(toolchain_root / "cargo/bin/rustup") if
              backend.fixture_toolchain_root is not None or managed_policy is not None else "rustup")
    base = ["systemd-run", "--user", "--scope", "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0",
            "--", "env", "-u", "CARGO_TARGET_DIR", "-u", "CARGO_BUILD_TARGET_DIR",
            "-u", "CARGO_BUILD_BUILD_DIR", "-u", "CARGO_BUILD_TARGET",
            f"CARGO_HOME={toolchain_root / 'cargo'}", f"RUSTUP_HOME={toolchain_root / 'rustup'}",
            "CARGO_BUILD_JOBS=4", "CARGO_NET_OFFLINE=true", rustup, "run",
            record["source"]["pin"], "cargo", "clean", "--verbose", "--locked", "--offline",
            "--manifest-path", str(manifest), "--target-dir", str(target), *profile]
    exact = {"record_sha256": sha(canonical(record)), "epoch": record["epoch"],
             "master": master, "evidence_tip": evidence_tip, "receipt_sha256": record["handback"]["sha256"],
             "evidence_pin": record["handback"]["pin"], "pr_head": pr["head"]["sha"],
             "merge_commit": pr["merge_commit_sha"], "cwd": str(manifest.parent),
             "dry_run_argv": [*base, "--dry-run"], "proposed_clean_argv": base,
             "source_head": receipt["source"]["head"]}
    # A #406 report-only digest cannot authorize this execution protocol.
    if backend.live_apply is True or managed_policy is not None:
        exact["apply_protocol"] = APPLY_PROTOCOL
        exact["tool_sha256"] = sha(Path(__file__).read_bytes())
        exact["fixture_process_proofs_sha256"] = backend.fixture_process_proofs_sha256
    if managed_policy is not None:
        exact["manager_policy_sha256"] = sha(canonical(managed_policy))
    exact["plan_sha256"] = sha(canonical(exact))
    return exact


def reviewed_receipt_arguments(args, operation, *, existing=False):
    """Handback proposal comes from independent CLI receipt arguments, never review JSON."""
    digest = getattr(args, "sha256" if existing else "receipt_sha256", None)
    values = {"ref": getattr(args, "ref", None), "pin": getattr(args, "pin", None),
              "path": getattr(args, "path", None), "sha256": digest}
    if operation == "report":
        need(all(v is None for v in values.values()), "PROCESS_REVIEW_REPORT_USES_HANDBACK_RECEIPT")
        return None
    need(values["ref"] in BRANCHES and valid_hex(values["pin"], HEX40) and
         valid_hex(values["sha256"], HEX64) and isinstance(values["path"], str),
         "PROCESS_REVIEW_HANDBACK_RECEIPT_REQUIRED")
    return values


def reviewed_context(backend, data, record, operation, receipt_args):
    """All ordinary identity, protection and durable-evidence gates for proof mode.

    Handback proof mode requires a verified merged PR, unlike an ordinary
    pre-merge lease handback. No process exception is considered here.
    """
    need(record["hold"] is None and record["role"] in ("build", "control"), "PROCESS_REVIEW_PROTECTED_RECORD")
    need(not any(a["stage"] in INTERLOCK_STAGES for a in data.get("attempts", {}).values()),
         "UNRESOLVED_APPLY_ATTEMPT")
    need(record["id"] not in data.get("attempts", {}), "PROCESS_REVIEW_APPLY_ATTEMPT_EXISTS")
    need(not any(r["lease"] == "active" for r in data["records"].values() if r["id"] != record["id"]),
         "OTHER_ACTIVE_LEASE")
    if operation == "handback":
        active_sealed(record)
    else:
        need(operation == "report" and record["lease"] == "handed-back" and record["handback"] is not None,
             "PROCESS_REVIEW_WRONG_LEASE")
    worktree = check_source(backend, record)
    check_seal(backend, record)
    native = backend.root / record["target"] / "release/bdrpg-editor"
    need(record["profile"] == "dev" or not os.path.lexists(native), "KEEP_NATIVE_RELEASE_EXECUTABLE")
    pr = pr_facts(backend, record["pr"])
    need(pr["state"] == "closed" and pr["merged"], "PR_NOT_MERGED")
    master = backend.ref("master")
    source_recoverable(backend, record, worktree, pr, master)
    proof = ({"epoch": record["epoch"], "completed_at": backend.now(), "pr_head": pr["head"]["sha"],
              **receipt_args} if operation == "handback" else record["handback"])
    receipt, evidence_tip = verified_receipt(backend, record, worktree, proof, pr)
    need(backend.ref("master") == master and backend.ref(proof["ref"]) == evidence_tip and
         pr_facts(backend, record["pr"]) == pr, "LIVE_REFS_CHANGED_DURING_CHECK")
    check_source(backend, record)
    check_seal(backend, record)
    free = backend.free_space()
    need(valid_space(free) and integer(free["conservative_available_bytes"], FLOOR), "FREE_SPACE_GUARD_UNAVAILABLE")
    host = backend.review_host()
    need(isinstance(host, dict) and set(host) == {"boot_id", "pid_namespace", "uid"} and
         integer(host["uid"]) and host["uid"] == os.getuid(), "PROCESS_REVIEW_HOST_IDENTITY_UNAVAILABLE")
    binding = process_review_binding(record, operation, pr, master, evidence_tip, proof,
                                     host["boot_id"], host["pid_namespace"])
    return {"binding": binding, "proof": proof, "worktree": worktree, "receipt": receipt, "free": free}


def authorize_process_review(backend, data, args, save):
    """Explicit manager attestation of owner's approval; never scans processes."""
    need(args.confirm and valid_hex(args.sha256, HEX64) and data is not None,
         "PROCESS_REVIEW_CONFIRMATION_REQUIRED")
    with private_review_file(backend, args.proof) as (mark, read):
        raw = read()
        env = decode_process_review(raw, args.sha256, LIVE_PROCESS_REVIEW_SCHEMA)
        grants = process_grants(data)
        nonce = env["nonce"]
        need(nonce not in grants and not any(g["review_sha256"] == args.sha256 for g in grants.values()),
             "PROCESS_REVIEW_ALREADY_RECORDED")
        record = data["records"].get(args.id)
        # Even an exact reviewed approval rejected on later live facts gets a
        # permanent refusal tombstone. A crash before AUTHORIZED is not a grant.
        when = backend.now()
        grant = {"nonce": nonce, "id": args.id, "operation": args.operation,
                 "review_sha256": args.sha256, "file": f"review-{nonce}.json", "file_mark": mark,
                 "epoch": None if record is None else record["epoch"],
                 "record_sha256": None if record is None else sha(canonical(record)),
                 "target_commitment": None if record is None else target_commitment(record),
                 "activation_token_sha256": None,
                 "created_at": when, "updated_at": when, "stage": "REFUSED",
                 "reason": "AUTHORIZATION_NOT_COMPLETED"}
        grants[nonce] = grant
        save()
        try:
            need(args.proof == grant["file"], "PROCESS_REVIEW_FILE_NAME_MISMATCH")
            need(record is not None, "UNKNOWN_REGISTRATION")
            need(not any(g["stage"] == "AUTHORIZED" and g["id"] == args.id and g["operation"] == args.operation
                         for g in grants.values()), "OVERLAPPING_PROCESS_REVIEW_GRANTS")
            context = reviewed_context(backend, data, record, args.operation,
                                       reviewed_receipt_arguments(args, args.operation))
            wall, boot = backend.review_clock()
            validate_review_payload(env, record, context["binding"], wall, boot)
            need(read() == raw, "PROCESS_REVIEW_FILE_CHANGED")
            # A failed fsync after rename may leave AUTHORIZED visible. An
            # unreturned random activation token makes that grant unusable.
            # Never persist the plaintext or include it in public receipts.
            activation_token = secrets.token_hex(32)
            grant["activation_token_sha256"] = sha(activation_token.encode("ascii"))
            grant_transition(backend, grant, "AUTHORIZED", "OWNER_REVIEW_ATTESTED", save)
        except (Hold, OSError, ValueError, UnicodeError, KeyError, TypeError) as error:
            reason = str(error) if isinstance(error, Hold) else "PROCESS_REVIEW_AUTHORIZATION_FAILED"
            if not re.fullmatch(r"[A-Z0-9_]{1,100}", reason):
                reason = "PROCESS_REVIEW_AUTHORIZATION_FAILED"
            # If the AUTHORIZED save itself failed, the earlier REFUSED result
            # or the new authorization hash may be visible. No token was
            # returned; do not rewrite uncertain durable state.
            if grant["stage"] == "REFUSED":
                grant["activation_token_sha256"] = None
                grant_transition(backend, grant, "REFUSED", reason, save)
            raise
        # This *private* one-use capability is emitted only after the complete
        # authorization save (including directory fsync) returned successfully.
        return {**public_process_grant(grant), "activation_token": activation_token}


class LiveReviewedAttempt:
    """Private exact consumed proof for one actual handback or one exact report."""

    def __init__(self, backend, data, record, grant, raw, read, receipt_args, save):
        self.backend, self.record, self.data, self.grant = backend, record, data, grant
        self.raw, self.read, self.receipt_args, self.save = raw, read, receipt_args, save
        self.operation = grant["operation"]
        self.remaining = 1 if self.operation == "handback" else 2
        self.used_processes = set()
        self.env = decode_process_review(raw, grant["review_sha256"], LIVE_PROCESS_REVIEW_SCHEMA)
        need(self.env["nonce"] == grant["nonce"] and grant["stage"] == "CONSUMED" and
             record["id"] == grant["id"] and record["epoch"] == grant["epoch"] and
             sha(canonical(record)) == grant["record_sha256"] and
             target_commitment(record) == grant["target_commitment"], "PROCESS_REVIEW_RECORD_CHANGED")
        self.last_clock = backend.review_clock()
        self.context = reviewed_context(backend, data, record, self.operation, receipt_args)
        self.proofs = validate_review_payload(self.env, record, self.context["binding"], *self.last_clock)

    def check_gate(self):
        """Cheap within-scan gate; complete live context surrounds every scan."""
        self.save.lock_guard()
        need(self.grant["stage"] == "CONSUMED" and self.grant["reason"] == "ATTEMPT_STARTED" and
             self.data["process_reviews"].get(self.grant["nonce"]) is self.grant,
             "PROCESS_REVIEW_NOT_CONSUMED")
        need(self.read() == self.raw, "PROCESS_REVIEW_FILE_CHANGED")
        host = self.backend.review_host()
        bound = self.context["binding"]
        need(host == {k: bound[k] for k in ("boot_id", "pid_namespace", "uid")},
             "PROCESS_REVIEW_HOST_IDENTITY_UNAVAILABLE")
        wall, boot = self.backend.review_clock()
        need(wall >= self.last_clock[0] and boot >= self.last_clock[1], "PROCESS_REVIEW_EXPIRED_OR_CLOCK_CHANGED")
        proofs = validate_review_payload(self.env, self.record, bound, wall, boot)
        need(proofs == self.proofs, "PROCESS_REVIEW_PROOFS_CHANGED")
        self.last_clock = wall, boot
        self.save.lock_guard()

    def check_live(self):
        self.check_gate()
        context = reviewed_context(self.backend, self.data, self.record, self.operation, self.receipt_args)
        self.context = context
        self.check_gate()
        return context

    @property
    def used_count(self):
        return len(self.used_processes)

    def scan(self):
        need(self.remaining > 0, "PROCESS_REVIEW_ATTEMPT_CLOSED")
        context = self.check_live()
        try:
            used = self.backend.reviewed_process_scan([context["worktree"], self.backend.root / self.record["target"]],
                                                       self.proofs, self.check_gate, self.check_live)
            need(isinstance(used, frozenset) and used <= self.proofs.keys(),
                 "PROCESS_REVIEW_INVALID_USE_COUNT")
            self.check_gate()
        except (Hold, OSError, ValueError, UnicodeError, KeyError, TypeError):
            self.remaining = 0
            raise
        self.used_processes.update(used)
        self.remaining -= 1


def report(backend, data, args, *, own_attempt=None, process_review=None,
           managed=False, keep_check=None, observed_seal=None):
    now = backend.now()
    # A fresh host has not opted in. Do not probe even free space there.
    free = None if data is None else backend.free_space()
    rows = []
    records = {} if data is None else data["records"]
    attempts = {} if data is None else data.get("attempts", {})
    policy = manager_policy(data)
    baselines = {}
    for record in records.values():
        if record["role"] == "baseline" and record["handback"] is not None:
            key = (record["handback"]["completed_at"], record["id"])
            group = record["baseline_group"]
            baselines[group] = max(baselines.get(group, key), key)
    for record in records.values():
        if args.id and record["id"] != args.id or args.target and record["target"] != args.target:
            continue
        row = {"id": record["id"], "target": record["target"], "profile": record["profile"],
               "role": record["role"], "epoch": record["epoch"], "record_sha256": sha(canonical(record)),
               "review_due": now - (record["handback"]["completed_at"] if record["handback"]
                                    else record["created_at"]) >= 48 * 3600}
        try:
            attempt = attempts.get(record["id"])
            if attempt is not None and record["id"] != own_attempt:
                row["attempt"] = public_attempt(attempt)
                if attempt["stage"] == "SUCCESS":
                    reason = "APPLIED_RECEIPT_UNAVAILABLE"
                    try:
                        verify_completed(backend, record, attempt, check_current=False)
                        reason = "APPLIED_LATER_DRIFT"
                        postcondition(backend, record, attempt["protection"],
                                      attempt.get("manager_metadata"), replay=True)
                        rows.append({**row, "status": "ABSENT", "reason": "APPLIED"})
                    except (Hold, OSError, ValueError, UnicodeError, KeyError, TypeError) as error:
                        if not managed:
                            raise
                        # Terminal journal success is immutable; separately
                        # disclose missing receipts or drift. Neither is
                        # authority to clean that scope a second time.
                        rows.append({**row, "status": "COMPLETED", "reason": reason,
                                     "observation": str(error) if isinstance(error, Hold) else
                                                    "COMPLETION_CHECK_UNAVAILABLE"})
                else:
                    rows.append({**row, "status": "HOLD", "reason": "APPLY_" + attempt["stage"],
                                 "attempt": public_attempt(attempt)})
                continue
            need(not any(a["stage"] in INTERLOCK_STAGES for key, a in attempts.items()
                         if key != own_attempt), "UNRESOLVED_APPLY_ATTEMPT")
            need(record["hold"] is None, "PERSISTENT_" + str(record["hold"]).upper().replace("-", "_"))
            need(record["lease"] == "handed-back", "ACTIVE_LEASE")
            need(record["seal"] is not None and record["seal"]["epoch"] == record["epoch"],
                 "UNSEALED_GENERATION")
            member = policy is not None and record["id"] in policy["members"]
            if managed:
                need(manager_enabled(policy), "MANAGER_POLICY_DISABLED")
                check_manager_host(backend, policy)
                need(member, "NOT_MANAGED_NO_INSPECTION")
                if keep_check is None:
                    disposition = policy["members"][record["id"]]
                    need(disposition != "pending", "MANAGER_TERMINAL_DISPOSITION_REQUIRED")
                    need(disposition != "kept", "MANAGER_KEEP_SLOT")
                    need(disposition != "retained-unqualified", "MANAGER_RETIRED_SLOT_UNQUALIFIED")
                    need(disposition in ("retire", "baseline-replaced"), "INVALID_MANAGED_DISPOSITION")
                    if record["role"] == "baseline":
                        need(disposition == "baseline-replaced", "KEEP_MANAGED_BASELINE_UNTIL_REPLACED")
                        replacement = qualify_keep(backend, data, policy["keep"].get("baseline"),
                                                   "baseline", own_attempt=own_attempt)
                        newer_baseline(backend, record, replacement)
                else:
                    need(keep_check == record["id"] == args.id and
                         policy["members"][record["id"]] in ("pending", "kept"),
                         "MANAGER_KEEP_SCOPE_MISMATCH")
            else:
                need(not member, "MANAGER_SWEEP_REQUIRED")
            if not managed and record["role"] == "baseline":
                latest = baselines.get(record["baseline_group"]) == (
                    record["handback"]["completed_at"], record["id"])
                raise Hold("KEEP_LATEST_BASELINE" if latest else "KEEP_HISTORICAL_BASELINE")
            worktree = check_source(backend, record)
            state = target_state(backend, record, allow_absent=True)
            if state is None:
                rows.append({**row, "status": "ABSENT", "reason": "TARGET_OR_PROFILE_ABSENT"})
                continue
            check_apply_seal(backend, record, state, observed_seal)
            # Native release executables can be exact historical/baseline
            # evidence, even if misclassified as build/control. Hold them all
            # pending a separately reviewed replacement/removal disposition.
            native = backend.root / record["target"] / "release/bdrpg-editor"
            need(managed or record["profile"] == "dev" or not os.path.lexists(native),
                 "KEEP_NATIVE_RELEASE_EXECUTABLE")
            need(not any(r["lease"] == "active" for r in records.values()
                         if r["id"] != record["id"]), "OTHER_ACTIVE_LEASE")
            if process_review is None:
                scan = backend.manager_process_hold if managed else backend.process_hold
                reason = scan([worktree, backend.root / record["target"]])
                need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
            else:
                need(args.id == record["id"] == process_review.record["id"], "PROCESS_REVIEW_BINDING_MISMATCH")
                process_review.scan()
            conservative = free.get("conservative_available_bytes")
            need(integer(conservative) and conservative >= FLOOR, "FREE_SPACE_GUARD_UNAVAILABLE")
            pr = pr_facts(backend, record["pr"])
            need(pr["state"] == "closed" and pr["merged"], "PR_NOT_MERGED")
            need(pr["head"]["sha"] == record["handback"]["pr_head"], "PR_HEAD_MOVED")
            master = backend.ref("master")
            source_recoverable(backend, record, worktree, pr, master)
            receipt, evidence_tip = verified_receipt(backend, record, worktree, record["handback"], pr)
            # The report is not a reservation. Check live facts once more at the
            # end, and a future owner-approved execution must revalidate again.
            need(backend.ref("master") == master and
                 pr_facts(backend, record["pr"]) == pr, "LIVE_REFS_CHANGED_DURING_CHECK")
            check_source(backend, record)
            check_apply_seal(backend, record, None, observed_seal)
            if process_review is None:
                if not managed:
                    reason = scan([worktree, backend.root / record["target"]])
                    need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
            else:
                process_review.scan()
            if process_review is None:
                need(backend.ref(record["handback"]["ref"]) == evidence_tip and
                     backend.ref("master") == master and
                     pr_facts(backend, record["pr"]) == pr, "LIVE_REFS_CHANGED_DURING_CHECK")
                free = backend.free_space()
                conservative = free.get("conservative_available_bytes")
                need(integer(conservative) and conservative >= FLOOR, "FREE_SPACE_GUARD_UNAVAILABLE")
                if managed:
                    # No remote/free-space query after this final observation.
                    reason = scan([worktree, backend.root / record["target"]])
                    need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
            else:
                # The exact single-row reviewed report verified the full live
                # context and final space inside its second pinned scan, then
                # rechecked all process paths afterwards. No later remote query.
                need(process_review.remaining == 0, "PROCESS_REVIEW_ATTEMPT_INCOMPLETE")
                process_review.check_gate()
                free = process_review.context["free"]
            if keep_check is not None:
                row.update(status="QUALIFIED_KEEP", reason="VERIFIED_TERMINAL_KEEP",
                           merge_commit=pr["merge_commit_sha"])
            else:
                row.update(status="ELIGIBLE", reason="VERIFIED_REPORT_ONLY",
                           **plan(backend, record, worktree, master, evidence_tip, receipt, pr,
                                  managed_policy=policy if managed else None))
            if process_review is not None:
                row.update(reason="VERIFIED_REVIEWED_REPORT_ONLY",
                           process_review_sha256=process_review.grant["review_sha256"],
                           reviewed_process_count=process_review.used_count)
        except Hold as error:
            row.update(status="HOLD", reason=str(error))
        except (OSError, ValueError, UnicodeError, KeyError, TypeError):
            row.update(status="HOLD", reason="CHECK_FAILED")
        rows.append(row)
    # An earlier row's plan cannot survive a later aggregate space failure.
    # Keep diagnostic rows and record the final observed bound, but strip all
    # candidate command plans if that bound is unavailable or unsafe.
    # Reviewed reports are exact-id only; the final sample was inside their
    # pinned process scan. Keep the normal aggregate guard on all ordinary reports.
    if process_review is None and any(row["status"] in ("ELIGIBLE", "QUALIFIED_KEEP")
                                      for row in rows):
        try:
            free = backend.free_space()
        except (Hold, OSError, ValueError, TypeError):
            free = None
        conservative = free.get("conservative_available_bytes") if isinstance(free, dict) else None
        if not integer(conservative) or conservative < FLOOR:
            for row in rows:
                if row["status"] in ("ELIGIBLE", "QUALIFIED_KEEP"):
                    for key in ("master", "evidence_tip", "receipt_sha256", "evidence_pin",
                                "pr_head", "merge_commit", "cwd", "dry_run_argv",
                                "proposed_clean_argv", "source_head", "plan_sha256",
                                "apply_protocol", "tool_sha256", "fixture_process_proofs_sha256",
                                "manager_policy_sha256"):
                        row.pop(key, None)
                    row.update(status="HOLD", reason="FREE_SPACE_GUARD_UNAVAILABLE")
    if not rows and (args.id or args.target):
        rows.append({"id": args.id, "target": args.target, "status": "HOLD_UNKNOWN",
                     "reason": "NOT_REGISTERED_NO_INSPECTION"})
    return {"status": "DISABLED" if data is None else "OK", "records": rows,
            "free_space": free, "report_only": True}

def qualify_keep(backend, data, record_id, slot, *, own_attempt=None):
    policy = manager_policy(data)
    need(isinstance(record_id, str) and record_id in data["records"] and
         policy["members"].get(record_id) in ("pending", "kept"), "UNKNOWN_MANAGED_KEEP")
    record = data["records"][record_id]
    need(record["profile"] == "release" and record["manifest"] == "desktop/Cargo.toml" and
         record["role"] == ("baseline" if slot == "baseline" else "build"),
         "MANAGER_KEEP_REQUIRES_NATIVE_RELEASE")
    row = report(backend, data, argparse.Namespace(id=record_id, target=None),
                 managed=True, keep_check=record_id, own_attempt=own_attempt)["records"][0]
    need(row["status"] == "QUALIFIED_KEEP", row["reason"])
    # report verified the entire sealed target, including every regular
    # descendant. Require the actual native executable rather than an ID or
    # role alone, and recheck the seal after inspecting it.
    native = backend.root / record["target"] / "release/bdrpg-editor"
    st = native.lstat()
    need(stat.S_ISREG(st.st_mode) and st.st_uid == os.getuid() and
         st.st_mode & stat.S_IXUSR, "MANAGER_KEEP_REQUIRES_NATIVE_RELEASE")
    check_seal(backend, record)
    if slot == "baseline":
        need(record["source"]["tree"] ==
             backend.commit(backend.root / record["worktree"], row["merge_commit"])["tree"],
             "MANAGER_BASELINE_NOT_INTEGRATED_SOURCE")
    return record


def integrated_baseline_merge(backend, record, worktree, master):
    pr = pr_facts(backend, record["pr"])
    need(pr["merged"] and pr["state"] == "closed" and
         record["handback"]["pr_head"] == pr["head"]["sha"], "MANAGER_BASELINE_PR_CHANGED")
    source_recoverable(backend, record, worktree, pr, master)
    merge = pr["merge_commit_sha"]
    need(record["source"]["tree"] == backend.commit(worktree, merge)["tree"],
         "MANAGER_BASELINE_NOT_INTEGRATED_SOURCE")
    return merge


def newer_baseline(backend, old, new):
    """Order integrated revisions, including exact squash-trial equivalents."""
    need(old["baseline_group"] == new["baseline_group"] and
         old["source"]["pin"] == new["source"]["pin"] and old["manifest"] == new["manifest"],
         "MANAGER_BASELINE_NOT_NEWER_COMPATIBLE")
    worktree = backend.root / new["worktree"]
    master = backend.ref("master")
    before = integrated_baseline_merge(backend, old, worktree, master)
    after = integrated_baseline_merge(backend, new, worktree, master)
    need(before != after and backend.ancestor(worktree, before, after) and
         backend.ref("master") == master, "MANAGER_BASELINE_NOT_NEWER_COMPATIBLE")


def retire_slot(backend, data, slot, previous):
    """Free the slot, never turn a stale/missing former keep into a deletion."""
    policy = manager_policy(data)
    try:
        qualify_keep(backend, data, previous, slot)
    except (Hold, OSError, ValueError, UnicodeError, KeyError, TypeError):
        policy["members"][previous] = "retained-unqualified"
    else:
        policy["members"][previous] = "baseline-replaced" if slot == "baseline" else "retire"


def terminal_disposition(backend, data, record, args):
    """Called under the registry and slot lock, before saving lease + disposition."""
    policy = manager_policy(data)
    disposition = args.manager_disposition
    need(manager_enabled(policy), "MANAGER_POLICY_DISABLED")
    check_manager_host(backend, policy)
    rid = record["id"]
    need(policy["members"].get(rid) == "pending" and disposition is not None,
         "MANAGER_TERMINAL_DISPOSITION_REQUIRED")
    if disposition == "retire":
        need(record["role"] != "baseline" and args.replace is None, "INVALID_MANAGED_BASELINE")
        policy["members"][rid] = "retire"
        return
    previous = policy["keep"].get(disposition)
    need(previous == args.replace, "MANAGER_KEEP_REPLACEMENT_REQUIRED")
    new = qualify_keep(backend, data, rid, disposition)
    if previous is not None:
        if disposition == "baseline":
            newer_baseline(backend, data["records"][previous], new)
        retire_slot(backend, data, disposition, previous)
    policy["members"][rid] = "kept"
    policy["keep"][disposition] = rid


def change_keep(backend, data, args, save, slot_guard):
    policy = manager_policy(data)
    need(manager_enabled(policy), "MANAGER_POLICY_DISABLED")
    check_manager_host(backend, policy)
    need(not any(a["stage"] in INTERLOCK_STAGES for a in data.get("attempts", {}).values()),
         "UNRESOLVED_APPLY_ATTEMPT")
    need(args.slot != "baseline" and policy["keep"].get(args.slot) == args.id,
         "MANAGER_KEEP_SLOT_MISMATCH")
    retire_slot(backend, data, args.slot, args.id)
    del policy["keep"][args.slot]
    slot_guard()
    save()
    return {"status": "OK", "keep": policy["keep"],
            "disposition": policy["members"][args.id]}


PLAN_FIELDS = ("record_sha256", "epoch", "master", "evidence_tip", "receipt_sha256",
               "evidence_pin", "pr_head", "merge_commit", "cwd", "dry_run_argv",
               "proposed_clean_argv", "source_head", "apply_protocol", "tool_sha256",
               "fixture_process_proofs_sha256", "plan_sha256")


def selected_root(backend, record):
    target = backend.root / record["target"]
    return target / {"all": "", "dev": "debug", "release": "release"}[record["profile"]]


def directory_chain(path):
    """Descriptor-relative identity check of every ancestor, not a path rewrite."""
    need(path.is_absolute() and ".." not in path.parts, "UNSAFE_APPLY_PATH")
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC
    fd = os.open("/", flags)
    out = []
    try:
        for part in path.parts[1:]:
            child = os.open(part, flags, dir_fd=fd)
            os.close(fd)
            fd = child
            st = os.fstat(fd)
            out.append([st.st_dev, st.st_ino, st.st_uid, st.st_mode])
        return out
    finally:
        os.close(fd)


def parent_chain(backend, record):
    wt = backend.root / record["worktree"]
    target = backend.root / record["target"]
    # Do not include mutable directory sizes/mtime in the parent proof.
    paths = [backend.root, wt, (wt / record["manifest"]).parent, target.parent]
    if record["profile"] != "all":
        paths.append(target)
    return sha(canonical([directory_chain(path) for path in paths]))


def clean_scope_snapshot(backend, record, *, observed_seal=None, manager_metadata=None):
    details = {}
    observed = target_state(backend, record, inspection=details)
    check_apply_seal(backend, record, observed, observed_seal)
    need(details["files"] > 0, "NO_CLEAN_FILE_PROOF")
    protection = {
        "parent_chain_sha256": parent_chain(backend, record),
        "selected_chain_sha256": sha(canonical(directory_chain(selected_root(backend, record)))),
        "complement_sha256": details["complement_sha256"],
        "marker_sha256": details["marker_sha256"],
        "rustc_info_sha256": details["rustc_info_sha256"],
        "paths_sha256": sha(canonical(details["paths"])),
        "files": details["files"],
        "path_count": len(details["paths"]),
    }
    if manager_metadata is not None:
        mark = details["rustc_info_mark"]
        manager_metadata.update(metadata_without_rustc_sha256=details["metadata_without_rustc_sha256"],
                                complement_without_rustc_sha256=details["complement_without_rustc_sha256"],
                                rustc_identity=mark[1:4] + [mark[-1]])
    return protection, details["paths"]


def dryrun_metadata(backend, record, protection, metadata):
    """Observe exactly the in-place Cargo-generated file refresh, if any.

    Do not reseal or rewrite any original receipt. The entire selected and
    unselected tree is still compared with the pre-dry-run snapshot except
    size/timestamps/content of the one regular, validated Cargo metadata
    file, whose inode, mode and link count must match.
    """
    details = {}
    state = target_state(backend, record, inspection=details)
    need(parent_chain(backend, record) == protection["parent_chain_sha256"] and
         sha(canonical(directory_chain(selected_root(backend, record)))) ==
         protection["selected_chain_sha256"] and
         state["identity"] == record["seal"]["identity"] and
         state["profile_identity"] == record["seal"]["profile_identity"] and
         details["marker_sha256"] == protection["marker_sha256"] and
         details["files"] == protection["files"] and
         len(details["paths"]) == protection["path_count"] and
         sha(canonical(details["paths"])) == protection["paths_sha256"] and
         details["metadata_without_rustc_sha256"] == metadata["metadata_without_rustc_sha256"] and
         details["complement_without_rustc_sha256"] == metadata["complement_without_rustc_sha256"] and
         details["rustc_info_mark"][1:4] + [details["rustc_info_mark"][-1]] ==
         metadata["rustc_identity"], "MANAGER_PROTECTED_OUTPUT_CHANGED")
    metadata["after_dryrun_sha256"] = details["rustc_info_sha256"]
    return state, {**protection, "complement_sha256": details["complement_sha256"],
                   "rustc_info_sha256": details["rustc_info_sha256"]}


def quick_apply_gate(backend, record, protection, save, expected_tool, observed_seal=None):
    # Full local validation after the live proof; no network from here.
    # Normal Cargo re-resolves paths: this is cooperative quiescence, not a
    # guarantee against an uncooperative same-UID rename after validation.
    save.lock_guard()
    check_source(backend, record)
    current, _ = clean_scope_snapshot(backend, record, observed_seal=observed_seal)
    need(current == protection, "APPLY_SCOPE_CHANGED")


def last_identity_gate(backend, record, protection, save, expected_tool):
    # Keep this short, after the scan and final process/free-space checks.
    # Registry, entire ancestor chains and the actual manifest are rechecked.
    save.lock_guard()
    need(sha(Path(__file__).read_bytes()) == expected_tool, "APPLY_TOOL_CHANGED")
    need(parent_chain(backend, record) == protection["parent_chain_sha256"] and
         sha(canonical(directory_chain(selected_root(backend, record)))) ==
         protection["selected_chain_sha256"], "APPLY_PATH_CHANGED")
    wt = backend.root / record["worktree"]
    need(sha(own_file(wt / record["manifest"])) == record["manifest_sha256"] and
         sha(own_file(wt / "rust-toolchain.toml")) == record["toolchain_sha256"],
         "APPLY_MANIFEST_CHANGED")
    # Bounded marker and rustc-info byte checks are repeated after the final
    # process/space checks, using the exact target directory descriptor.
    target = backend.root / record["target"]
    fd = os.open(target, os.O_DIRECTORY | os.O_NOFOLLOW | os.O_RDONLY | os.O_CLOEXEC)
    try:
        need(identity(os.fstat(fd)) == record["seal"]["identity"], "TARGET_REPLACED")
        need(sha(own_file("CACHEDIR.TAG", dir_fd=fd)) == protection["marker_sha256"] and
             sha(own_file(".rustc_info.json", dir_fd=fd)) == protection["rustc_info_sha256"],
             "APPLY_MARKER_OR_RUSTC_INFO_CHANGED")
    finally:
        os.close(fd)
    need(parent_chain(backend, record) == protection["parent_chain_sha256"] and
         sha(canonical(directory_chain(selected_root(backend, record)))) ==
         protection["selected_chain_sha256"], "APPLY_PATH_CHANGED")
    save.lock_guard()


SCOPE_LINE = re.compile(r"Running as unit: run-p[0-9]+-i[0-9]+\.scope; invocation ID: [0-9a-f]{32}\Z")
SIZE_TEXT = r"[0-9]+(?:\.[0-9]+)? ?(?:B|KiB|MiB|GiB|TiB|PiB|bytes?)"


def clean_output_lines(raw):
    need(len(raw) <= MAX_CLEAN_LOG and raw.endswith(b"\n"), "UNRECOGNIZED_CLEAN_OUTPUT")
    try:
        lines = raw.decode("utf-8").removesuffix("\n").split("\n")
    except UnicodeError:
        raise Hold("UNRECOGNIZED_CLEAN_OUTPUT") from None
    need(lines and all(line and not any(ord(c) < 32 or ord(c) == 127 for c in line)
                       for line in lines), "UNRECOGNIZED_CLEAN_OUTPUT")
    need(SCOPE_LINE.fullmatch(lines[0]) is not None, "UNRECOGNIZED_CLEAN_SCOPE")
    return lines[1:]


def clean_summary(line, label, count):
    m = re.fullmatch(r" *" + label + r" ([0-9]+) files?, " + SIZE_TEXT + r" total\Z", line)
    need(m is not None and len(m[1]) <= 12 and int(m[1]) == count,
         "CLEAN_FILE_COUNT_OR_SUMMARY_MISMATCH")


def validate_dryrun(raw, paths, count, root):
    lines = clean_output_lines(raw)
    need(len(lines) >= 3 and lines[-1] == "warning: no files deleted due to --dry-run",
         "DRYRUN_WARNING_OR_PATHS_MISSING")
    clean_summary(lines[-2], "Summary", count)
    entries = lines[:-2]
    need(len(entries) == len(set(entries)), "DUPLICATE_DRYRUN_PATH")
    for value in entries:
        path = Path(value)
        need(path.is_absolute() and str(path) == value and ".." not in path.parts and
             contains(root, path), "DRYRUN_PATH_OUTSIDE_SCOPE")
    need(set(entries) == set(paths), "DRYRUN_PATH_SET_MISMATCH")


def validate_clean_output(raw, backend, record, count):
    lines = clean_output_lines(raw)
    need(len(lines) == 2 and lines[0].lstrip().startswith("Removing "), "UNRECOGNIZED_CLEAN_OUTPUT")
    # Cargo may announce the target root for a profile-specific clean. The
    # preceding exact dry-run and following complement check prove the subset.
    announced = lines[0].lstrip().removeprefix("Removing ")
    need(announced in (str(backend.root / record["target"]), str(selected_root(backend, record))),
         "CLEAN_PATH_OUTSIDE_SCOPE")
    clean_summary(lines[1], "Removed", count)


def postcondition(backend, record, protection, manager_metadata=None, *, replay=False):
    check_source(backend, record)
    need(parent_chain(backend, record) == protection["parent_chain_sha256"], "APPLY_PARENT_CHAIN_CHANGED")
    target = backend.root / record["target"]
    if record["profile"] == "all":
        need(not os.path.lexists(target), "SELECTED_TARGET_REMAINS")
    else:
        after = {}
        target_state(backend, record, inspection=after, after_clean=True)
        if manager_metadata is None:
            need(after["complement_sha256"] == protection["complement_sha256"] and
                 after["marker_sha256"] == protection["marker_sha256"] and
                 after["rustc_info_sha256"] == protection["rustc_info_sha256"],
                 "PROTECTED_OUTPUT_CHANGED")
        else:
            mark = after["rustc_info_mark"]
            need(after["complement_without_rustc_sha256"] ==
                 manager_metadata["complement_without_rustc_sha256"] and
                 after["marker_sha256"] == protection["marker_sha256"] and
                 mark[1:4] + [mark[-1]] == manager_metadata["rustc_identity"],
                 "MANAGER_PROTECTED_OUTPUT_CHANGED")
            if replay:
                need(after["rustc_info_sha256"] == manager_metadata["after_clean_sha256"] and
                     after["complement_sha256"] == manager_metadata["after_clean_complement_sha256"],
                     "MANAGER_CLEAN_METADATA_CHANGED")
            else:
                manager_metadata["after_clean_sha256"] = after["rustc_info_sha256"]
                manager_metadata["after_clean_complement_sha256"] = after["complement_sha256"]


def private_log_dir(backend, *, create=False):
    registry_dir, _ = checked_path(backend.root, REGISTRY)
    path = registry_dir / "apply-logs"
    if create:
        try:
            path.mkdir(mode=0o700)
        except FileExistsError:
            pass
    resolved, st = checked_path(backend.root, REGISTRY + "/apply-logs")
    need(resolved == path and stat.S_IMODE(st.st_mode) == 0o700, "APPLY_LOG_DIRECTORY_NOT_PRIVATE")
    return path


def read_apply_log(backend, attempt, kind):
    data = attempt[kind]
    need(data is not None, "APPLY_LOG_MISSING")
    path = private_log_dir(backend) / log_name(attempt, kind)
    raw = own_file(path, MAX_CLEAN_LOG)
    need(len(raw) == data["bytes"] and sha(raw) == data["sha256"], "APPLY_LOG_HASH_MISMATCH")
    return raw


def run_logged(backend, attempt, kind, plan_data, save, gate):
    path = private_log_dir(backend, create=True)
    # O_EXCL logs are never overwritten or reused, including after a crash.
    directory_fd = os.open(path, os.O_DIRECTORY | os.O_NOFOLLOW | os.O_RDONLY | os.O_CLOEXEC)
    name = log_name(attempt, kind)
    try:
        fd = os.open(name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_CLOEXEC,
                     0o600, dir_fd=directory_fd)
        exit_code = None
        started = False
        try:
            with os.fdopen(fd, "wb") as log:
                try:
                    gate()
                    started = True
                    exit_code = backend.run_cleanup(
                        plan_data["dry_run_argv" if kind == "dryrun" else "proposed_clean_argv"],
                        plan_data["cwd"], log)
                    need(type(exit_code) is int, "UNKNOWN_CLEAN_EXIT")
                finally:
                    log.flush()
                    os.fsync(log.fileno())
        finally:
            raw = own_file(name, MAX_CLEAN_LOG, dir_fd=directory_fd)
            attempt[kind] = {"name": name, "bytes": len(raw), "sha256": sha(raw),
                             "exit": exit_code, "started": started}
            os.fsync(directory_fd)
        save()
        need(exit_code == 0, "DRYRUN_REFUSED" if kind == "dryrun" else "CLEAN_FAILED_OR_REFUSED")
        return raw
    finally:
        os.close(directory_fd)


def public_attempt(attempt):
    # Historical receipts include only hashes and observations; no action argv.
    public = {k: attempt[k] for k in ("attempt_id", "epoch", "record_sha256", "plan_sha256",
                                     "stage", "reason", "created_at", "updated_at",
                                     "before", "after", "dryrun", "clean")}
    if "fixture_process_proof_use" in attempt:
        public["fixture_process_proof_use"] = attempt["fixture_process_proof_use"]
    if "manager_metadata" in attempt:
        public["metadata_refresh"] = {
            "before_sha256": attempt["protection"]["rustc_info_sha256"],
            "after_dryrun_sha256": attempt["manager_metadata"]["after_dryrun_sha256"],
            "after_clean_sha256": attempt["manager_metadata"]["after_clean_sha256"]}
    return public


def verify_completed(backend, record, attempt, *, check_current=True):
    need(attempt["stage"] == "SUCCESS", "APPLY_NOT_COMPLETE")
    read_apply_log(backend, attempt, "dryrun")
    read_apply_log(backend, attempt, "clean")
    if check_current:
        postcondition(backend, record, attempt["protection"], attempt.get("manager_metadata"), replay=True)


def current_apply_plan(backend, data, record, expected, own_attempt=None,
                       *, managed=False, observed_seal=None):
    query = argparse.Namespace(id=record["id"], target=None)
    current = report(backend, data, query, own_attempt=own_attempt, managed=managed,
                     observed_seal=observed_seal)
    row = current["records"][0]
    need(row["status"] == "ELIGIBLE", row["reason"])
    need(row["plan_sha256"] == expected and row.get("apply_protocol") == APPLY_PROTOCOL and
         valid_hex(row.get("tool_sha256"), HEX64) and
         row.get("fixture_process_proofs_sha256") == backend.fixture_process_proofs_sha256,
         "APPLY_PLAN_CHANGED_OR_NOT_EXECUTABLE")
    fields = {k: row[k] for k in PLAN_FIELDS}
    if managed:
        fields["manager_policy_sha256"] = row["manager_policy_sha256"]
    need(valid_space(current["free_space"]) and
         integer(current["free_space"]["conservative_available_bytes"], FLOOR), "FREE_SPACE_GUARD_UNAVAILABLE")
    return fields, current["free_space"]


def apply(backend, data, record, args, save, *, managed=False, slot_guard=None):
    expected = args.plan_sha256
    attempts = data.get("attempts", {})
    old = attempts.get(record["id"])
    if old is not None:
        # No retry, re-claim, or unexplained absence may count as a cleanup.
        need(old["plan_sha256"] == expected, "APPLY_PLAN_CHANGED")
        need(old["stage"] == "SUCCESS", "APPLY_" + old["stage"])
        verify_completed(backend, record, old)
        return {"status": "SUCCESS", "reason": "APPLIED_REPLAY", "attempt": public_attempt(old)}
    need(not any(a["stage"] in INTERLOCK_STAGES for a in attempts.values()),
         "UNRESOLVED_APPLY_ATTEMPT")
    if managed:
        need(slot_guard is not None and backend._manager_slot_fd is not None,
             "MANAGER_SLOT_REQUIRED")
        slot_guard()
        need((backend.manager_execution_allowed() or backend.fixture_apply_allowed()) and
             manager_enabled(manager_policy(data)), "MANAGER_POLICY_DISABLED")
    plan_data, free = current_apply_plan(backend, data, record, expected, managed=managed)
    metadata = ({"after_dryrun_sha256": None, "after_clean_sha256": None,
                 "after_clean_complement_sha256": None} if managed else None)
    protection, expected_paths = clean_scope_snapshot(backend, record, manager_metadata=metadata)
    gate_protection = protection
    observed_seal = None
    now = backend.now()
    attempt = {
        "id": record["id"], "attempt_id": uuid.uuid4().hex, "epoch": record["epoch"],
        "record_sha256": sha(canonical(record)), "plan_sha256": expected, "plan": plan_data,
        "stage": "PREPARED", "reason": "INTENT_PERSISTED", "created_at": now, "updated_at": now,
        "before": free, "after": None, "dryrun": None, "clean": None, "protection": protection,
        "fixture_process_proof_use": backend.fixture_process_proof_use(),
    }
    if managed:
        attempt["manager_metadata"] = metadata
    # v1 remains byte-for-byte read compatible. Migrate only on an explicit
    # eligible attempt. The existing registration, epoch and commitment stay.
    if data["version"] == 1:
        data["version"] = 2
        data["attempts"] = attempts
    attempts[record["id"]] = attempt
    save()
    launched = False
    dry_launched = False

    def record_process_proof_use():
        # The approved private manifest is bound to the plan. Only the
        # observed count and PID-set digest, not the identities, are journaled.
        current = backend.fixture_process_proof_use()
        need(current["approved_sha256"] == plan_data["fixture_process_proofs_sha256"],
             "FIXTURE_PROCESS_PROOF_SET_CHANGED")
        attempt["fixture_process_proof_use"] = current

    def gate(before_clean=False):
        replacement = None
        if managed:
            slot_guard()
            need(manager_enabled(manager_policy(data)) and
                 sha(canonical(manager_policy(data))) == plan_data["manager_policy_sha256"],
                 "MANAGER_POLICY_CHANGED")
            check_manager_host(backend, manager_policy(data))
            if record["role"] == "baseline":
                replacement_id = manager_policy(data)["keep"].get("baseline")
                need(replacement_id is not None, "MANAGER_REPLACEMENT_MISSING")
                replacement = qualify_keep(backend, data, replacement_id, "baseline",
                                            own_attempt=record["id"])
                newer_baseline(backend, record, replacement)
        quick_apply_gate(backend, record, gate_protection, save, plan_data["tool_sha256"],
                         observed_seal)
        paths = [backend.root / record["worktree"], backend.root / record["target"]]
        if replacement is not None:
            paths.extend((backend.root / replacement["worktree"], backend.root / replacement["target"]))
        scan = backend.manager_process_hold if managed else backend.process_hold
        if not managed:
            reason = scan(paths)
            need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
        space = backend.free_space()
        need(valid_space(space) and integer(space["conservative_available_bytes"], FLOOR),
             "FREE_SPACE_GUARD_UNAVAILABLE")
        record_process_proof_use()
        if before_clean:
            attempt["before"] = space
        save()
        if replacement is not None:
            check_source(backend, replacement)
            check_seal(backend, replacement)
        last_identity_gate(backend, record, gate_protection, save, plan_data["tool_sha256"])
        if managed:
            slot_guard()
            reason = scan(paths)
            need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
            check_manager_host(backend, manager_policy(data))
            last_identity_gate(backend, record, gate_protection, save, plan_data["tool_sha256"])
            slot_guard()
        need(backend.fixture_process_proofs_sha256 == plan_data["fixture_process_proofs_sha256"],
             "FIXTURE_PROCESS_PROOF_SET_CHANGED")

    def transition(stage, reason):
        if backend.fixture_process_proofs_sha256 == plan_data["fixture_process_proofs_sha256"]:
            record_process_proof_use()
        attempt.update(stage=stage, reason=reason, updated_at=backend.now())
        save()

    try:
        # Re-evaluate complete live proof even after journalling the intent.
        current_apply_plan(backend, data, record, expected, own_attempt=record["id"], managed=managed)
        def dry_gate():
            nonlocal dry_launched
            gate()
            dry_launched = True

        dry = run_logged(backend, attempt, "dryrun", plan_data, save, dry_gate)
        validate_dryrun(dry, expected_paths, protection["files"], selected_root(backend, record))
        if managed:
            slot_guard()
            check_source(backend, record)
            observed_seal, gate_protection = dryrun_metadata(backend, record, protection, metadata)
            slot_guard()
        transition("DRYRUN_OK", "EXACT_DRYRUN_VERIFIED")
        current, free = current_apply_plan(backend, data, record, expected,
                                           own_attempt=record["id"], managed=managed,
                                           observed_seal=observed_seal)
        need(current == plan_data, "APPLY_PLAN_CHANGED")
        attempt["before"] = free
        transition("STARTED", "CLEAN_INTENT_PERSISTED")

        def clean_gate():
            nonlocal launched
            gate(before_clean=True)
            launched = True

        cleaned = run_logged(backend, attempt, "clean", plan_data, save, clean_gate)
        validate_clean_output(cleaned, backend, record, protection["files"])
        if managed:
            slot_guard()
        postcondition(backend, record, protection, metadata)
        after = backend.free_space()
        need(valid_space(after) and integer(after["conservative_available_bytes"], FLOOR),
             "AFTER_SPACE_GUARD_UNAVAILABLE")
        attempt["after"] = after
        if managed:
            slot_guard()
        transition("SUCCESS", "APPLIED")
        return {"status": "SUCCESS", "reason": "APPLIED", "attempt": public_attempt(attempt)}
    except (Hold, OSError, ValueError, UnicodeError, KeyError, TypeError, KeyboardInterrupt) as error:
        # STARTED is saved before spawn. If killed before a terminal save, the
        # persistent stage still globally interlocks future cleanup attempts.
        reason = str(error) if isinstance(error, Hold) else "APPLY_CHECK_OR_RUN_FAILED"
        if not re.fullmatch(r"[A-Z0-9_]{1,100}", reason):
            reason = "APPLY_CHECK_OR_RUN_FAILED"
        # Space is an observation even after a refusal, not credit for a plan.
        try:
            after = backend.free_space()
            if valid_space(after):
                attempt["after"] = after
        except (Hold, OSError, ValueError, TypeError):
            pass
        dry_uncertain = managed and dry_launched and (
            attempt["dryrun"] is None or attempt["dryrun"]["exit"] is None)
        transition("FAILED_UNCERTAIN" if launched or dry_uncertain else "REFUSED_PRE_APPLY", reason)
        return {"status": "HOLD", "reason": reason, "attempt": public_attempt(attempt)}


def manager_sweep(backend, data, args, save, slot_guard=None):
    policy = manager_policy(data)
    if not manager_enabled(policy):
        need(not args.execute, "MANAGER_POLICY_DISABLED")
        return {"status": "DISABLED", "records": [], "report_only": True}
    check_manager_host(backend, policy)
    if args.execute:
        need(not any(a["stage"] in INTERLOCK_STAGES for a in data.get("attempts", {}).values()),
             "UNRESOLVED_APPLY_ATTEMPT")
    # Only registrations explicitly enlisted before creation are managed.
    # An old or unknown target has no authority merely because it looks like
    # an eligible output. Never scan arbitrary cache paths.
    records = sorted(policy["members"], key=lambda key: (data["records"][key]["created_at"], key))
    rows = []
    status = "OK"
    applied = 0
    for record_id in records:
        if args.execute and applied >= args.limit:
            break
        if slot_guard is not None:
            slot_guard()
        query = argparse.Namespace(id=record_id, target=None)
        row = report(backend, data, query, managed=True)["records"][0]
        if not args.execute or row["status"] != "ELIGIBLE":
            rows.append(row)
            # Uncertain prior attempts interlock the whole invocation above;
            # immutable completed or held rows are never retried here.
            continue
        # This digest was recomputed under both locks. It is not accepted
        # from a report, argv, owner token or external service as authority.
        try:
            result = apply(backend, data, data["records"][record_id],
                           argparse.Namespace(plan_sha256=row["plan_sha256"]), save,
                           managed=True, slot_guard=slot_guard)
        except (Hold, OSError, ValueError, UnicodeError, KeyError, TypeError):
            # Never continue on a failed precondition or uncertain ledger
            # save; reconcile the actual journal before another invocation.
            rows.append({"id": record_id, "target": row["target"],
                         "status": "HOLD", "reason": "MANAGER_APPLY_CHECK_FAILED"})
            status = "HOLD"
            break
        rows.append({"id": record_id, "target": row["target"], **result})
        if result["status"] != "SUCCESS":
            status = "HOLD"
            break
        applied += 1
    if args.execute and status == "OK" and applied == 0:
        status = "HOLD" if any(row["status"] == "HOLD" for row in rows) else "NO_WORK"
    return {"status": status, "records": rows, "report_only": not args.execute,
            "applied": applied, "keep": policy["keep"]}


def granted_operation(backend, data, args, grant, save):
    """The exact grant was already durably consumed under this registry lock."""
    try:
        need(args.id in data["records"], "UNKNOWN_REGISTRATION")
        record = data["records"][args.id]
        with private_review_file(backend, grant["file"]) as (mark, read):
            need(mark == grant["file_mark"], "PROCESS_REVIEW_FILE_CHANGED")
            attempt = LiveReviewedAttempt(backend, data, record, grant, read(), read,
                reviewed_receipt_arguments(args, grant["operation"], existing=True), save)
            if grant["operation"] == "handback":
                attempt.scan()
                need(attempt.remaining == 0, "PROCESS_REVIEW_ATTEMPT_INCOMPLETE")
                attempt.check_gate()
                context = attempt.context
                record["lease"] = "handed-back"
                record["handback"] = context["proof"]
                # Both lease and terminal receipt save together. Failure before
                # this point leaves the previous lease and the burned grant.
                grant_transition(backend, grant, "CONSUMED", "HANDBACK_COMPLETED", save)
                return {"status": "HANDED_BACK", "lease": "handed-back",
                        "review": public_process_grant(grant), "reviewed_process_count": attempt.used_count}
            result = report(backend, data, args, process_review=attempt)
            rows = result["records"]
            need(len(rows) == 1 and rows[0]["id"] == record["id"], "PROCESS_REVIEW_REPORT_SCOPE_CHANGED")
            if rows[0]["status"] == "ELIGIBLE":
                attempt.check_gate()  # final space/context already sampled before last path pass
                reason = "REPORT_ELIGIBLE_ONLY"
            else:
                reason = rows[0]["reason"]
                if not re.fullmatch(r"[A-Z0-9_]{1,100}", reason):
                    reason = "REPORT_HELD"
            grant_transition(backend, grant, "CONSUMED", reason, save)
            result["review"] = public_process_grant(grant)
            return result
    except (Hold, OSError, ValueError, UnicodeError, KeyError, TypeError, KeyboardInterrupt) as error:
        reason = str(error) if isinstance(error, Hold) else "PROCESS_REVIEW_ATTEMPT_FAILED"
        if not re.fullmatch(r"[A-Z0-9_]{1,100}", reason):
            reason = "PROCESS_REVIEW_ATTEMPT_FAILED"
        # A failed terminal save must not be retried or restore a grant.
        if grant["reason"] == "ATTEMPT_STARTED":
            grant_transition(backend, grant, "CONSUMED", reason, save)
        raise


def review_receipt_options(command):
    command.add_argument("--ref", choices=BRANCHES)
    command.add_argument("--pin")
    command.add_argument("--path")
    command.add_argument("--receipt-sha256")


def parser():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="command", required=True)
    r = sub.add_parser("register", help="opt in and lease a dedicated, not-yet-created target")
    r.add_argument("--worktree", required=True)
    r.add_argument("--target", required=True)
    r.add_argument("--manifest", choices=MANIFESTS, required=True)
    r.add_argument("--profile", choices=PROFILES, required=True)
    r.add_argument("--role", choices=ROLES, required=True)
    r.add_argument("--pr", required=True, type=int)
    r.add_argument("--baseline-group")
    r.add_argument("--managed", action="store_true", help="enlist a new ordinary profile in the enabled manager class")
    s = sub.add_parser("seal", help="record actual Cargo metadata after the normal build")
    s.add_argument("id")
    s.add_argument("--producer-sha", required=True)
    c = sub.add_parser("receipt", help="emit a privacy-reviewed proposal to publish separately")
    c.add_argument("id")
    c.add_argument("--recoverability", required=True, type=int)
    c.add_argument("--recipe", required=True)
    c.add_argument("--file", action="append", nargs=2, metavar=("PATH", "SHA256"), required=True)
    h = sub.add_parser("handback", help="verify published receipt and release the persistent lease")
    h.add_argument("id")
    h.add_argument("--ref", choices=BRANCHES, required=True)
    h.add_argument("--pin", required=True)
    h.add_argument("--path", required=True)
    h.add_argument("--sha256", required=True)
    h.add_argument("--manager-disposition", choices=("retire", *MANAGER_SLOTS),
                   help="required for managed handback: retire or reserve a named keep")
    h.add_argument("--replace", help="exact current keep ID when replacing a slot")
    h.add_argument("--process-review-sha256", help="one explicitly authorized exact private digest; default unchanged")
    h.add_argument("--process-review-token-stdin", action="store_true", help="read the private authorization success token from stdin")
    c = sub.add_parser("claim", help="renew lease before any reuse; invalidate previous receipt")
    c.add_argument("id")
    h = sub.add_parser("hold", help="persist protection; no automatic unhold")
    h.add_argument("id")
    h.add_argument("--reason", choices=HOLDS, required=True)
    v = sub.add_parser("report", help="check only registered entries; never execute any plan")
    selection = v.add_mutually_exclusive_group()
    selection.add_argument("--id")
    selection.add_argument("--target")
    v.add_argument("--process-review-sha256", help="exact --id only, one separately authorized digest")
    v.add_argument("--process-review-token-stdin", action="store_true", help="read the private authorization success token from stdin")
    x = sub.add_parser("process-review-context", help="read-only exact binding and clock for a private review; no PID scan")
    x.add_argument("id")
    x.add_argument("--operation", choices=("handback", "report"), required=True)
    review_receipt_options(x)
    x = sub.add_parser("authorize-review", help="explicit attestation of owner approval for one exact private proof")
    x.add_argument("id")
    x.add_argument("--operation", choices=("handback", "report"), required=True)
    x.add_argument("--proof", required=True, help="review-NONCE.json in the private registry process-reviews directory")
    x.add_argument("--sha256", required=True)
    x.add_argument("--confirm", action="store_true")
    review_receipt_options(x)
    x = sub.add_parser("revoke-review", help="disable one unused exact authorized digest, never clear a tombstone")
    x.add_argument("id")
    x.add_argument("--sha256", required=True)
    x.add_argument("--confirm", action="store_true")
    m = sub.add_parser("manager-policy", help="inspect, enable or disable the exact reviewed class policy")
    m.add_argument("operation", choices=("status", "enable", "disable"))
    m.add_argument("--tool-sha256", help="exact independently reviewed verifier bytes; enable only")
    m.add_argument("--host-context-sha256", help="independently verified full-host binding; production enable only")
    k = sub.add_parser("manager-release", help="release a completed candidate or owner-acceptance slot")
    k.add_argument("slot", choices=("candidate", "owner-acceptance"))
    k.add_argument("id")
    w = sub.add_parser("sweep", help="report managed profiles; execute only with enabled exact class policy")
    w.add_argument("--execute", action="store_true")
    w.add_argument("--limit", type=int, default=MANAGER_BATCH_LIMIT,
                   help="maximum successful retirements in one serial execution")
    g = sub.add_parser("manager-slot", help="hold the cooperative slot around an ordinary guarded command")
    g.add_argument("argv", nargs=argparse.REMAINDER)
    a = sub.add_parser("apply", help="disabled production draft; exact injected synthetic plan only")
    a.add_argument("id")
    a.add_argument("--plan-sha256", required=True)
    a.add_argument("--confirm", action="store_true")
    return p


def main(argv=None, backend=None, stdout=None, stderr=None, stdin=None):
    args = parser().parse_args(argv)
    backend = Backend() if backend is None else backend
    stdout = sys.stdout if stdout is None else stdout
    stderr = sys.stderr if stderr is None else stderr
    stdin = sys.stdin if stdin is None else stdin
    try:
        # Production disabled before registry or path/proof probes.
        if args.command == "apply":
            need(backend.fixture_apply_allowed(), "LIVE_APPLY_DISABLED")
            need(args.confirm and valid_hex(args.plan_sha256, HEX64), "APPLY_CONFIRMATION_REQUIRED")
        if args.command == "report" and args.target:
            safe_rel(args.target)
        if args.command == "manager-policy" and args.operation == "enable":
            need(args.tool_sha256 == sha(Path(__file__).read_bytes()),
                 "MANAGER_TOOL_REVISION_REQUIRED")
            check_manager_host(backend, {"host_context_sha256": args.host_context_sha256})
        if args.command == "manager-slot":
            command = args.argv[1:] if args.argv[:1] == ["--"] else args.argv
            need(bool(command), "MANAGER_SLOT_COMMAND_REQUIRED")
            with manager_slot(backend) as (guard, fd):
                with registry(backend) as (data, _):
                    need(data is not None and
                         not any(a["stage"] in INTERLOCK_STAGES for a in data.get("attempts", {}).values()),
                         "UNRESOLVED_APPLY_ATTEMPT")
                    if manager_enabled(manager_policy(data)):
                        check_manager_host(backend, manager_policy(data))
                guard()
                # Keep the cooperative lock inherited by the direct child
                # if this wrapper is interrupted. No shell or argv rewrite.
                return subprocess.run(command, pass_fds=(fd,), check=False).returncode
        if args.command == "sweep":
            need(1 <= args.limit <= MANAGER_BATCH_LIMIT, "INVALID_MANAGER_BATCH_LIMIT")
            if args.execute:
                # Slot then registry is the only lock order for execution.
                # A missing registry is disabled, not created by sweep.
                with manager_slot(backend) as (guard, fd):
                    with registry(backend) as (data, save):
                        need(manager_enabled(manager_policy(data)), "MANAGER_POLICY_DISABLED")
                        need(backend.fixture_apply_allowed() or
                             (backend.root == Path.home() / ".cache/bdrpg" and
                              backend.fixture_toolchain_root is None and
                              backend._fixture_process_proofs is None),
                             "MANAGER_EXECUTION_SCOPE_UNAVAILABLE")
                        need(backend._fixture_process_proofs is None,
                             "MANAGER_ORDINARY_PROCESS_REQUIRED")
                        backend._manager_execution = True
                        backend._manager_slot_fd = fd
                        try:
                            result = manager_sweep(backend, data, args, save, guard)
                        finally:
                            backend._manager_slot_fd = None
                            backend._manager_execution = False
                print(json.dumps(result, indent=2, sort_keys=True), file=stdout)
                return 0 if result["status"] in ("OK", "NO_WORK") else 1
        if getattr(args, "id", None):
            need(valid_hex(args.id, ID), "INVALID_RECORD_ID")
        review_digest = getattr(args, "process_review_sha256", None)
        review_token_stdin = getattr(args, "process_review_token_stdin", False)
        if review_digest is not None:
            need(args.command in ("handback", "report") and getattr(args, "id", None) and
                 valid_hex(review_digest, HEX64), "PROCESS_REVIEW_EXACT_ID_AND_DIGEST_REQUIRED")
            need(review_token_stdin, "PROCESS_REVIEW_ACTIVATION_TOKEN_REQUIRED")
            # Bounded, explicit private input, never command-line/history.
            activation_token = stdin.readline(66).removesuffix("\n")
            need(valid_hex(activation_token, HEX64), "PROCESS_REVIEW_ACTIVATION_TOKEN_INVALID")
        else:
            need(not review_token_stdin, "PROCESS_REVIEW_EXACT_ID_AND_DIGEST_REQUIRED")
        if args.command in ("authorize-review", "revoke-review"):
            need(args.confirm and valid_hex(args.sha256, HEX64), "PROCESS_REVIEW_CONFIRMATION_REQUIRED")
        managed_handback = (args.command == "handback" and args.manager_disposition is not None)
        slot = (manager_slot(backend) if managed_handback or args.command == "manager-release"
                else nullcontext((None, None)))
        with slot as (slot_guard, _), registry(
                backend, create=args.command == "register" or
                (args.command == "manager-policy" and args.operation == "enable")) as (data, save):
            policy = manager_policy(data)
            member = policy is not None and getattr(args, "id", None) in policy["members"]
            if args.command in ("authorize-review", "process-review-context") or review_digest is not None:
                need(not member, "MANAGER_ORDINARY_PROCESS_REQUIRED")
            if args.command == "handback":
                need(member == managed_handback and (managed_handback or args.replace is None),
                     "MANAGER_TERMINAL_DISPOSITION_REQUIRED" if member else "NOT_MANAGED_NO_INSPECTION")
            if review_digest is not None:
                # No other branch (including apply) receives a reviewed process
                # grant. Consume before *any* record, source, clock or proof check.
                grant = consume_process_grant(backend, data, args.id, args.command, review_digest,
                                              activation_token, save)
                result = granted_operation(backend, data, args, grant, save)
            elif args.command == "process-review-context":
                need(data is not None and args.id in data["records"], "UNKNOWN_REGISTRATION")
                context = reviewed_context(backend, data, data["records"][args.id], args.operation,
                                           reviewed_receipt_arguments(args, args.operation))
                wall, boot = backend.review_clock()
                result = {"schema": LIVE_PROCESS_REVIEW_SCHEMA, "binding": context["binding"],
                          "wall_seconds": wall, "boottime_ns": boot, "max_ttl_seconds": PROCESS_REVIEW_TTL}
            elif args.command == "authorize-review":
                result = authorize_process_review(backend, data, args, save)
            elif args.command == "revoke-review":
                grant = find_process_grant(data, args.id, args.sha256)
                need(grant["stage"] == "AUTHORIZED", "PROCESS_REVIEW_" + grant["stage"])
                grant_transition(backend, grant, "REVOKED", "OWNER_REVOKED", save)
                result = public_process_grant(grant)
            elif args.command == "report":
                result = report(backend, data, args)
            elif args.command == "manager-policy":
                result = set_manager_policy(backend, data, args, save)
            elif args.command == "manager-release":
                slot_guard()
                result = change_keep(backend, data, args, save, slot_guard)
            elif args.command == "sweep":
                result = manager_sweep(backend, data, args, save)
            elif args.command == "register":
                need(not any(a["stage"] in INTERLOCK_STAGES for a in data.get("attempts", {}).values()),
                     "UNRESOLVED_APPLY_ATTEMPT")
                result = register(backend, args, data)
                save()
            else:
                need(data is not None and args.id in data["records"], "UNKNOWN_REGISTRATION")
                record = data["records"][args.id]
                if args.command == "apply":
                    result = apply(backend, data, record, args, save)
                elif record["id"] in data.get("attempts", {}):
                    raise Hold("APPLY_" + data["attempts"][record["id"]]["stage"])
                elif args.command == "hold":
                    if record["hold"] is None:
                        record["hold"] = args.reason
                    save()
                    result = record
                elif args.command == "claim":
                    need(not any(a["stage"] in INTERLOCK_STAGES for a in data.get("attempts", {}).values()),
                         "UNRESOLVED_APPLY_ATTEMPT")
                    need(record["hold"] is None, "PERSISTENT_HOLD")
                    if member:
                        need(manager_enabled(policy), "MANAGER_POLICY_DISABLED")
                        check_manager_host(backend, policy)
                        need(policy["members"][record["id"]] in ("pending", "retire"),
                             "MANAGER_KEEP_OR_STALE_REQUIRES_NEW_REGISTRATION")
                        policy["members"][record["id"]] = "pending"
                    check_source(backend, record)
                    # Once handed back, changes require a claim *before* use.
                    # Comparing the old complete seal prevents an after-the-fact
                    # renewal from laundering an unclaimed modification.
                    if record["lease"] == "handed-back":
                        check_seal(backend, record)
                    elif record["seal"] is not None:
                        target_state(backend, record)
                    record["epoch"] += 1
                    record["epoch_started_at"] = backend.now()
                    record["lease"] = "active"
                    record["handback"] = None
                    save()
                    result = record
                elif args.command == "seal":
                    need(record["hold"] is None and record["lease"] == "active",
                         "LEASE_OR_HOLD_BLOCKS_SEAL")
                    need(record["seal"] is None or record["seal"]["epoch"] < record["epoch"],
                         "ALREADY_SEALED_GENERATION")
                    need(valid_hex(args.producer_sha, HEX64), "INVALID_PRODUCER_SHA")
                    check_source(backend, record)
                    seal = target_state(backend, record)
                    record["seal"] = {**seal, "producer_sha256": args.producer_sha,
                                      "epoch": record["epoch"], "sealed_at": backend.now()}
                    save()
                    result = record
                else:
                    active_sealed(record)
                    worktree = check_source(backend, record)
                    check_seal(backend, record)
                    pr = pr_facts(backend, record["pr"])
                    if args.command == "receipt":
                        result = public_receipt(record, pr["head"]["sha"], args.recoverability,
                                                args.recipe, [{"path": p, "sha256": s}
                                                              for p, s in args.file])
                    else:
                        need(not any(a["stage"] in INTERLOCK_STAGES
                                     for a in data.get("attempts", {}).values()),
                             "UNRESOLVED_APPLY_ATTEMPT")
                        proof = {"epoch": record["epoch"], "completed_at": backend.now(),
                                 "pr_head": pr["head"]["sha"], "ref": args.ref, "pin": args.pin,
                                 "path": args.path, "sha256": args.sha256}
                        verified_receipt(backend, record, worktree, proof, pr)
                        need(pr_facts(backend, record["pr"]) == pr, "PR_MOVED_DURING_HANDBACK")
                        check_source(backend, record)
                        check_seal(backend, record)
                        if member:
                            check_manager_host(backend, policy)
                            need(pr["state"] == "closed" and pr["merged"], "PR_NOT_MERGED")
                            source_recoverable(backend, record, worktree, pr, backend.ref("master"))
                            scan = backend.manager_process_hold
                        else:
                            scan = backend.process_hold
                        reason = scan([worktree, backend.root / record["target"]])
                        need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
                        record["lease"] = "handed-back"
                        record["handback"] = proof
                        if member:
                            terminal_disposition(backend, data, record, args)
                            need(pr_facts(backend, record["pr"]) == pr, "PR_MOVED_DURING_HANDBACK")
                            check_source(backend, record)
                            check_seal(backend, record)
                            slot_guard()
                            reason = scan([worktree, backend.root / record["target"]])
                            need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
                        # Lease release and explicit disposition/slot are one
                        # atomic save. Any failed proof leaves the active lease.
                        save()
                        result = record
        print(json.dumps(result, indent=2, sort_keys=True), file=stdout)
        return 1 if args.command == "apply" and result["status"] != "SUCCESS" else 0
    except Hold as error:
        print(json.dumps({"status": "HOLD", "reason": str(error)}), file=stderr)
    except (OSError, ValueError, UnicodeError, KeyError, TypeError):
        print(json.dumps({"status": "HOLD", "reason": "CHECK_FAILED"}), file=stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
