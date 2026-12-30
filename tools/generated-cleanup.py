#!/usr/bin/env python3
"""Opt-in ledger and non-executing retirement plans for dedicated Cargo targets.

This tool never runs Cargo, removes a target, releases a lease on process exit,
or scans for unregistered targets. A plan is a snapshot for review, not permission.
"""
from __future__ import annotations

import argparse
from collections import Counter
from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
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


class Backend:
    """Only external read-only facts. Test fixtures may inject this class at main()."""

    def __init__(self, root=None):
        self.root = Path.home() / ".cache/bdrpg" if root is None else Path(root)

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

    def process_hold(self, paths):
        """No cmdline/env/history reads. CWD/executable and comm only, same UID."""
        try:
            for proc in Path("/proc").iterdir():
                if not proc.name.isdecimal() or int(proc.name) == os.getpid():
                    continue
                try:
                    if proc.stat().st_uid != os.getuid():
                        continue
                    comm = (proc / "comm").read_text().strip()
                    if comm in {"cargo", "rustup", "rustc", "clippy-driver", "bdrpg-editor"}:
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


def target_state(backend, record, *, allow_absent=False):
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
        if selected and selected not in entries and allow_absent:
            return None
        need(set(entries) <= ROOT_ENTRIES, "UNEXPLAINED_TARGET_ROOT_ENTRY")
        for entry in entries - {"CACHEDIR.TAG", ".rustc_info.json"}:
            item = os.stat(entry, dir_fd=target_fd, follow_symlinks=False)
            need(stat.S_ISDIR(item.st_mode), "UNEXPLAINED_TARGET_ROOT_ENTRY")
        need(bool(entries & {"debug", "release"}), "NO_CARGO_PROFILE")
        profile_st = (os.stat(selected, dir_fd=target_fd, follow_symlinks=False)
                      if selected else os.fstat(target_fd))
        need(stat.S_ISDIR(profile_st.st_mode), "PROFILE_REPLACED")
        if previous is not None:
            need(identity(profile_st) == previous["profile_identity"], "PROFILE_REPLACED")
        marker = own_file("CACHEDIR.TAG", dir_fd=target_fd)
        need(marker.splitlines()[:2] == [TAG_SIGNATURE, TAG_CARGO], "INVALID_CARGO_MARKER")
        rustc = own_file(".rustc_info.json", dir_fd=target_fd)
        metadata = strict_json(rustc)
        need(isinstance(metadata, dict) and integer(metadata.get("rustc_fingerprint")) and
             isinstance(metadata.get("outputs"), dict) and isinstance(metadata.get("successes"), dict),
             "INVALID_RUSTC_INFO")
        digest = hashlib.sha256()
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

        def scan(fd, rel, item):
            # All descendant directory walks are descriptor-relative and
            # O_NOFOLLOW. A concurrent replacement cannot redirect this scan
            # into an unrelated user directory.
            fields = metadata_fields(rel, item)
            need(fields == metadata_fields(rel, os.fstat(fd)), "TARGET_CHANGED_DURING_SCAN")
            digest.update(canonical(fields) + b"\n")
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
                    digest.update(canonical(child_fields) + b"\n")
                    inode = (child.st_dev, child.st_ino)
                    links[inode] += 1
                    expected_links[inode] = child.st_nlink
            need(fields == metadata_fields(rel, os.fstat(fd)), "TARGET_CHANGED_DURING_SCAN")

        scan(target_fd, ".", os.fstat(target_fd))
        need(all(links[k] == n for k, n in expected_links.items()), "EXTERNAL_HARDLINK")
        need(identity(target.lstat()) == identity(st), "TARGET_REPLACED")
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


def validate_registry(data):
    need(isinstance(data, dict) and set(data) == {"version", "records"} and
         type(data["version"]) is int and data["version"] == 1 and isinstance(data["records"], dict), "INVALID_REGISTRY")
    targets = []
    for record_id, record in data["records"].items():
        validate_record(record, record_id)
        target = safe_rel(record["target"])
        need(not any(contains(target, old) or contains(old, target) for old in targets),
             "OVERLAPPING_REGISTRATIONS")
        targets.append(target)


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
        fcntl.flock(fd, fcntl.LOCK_EX)
        path = directory / "registry.json"
        if os.path.lexists(path):
            st = path.lstat()
            need(stat.S_IMODE(st.st_mode) == 0o600, "REGISTRY_NOT_PRIVATE")
            data = strict_json(own_file(path, 8 * MAX_METADATA))
        else:
            need(create, "REGISTRY_UNAVAILABLE")
            data = {"version": 1, "records": {}}
        validate_registry(data)

        def save():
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
            finally:
                if os.path.lexists(filename):
                    os.unlink(filename)  # only our private temporary ledger file
        yield data, save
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


def plan(backend, record, worktree, master, evidence_tip, receipt, pr):
    profile = {"all": [], "dev": ["--profile", "dev"], "release": ["--release"]}[record["profile"]]
    target = backend.root / record["target"]
    manifest = worktree / record["manifest"]
    base = ["systemd-run", "--user", "--scope", "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0",
            "--", "env", "-u", "CARGO_TARGET_DIR", "-u", "CARGO_BUILD_TARGET_DIR",
            "-u", "CARGO_BUILD_BUILD_DIR", "-u", "CARGO_BUILD_TARGET",
            f"CARGO_HOME={backend.root / 'cargo'}", f"RUSTUP_HOME={backend.root / 'rustup'}",
            "CARGO_BUILD_JOBS=4", "CARGO_NET_OFFLINE=true", "rustup", "run",
            record["source"]["pin"], "cargo", "clean", "--verbose", "--locked", "--offline",
            "--manifest-path", str(manifest), "--target-dir", str(target), *profile]
    exact = {"record_sha256": sha(canonical(record)), "epoch": record["epoch"],
             "master": master, "evidence_tip": evidence_tip, "receipt_sha256": record["handback"]["sha256"],
             "evidence_pin": record["handback"]["pin"], "pr_head": pr["head"]["sha"],
             "merge_commit": pr["merge_commit_sha"], "cwd": str(manifest.parent),
             "dry_run_argv": [*base, "--dry-run"], "proposed_clean_argv": base,
             "source_head": receipt["source"]["head"]}
    exact["plan_sha256"] = sha(canonical(exact))
    return exact


def report(backend, data, args):
    now = backend.now()
    # A fresh host has not opted in. Do not probe even free space there.
    free = None if data is None else backend.free_space()
    rows = []
    records = {} if data is None else data["records"]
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
            need(record["hold"] is None, "PERSISTENT_" + str(record["hold"]).upper().replace("-", "_"))
            need(record["lease"] == "handed-back", "ACTIVE_LEASE")
            need(record["seal"] is not None and record["seal"]["epoch"] == record["epoch"],
                 "UNSEALED_GENERATION")
            if record["role"] == "baseline":
                latest = baselines.get(record["baseline_group"]) == (
                    record["handback"]["completed_at"], record["id"])
                raise Hold("KEEP_LATEST_BASELINE" if latest else "KEEP_HISTORICAL_BASELINE")
            worktree = check_source(backend, record)
            state = target_state(backend, record, allow_absent=True)
            if state is None:
                rows.append({**row, "status": "ABSENT", "reason": "TARGET_OR_PROFILE_ABSENT"})
                continue
            check_seal(backend, record, state)
            # Native release executables can be exact historical/baseline
            # evidence, even if misclassified as build/control. Hold them all
            # pending a separately reviewed replacement/removal disposition.
            native = backend.root / record["target"] / "release/bdrpg-editor"
            need(record["profile"] == "dev" or not os.path.lexists(native),
                 "KEEP_NATIVE_RELEASE_EXECUTABLE")
            need(not any(r["lease"] == "active" for r in records.values()
                         if r["id"] != record["id"]), "OTHER_ACTIVE_LEASE")
            reason = backend.process_hold([worktree, backend.root / record["target"]])
            need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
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
            check_seal(backend, record)
            reason = backend.process_hold([worktree, backend.root / record["target"]])
            need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
            need(backend.ref(record["handback"]["ref"]) == evidence_tip and
                 backend.ref("master") == master and
                 pr_facts(backend, record["pr"]) == pr, "LIVE_REFS_CHANGED_DURING_CHECK")
            free = backend.free_space()
            conservative = free.get("conservative_available_bytes")
            need(integer(conservative) and conservative >= FLOOR, "FREE_SPACE_GUARD_UNAVAILABLE")
            row.update(status="ELIGIBLE", reason="VERIFIED_REPORT_ONLY",
                       **plan(backend, record, worktree, master, evidence_tip, receipt, pr))
        except Hold as error:
            row.update(status="HOLD", reason=str(error))
        except (OSError, ValueError, UnicodeError, KeyError, TypeError):
            row.update(status="HOLD", reason="CHECK_FAILED")
        rows.append(row)
    # An earlier row's plan cannot survive a later aggregate space failure.
    # Keep diagnostic rows and record the final observed bound, but strip all
    # candidate command plans if that bound is unavailable or unsafe.
    if any(row["status"] == "ELIGIBLE" for row in rows):
        try:
            free = backend.free_space()
        except (Hold, OSError, ValueError, TypeError):
            free = None
        conservative = free.get("conservative_available_bytes") if isinstance(free, dict) else None
        if not integer(conservative) or conservative < FLOOR:
            for row in rows:
                if row["status"] == "ELIGIBLE":
                    for key in ("master", "evidence_tip", "receipt_sha256", "evidence_pin",
                                "pr_head", "merge_commit", "cwd", "dry_run_argv",
                                "proposed_clean_argv", "source_head", "plan_sha256"):
                        row.pop(key, None)
                    row.update(status="HOLD", reason="FREE_SPACE_GUARD_UNAVAILABLE")
    if not rows and (args.id or args.target):
        rows.append({"id": args.id, "target": args.target, "status": "HOLD_UNKNOWN",
                     "reason": "NOT_REGISTERED_NO_INSPECTION"})
    return {"status": "DISABLED" if data is None else "OK", "records": rows,
            "free_space": free, "report_only": True}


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
    c = sub.add_parser("claim", help="renew lease before any reuse; invalidate previous receipt")
    c.add_argument("id")
    h = sub.add_parser("hold", help="persist protection; no automatic unhold")
    h.add_argument("id")
    h.add_argument("--reason", choices=HOLDS, required=True)
    v = sub.add_parser("report", help="check only registered entries; never execute any plan")
    selection = v.add_mutually_exclusive_group()
    selection.add_argument("--id")
    selection.add_argument("--target")
    return p


def main(argv=None, backend=None, stdout=None, stderr=None):
    args = parser().parse_args(argv)
    backend = Backend() if backend is None else backend
    stdout = sys.stdout if stdout is None else stdout
    stderr = sys.stderr if stderr is None else stderr
    try:
        if args.command == "report" and args.target:
            safe_rel(args.target)
        if getattr(args, "id", None):
            need(valid_hex(args.id, ID), "INVALID_RECORD_ID")
        with registry(backend, create=args.command == "register") as (data, save):
            if args.command == "report":
                result = report(backend, data, args)
            elif args.command == "register":
                result = register(backend, args, data)
                save()
            else:
                need(data is not None and args.id in data["records"], "UNKNOWN_REGISTRATION")
                record = data["records"][args.id]
                if args.command == "hold":
                    if record["hold"] is None:
                        record["hold"] = args.reason
                    save()
                    result = record
                elif args.command == "claim":
                    need(record["hold"] is None, "PERSISTENT_HOLD")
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
                        proof = {"epoch": record["epoch"], "completed_at": backend.now(),
                                 "pr_head": pr["head"]["sha"], "ref": args.ref, "pin": args.pin,
                                 "path": args.path, "sha256": args.sha256}
                        verified_receipt(backend, record, worktree, proof, pr)
                        need(pr_facts(backend, record["pr"]) == pr, "PR_MOVED_DURING_HANDBACK")
                        check_source(backend, record)
                        check_seal(backend, record)
                        reason = backend.process_hold([worktree, backend.root / record["target"]])
                        need(reason is None, reason or "RELEVANT_PROCESS_ACTIVE")
                        record["lease"] = "handed-back"
                        record["handback"] = proof
                        save()
                        result = record
        print(json.dumps(result, indent=2, sort_keys=True), file=stdout)
        return 0
    except Hold as error:
        print(json.dumps({"status": "HOLD", "reason": str(error)}), file=stderr)
    except (OSError, ValueError, UnicodeError, KeyError, TypeError):
        print(json.dumps({"status": "HOLD", "reason": "CHECK_FAILED"}), file=stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
