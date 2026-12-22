#!/usr/bin/env python3
"""Predict whether a Verify run needs its real-browser steps. A shadow report: it skips nothing.

classify  Print the prediction for the current GitHub Actions event (browser-scope.yml).
map       Compare tools/browser-scope.json with the committed tree; --write refreshes it.
report    Compare past predictions with what the real Verify runs did, with timings.

Anything unknown, unproven or broken predicts "run". See docs/development/BROWSER-SCOPE.md.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
from statistics import median
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
MAP = "tools/browser-scope.json"
MARK = "browser-scope: "
RUN, SKIP = "would run", "would skip"
VERIFY, SHADOW, JOB = "verify.yml", "browser-scope.yml", "verify"
INSTALL = "Run npx playwright install --with-deps --only-shell chromium"
TEST = "Run npx playwright test"
SETUP = ("Run npm ci", INSTALL)
ZERO = "0" * 40

# The files that build, set up or run the browser step, apart from the page's own source and contents.
PINNED = (".cargo", ".github/workflows/verify.yml", "Cargo.lock", "Cargo.toml", "crates/editor-model/Cargo.toml",
          "editor/build.py", "package.json", "package-lock.json", "playwright.config.mjs", "rust-toolchain.toml",
          "tests/browser")
# Lines that name the page or its browser tools, wherever they are.
WORDS = ("Passage Workshop", "editor/build", "playwright", "npm ", "npx ")
# Prose and stored evidence, which no build or test step runs, and this tool itself.
NOT_CODE = (":!*.md", ":!docs/reviews/evidence", ":!package-lock.json", ":!tools/browser-scope.*",
            ":!tests/browser-scope.py", ":!.github/workflows/browser-scope.yml")


class NeedsRun(Exception):
    """The reason a prediction is "would run"."""


def need(condition, reason):
    if not condition:
        raise NeedsRun(reason)


class Repo:
    """Read-only questions about commits, fetching a missing commit when there is a remote."""

    def __init__(self, path=ROOT):
        self.path = path

    def git(self, *args, ok=(0,)):
        done = subprocess.run(["git", "-C", str(self.path), *args], capture_output=True, timeout=120)
        if done.returncode not in ok:
            raise RuntimeError(f"git {args[0]} failed: {done.stderr.decode(errors='replace').strip()[:200]}")
        return done.stdout.decode(errors="surrogateescape")

    def has(self, commit):
        return subprocess.run(["git", "-C", str(self.path), "cat-file", "-e", f"{commit}^{{tree}}"],
                              capture_output=True).returncode == 0

    def fetch(self, *commits):
        missing = [commit for commit in commits if not self.has(commit)]
        if missing:
            # In CI's shallow clone, one commit is enough. Asking for a depth would cut a full clone's history.
            shallow = self.git("rev-parse", "--is-shallow-repository").strip() == "true"
            subprocess.run(["git", "-C", str(self.path), "fetch", "-q", "--no-tags", "--no-write-fetch-head",
                            *(["--depth=1"] if shallow else []), "origin", *missing], capture_output=True, timeout=120)

    def fetch_one(self, commit):
        self.fetch(commit)
        need(self.has(commit), f"commit {commit[:12]} is unavailable")

    def tree(self, commit):
        return self.git("rev-parse", f"{commit}^{{tree}}").strip()

    def parents(self, commit):
        # The commit object keeps its real parents in a shallow clone, where `rev-parse ^1` fails.
        header = self.git("cat-file", "commit", commit).split("\n\n", 1)[0]
        return [line[7:] for line in header.splitlines() if line.startswith("parent ")]

    def changes(self, old, new):
        """(status, old mode, new mode, path) for every path that differs; a rename is a D and an A."""
        fields = self.git("diff-tree", "-r", "-z", "--raw", "--no-renames", old, new).split("\0")[:-1]
        return [(meta.split()[4], meta.split()[0].lstrip(":"), meta.split()[1], path)
                for meta, path in zip(fields[::2], fields[1::2], strict=True)]

    def show_map(self, commit):
        return json.loads(self.git("show", f"{commit}:{MAP}"))


def current_map(repo, commit, allow):
    """What the reviewed map has to say about this commit's tree."""
    entries = [line.split("\t", 1) for line in repo.git("ls-tree", "-r", "-z", commit).split("\0")[:-1]]
    pinned = repo.git("ls-tree", "-r", "-z", commit, "--", *PINNED).split("\0")[:-1]
    needles = [Path(path).stem for path in allow] + list(WORDS)
    found = repo.git("grep", "-a", "-z", "-F", *(arg for n in needles for arg in ("-e", n)),
                     commit, "--", *NOT_CODE, ok=(0, 1))
    mentions = (line.removeprefix(f"{commit}:").split("\0", 1) for line in found.split("\n")[:-1])
    return {
        "allow": sorted(allow),
        "pinned": {line.split("\t")[1]: line.split()[2] for line in pinned},
        "root": sorted(repo.git("ls-tree", "--name-only", "-z", commit).split("\0")[:-1]),
        "links": sorted(path for meta, path in entries if meta.split()[0] not in ("100644", "100755")),
        "mentions": sorted(f"{path}: {text.strip()}" for path, text in mentions),
    }


def map_changes(reviewed, current):
    """Short descriptions of where the tree no longer matches the reviewed map."""
    out = []
    for key in ("pinned", "root", "links", "mentions"):
        old, new = reviewed[key], current[key]
        if isinstance(old, dict):
            old, new = [f"{k} {v[:12]}" for k, v in old.items()], [f"{k} {v[:12]}" for k, v in new.items()]
        out += [f"{key}: + {item}" for item in new if item not in old]
        out += [f"{key}: - {item}" for item in old if item not in new]
    # A repeated line would pass the two checks above.
    return out or ([] if reviewed == current else ["entries repeated or reordered"])


def parse_time(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def find_baseline(api, repository, branch, commit, cutoff):
    """The green Verify push run that really ran the browser tests on `commit` before `cutoff`."""
    runs = api(f"repos/{repository}/actions/workflows/{VERIFY}/runs?event=push&head_sha={commit}&per_page=100")
    runs = [run for run in runs["workflow_runs"]
            if run["head_sha"] == commit and run["event"] == "push" and run["head_branch"] == branch
            and run["head_repository"]["full_name"] == repository]
    need(runs, "the baseline has no Verify push run")
    for run in runs:
        jobs = [job for job in api(f"repos/{repository}/actions/runs/{run['id']}/jobs?per_page=100")["jobs"]
                if job["name"] == JOB]
        need(len(jobs) == 1, "the baseline's Verify job is unclear")
        [job] = jobs
        need(job["completed_at"] and parse_time(job["completed_at"]) <= cutoff,
             "the baseline's Verify run had not finished")
        need(job["conclusion"] == "success", "the baseline's Verify run did not pass")
        tests = [step["conclusion"] for step in job["steps"] if step["name"] == TEST]
        need(tests == ["success"], "the baseline did not run the browser tests")
    return runs[0]["id"]


def decide(repo, api, event, cutoff, replay=False):
    """The prediction for one event: a dict with `event`, `sha`, `prediction` and `reason`.

    `event` holds name, ref, sha, repository, default_branch, and for a push before, after and
    forced, or for a pull request head and base_ref. A replay may use a tree older than the map.
    """
    out = {"schema": 1, "event": event["name"], "ref": event["ref"], "sha": event["sha"], "prediction": RUN}
    try:
        sha, name, ref = event["sha"], event["name"], event["ref"]
        out["tree"] = repo.tree(sha)
        if name == "push":
            need(ref.startswith("refs/heads/"), "not a branch push")
            branch = ref.removeprefix("refs/heads/")
            need(branch != event["default_branch"], f"{branch} always runs")
            need(event["after"] == sha, "the push's commit is not the one tested")
            need(event["before"] and event["before"] != ZERO, "a new branch has no earlier run")
            need(event["forced"] is False, "a forced push")
            base = event["before"]
        elif name == "pull_request":
            need(re.fullmatch(r"refs/pull/\d+/merge", ref), "not a pull request's merge commit")
            branch = event["default_branch"]
            need(event["base_ref"] == branch, f"the pull request is not into {branch}")
            parents = repo.parents(sha)
            need(len(parents) == 2 and parents[1] == event["head"],
                 "the tested commit is not the merge of this pull request's head")
            base = parents[0]
        else:
            need(False, f"unsupported event {name}")
        repo.fetch_one(base)
        out |= {"base": base, "base_tree": repo.tree(base)}

        changes = repo.changes(base, sha)
        out["changed"] = len(changes)
        need(changes, "no file changed since the baseline; reuse of identical trees is only measured")
        reviewed = None
        if repo.git("ls-tree", sha, "--", MAP):
            reviewed = repo.show_map(sha)
        need(reviewed or replay, "the tested tree has no dependency map")
        allow = (reviewed or replay)["allow"]
        for status, old_mode, new_mode, path in changes:
            need(path in allow, f"{path} is not on the allowlist")
            need(status == "M" and old_mode == new_mode == "100644", f"{path} was not simply edited")
        if reviewed:
            stale = map_changes(reviewed, current_map(repo, sha, allow))
            need(not stale, f"the dependency map needs review ({len(stale)}): {'; '.join(stale[:3])}")
            if name == "push":
                # A pull request that changes the map shows it as a change. A push may follow one that already did.
                default = api(f"repos/{event['repository']}/contents/{MAP}?ref={event['default_branch']}")
                need(default["sha"] == repo.git("rev-parse", f"{sha}:{MAP}").strip(),
                     f"the dependency map is not the one on {event['default_branch']}")
        else:
            out["map"] = "older than the dependency map, so not checked"
        out["baseline"] = find_baseline(api, event["repository"], branch, base, cutoff)
        out |= {"prediction": SKIP, "reason": "only allowlisted documents were edited since a green browser run"}
    except NeedsRun as reason:
        out["reason"] = str(reason)
    except Exception as error:  # Whatever breaks, the browser tests run.
        out["reason"] = f"could not decide: {type(error).__name__}: {error}"[:300]
    return out


def gh(path, raw=False):
    """GitHub's answer as JSON, or the whole response with its headers when `raw`."""
    done = subprocess.run(["gh", "api", *(["-i"] if raw else []), path], capture_output=True, timeout=60)
    if done.returncode:
        raise RuntimeError(f"gh api {path.split('?')[0]}: {done.stderr.decode(errors='replace').strip()[:200]}")
    return done.stdout.decode(errors="replace") if raw else json.loads(done.stdout)


def actions_event(env):
    """The current event, from what GitHub Actions gives every step."""
    payload = json.loads(Path(env["GITHUB_EVENT_PATH"]).read_text())
    event = {"name": env["GITHUB_EVENT_NAME"], "ref": env["GITHUB_REF"], "sha": env["GITHUB_SHA"],
             "repository": env["GITHUB_REPOSITORY"], "default_branch": payload["repository"]["default_branch"]}
    if event["name"] == "push":
        event |= {key: payload[key] for key in ("before", "after", "forced")}
    elif event["name"] == "pull_request":
        event |= {"head": payload["pull_request"]["head"]["sha"], "base_ref": payload["pull_request"]["base"]["ref"]}
    return event


def classify(env, repo, api, now):
    try:
        event = actions_event(env)
        need(repo.git("rev-parse", "HEAD").strip() == event["sha"], "the checkout is not the event's commit")
        need(not repo.git("status", "--porcelain", "--untracked-files=all"), "the checkout has changes")
    except Exception as error:
        reason = str(error) if isinstance(error, NeedsRun) else f"could not read the event: {type(error).__name__}"
        out = {"schema": 1, "prediction": RUN, "reason": reason}
    else:
        out = decide(repo, api, event, now)
    return out | {"decided_at": now.strftime("%Y-%m-%dT%H:%M:%SZ")}


def seconds(start, end):
    return round((parse_time(end) - parse_time(start)).total_seconds()) if start and end else None


def tested_commit(log):
    """The commit actions/checkout says it left checked out."""
    found = re.search(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})\s", log)
    return found and found[1]


def recorded(log):
    """The prediction line in a browser-scope job log."""
    lines = [line.split(MARK, 1)[1] for line in log.splitlines() if re.match(r"\S+Z " + MARK + r"\{", line)]
    return json.loads(lines[-1]) if lines else None


def observe(api, repository, run):
    """What one finished Verify run tested, how long it took and how its browser tests ended."""
    jobs = [job for job in api(f"repos/{repository}/actions/runs/{run['id']}/jobs?filter=all&per_page=100")["jobs"]
            if job["name"] == JOB]
    # A retry replaces the run's result, so failures that went away are only in the earlier attempts.
    attempts = [{step["name"]: step for step in job["steps"]}
                for job in sorted(jobs, key=lambda job: job["run_attempt"])]
    job, steps = max(jobs, key=lambda job: job["run_attempt"]), attempts[-1]
    results = [attempt.get(TEST, {}).get("conclusion") for attempt in attempts]

    def spent(name):
        step = steps.get(name)
        return seconds(step["started_at"], step["completed_at"]) if step else None

    row = {"id": run["id"], "url": run["html_url"], "event": run["event"], "branch": run["head_branch"],
           "tip": run["head_sha"], "attempt": run["run_attempt"], "conclusion": job["conclusion"],
           "started_at": job["started_at"],
           "queue": seconds(job["created_at"], job["started_at"]),
           "total": seconds(job["started_at"], job["completed_at"]),
           "npm": spent("Run npm ci"), "install": spent(INSTALL), "tests": spent(TEST),
           "setup_failures": sum(attempt.get(name, {}).get("conclusion") == "failure"
                                 for attempt in attempts for name in SETUP),
           "browser": "failure" if "failure" in results else results[-1]}
    row["sha"] = tested_commit(api(f"repos/{repository}/actions/jobs/{job['id']}/logs", raw=True))
    return row


def replay(repo, api, repository, row, pushes, allow):
    """What `decide` would have said when this run's job started, rebuilt from GitHub's records."""
    sha, branch = row["sha"], row["branch"]
    try:
        need(sha, "the log does not name the tested commit")
        repo.fetch_one(sha)
        event = {"name": row["event"], "sha": sha, "repository": repository, "default_branch": "master"}
        if row["event"] == "push":
            event |= {"ref": f"refs/heads/{branch}", "after": sha}
            before = pushes.get((event["ref"], sha))
            need(before or branch == "master", "no record of the push")
            event |= before or {}
        else:
            # The run doesn't name the base branch, but a merge into another branch has no master baseline.
            event |= {"ref": "refs/pull/0/merge", "head": row["tip"], "base_ref": "master"}
        return decide(repo, api, event, parse_time(row["started_at"]), replay={"allow": allow})
    except NeedsRun as reason:
        return {"prediction": RUN, "reason": str(reason)}


def finished_runs(api, repository, workflow, count):
    """The newest finished push and pull request runs of a workflow."""
    out = []
    for page in range(1, (count - 1) // 100 + 2):
        got = api(f"repos/{repository}/actions/workflows/{workflow}/runs?status=completed&per_page=100&page={page}")
        out += got["workflow_runs"]
    return [run for run in out[:count] if run["event"] in ("push", "pull_request") and run["conclusion"] != "cancelled"]


def push_records(api, repository, since):
    """What each push since `since` replaced. The activity log keeps that; the run records don't."""
    out, path = {}, f"repos/{repository}/activity?per_page=100"
    while path:
        headers, body = re.split(r"\r?\n\r?\n", api(path, raw=True), maxsplit=1)
        got = json.loads(body)
        for entry in got:
            out[entry["ref"], entry["after"]] = {"before": entry["before"],
                                                 "forced": entry["activity_type"] == "force_push"}
        cursor = re.search(r'[?&]after=([^&>]+)[^>]*>; rel="next"', headers)
        more = cursor and got and parse_time(got[-1]["timestamp"]) >= since
        path = f"repos/{repository}/activity?per_page=100&after={cursor[1]}" if more else None
    return out


def collect(repo, api, repository, limit):
    allow = json.loads((ROOT / MAP).read_text())["allow"]
    runs = finished_runs(api, repository, VERIFY, limit)
    try:
        shadow_runs = finished_runs(api, repository, SHADOW, limit)
    except RuntimeError:  # The workflow isn't on GitHub yet.
        shadow_runs = []
    if not runs:
        return []
    pushes = push_records(api, repository, min(parse_time(run["created_at"]) for run in runs))

    def shadow(run):
        [job] = api(f"repos/{repository}/actions/runs/{run['id']}/jobs")["jobs"]
        return (run["event"], run["head_branch"], run["head_sha"]), recorded(
            api(f"repos/{repository}/actions/jobs/{job['id']}/logs", raw=True))

    with ThreadPoolExecutor(8) as pool:
        shadows = {}
        for key, record in pool.map(shadow, shadow_runs):
            if record:
                shadows.setdefault(key, {})[record.get("sha")] = record
        rows = list(pool.map(lambda run: observe(api, repository, run), runs))
    # Fetching in batches is quicker. A batch with a lost commit brings nothing, and `replay` then asks one by one.
    tested = [row["sha"] for row in rows if row["sha"]]
    for start in range(0, len(tested), 50):
        repo.fetch(*tested[start:start + 50])
    for row in rows:
        # One event starts both workflows, so they share the branch tip and the tested commit. A prediction
        # that couldn't read its event names no commit.
        same = shadows.get((row["event"], row["branch"], row["tip"]), {})
        found = same.get(row["sha"]) or same.get(None)
        row["source"] = "live" if found else "replayed"
        # One at a time: a replay fetches commits into the clone.
        found = found or replay(repo, api, repository, row, pushes, allow)
        row |= {key: found.get(key) for key in ("tree", "base", "prediction", "reason")}
    return rows


def tail(row):
    return sum(row[key] or 0 for key in ("npm", "install", "tests"))


def missed(row):
    """A prediction to skip browser tests that then failed, in any attempt."""
    return row["prediction"] == SKIP and row["browser"] == "failure"


def render(rows):
    """The report as Markdown."""
    out = [f"{len(rows)} finished Verify runs. Seconds are medians unless stated; nothing was skipped.", "",
           "| Event | Source | Prediction | Runs | Queue | Total | npm ci | Chromium setup | Tests | "
           "Setup failures | Retried |",
           "| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
    groups = {}
    for row in rows:
        event = "push to master" if row["event"] == "push" and row["branch"] == "master" else row["event"]
        groups.setdefault((event, row["source"], row["prediction"]), []).append(row)
    for key, group in sorted(groups.items()):
        def mid(field):
            values = [row[field] for row in group if row[field] is not None]
            return round(median(values)) if values else "none"
        out.append("| " + " | ".join(map(str, (*key, len(group), *map(mid, (
            "queue", "total", "npm", "install", "tests")), sum(r["setup_failures"] for r in group),
            sum(r["attempt"] > 1 for r in group)))) + " |")
    skips = [row for row in rows if row["prediction"] == SKIP]
    out += ["", f"Would skip: {len(skips)} runs, {sum(map(tail, skips))} s of browser steps in all.",
            f"Missed cases (would skip, but the browser tests failed): {sum(map(missed, rows))}. "
            f"Unproven (would skip, but they never finished): "
            f"{sum(row['browser'] not in ('success', 'failure') for row in skips)}.", ""]
    out += [f"- [{r['id']}]({r['url']}) {r['event']} on `{r['branch']}`, {r['source']}: "
            f"browser tests {r['browser'] or 'not run'}, {tail(r)} s{' **MISSED**' if missed(r) else ''}"
            for r in skips]
    reasons = {}
    for row in rows:
        if row["prediction"] == RUN:
            reason = re.sub(r"(?s)^.* (is not on the allowlist|was not simply edited)$", r"a path \1", row["reason"])
            reason = re.sub(r"needs review .*", "needs review", reason)
            reasons[reason] = reasons.get(reason, 0) + 1
    out += ["", "| Why it would run | Runs |", "| --- | ---: |"]
    out += [f"| {reason} | {n} |" for reason, n in sorted(reasons.items(), key=lambda item: -item[1])]
    trees = {}
    for row in rows:
        if row["tree"] and row["conclusion"] == "success":
            trees.setdefault(row["tree"], []).append(row)
    repeats = [sorted(group, key=lambda r: r["id"])[1:] for group in trees.values() if len(group) > 1]
    extra = [row for group in repeats for row in group]
    out += ["", f"Identical trees tested more than once: {len(repeats)} trees, {len(extra)} repeat runs, "
                f"{sum(r['total'] for r in extra)} s of job time, {sum(map(tail, extra))} s of it browser steps. "
                "This is an observation, not part of the prediction."]
    return "\n".join(out)


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("classify")
    commands.add_parser("map").add_argument("--write", action="store_true")
    report = commands.add_parser("report")
    report.add_argument("--repository", default="TrainerX493/BDRPG")
    report.add_argument("--limit", type=int, default=100, help="how many recent Verify runs to read")
    report.add_argument("--json", help="also write one row per run to this file")
    args = parser.parse_args(argv)
    if args.command == "classify":
        out = classify(os.environ, Repo(), gh, datetime.now(timezone.utc))
        print(MARK + json.dumps(out, sort_keys=True))
        if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
            Path(summary).open("a").write(
                f"Shadow report only: every Verify step still runs.\n\n```json\n{json.dumps(out, indent=2)}\n```\n")
        return 0
    if args.command == "map":
        repo = Repo()
        reviewed = json.loads((ROOT / MAP).read_text())
        current = current_map(repo, "HEAD", reviewed["allow"])
        if args.write:
            (ROOT / MAP).write_text(json.dumps(current, indent=2) + "\n")
            return 0
        stale = map_changes(reviewed, current)
        print("\n".join(stale) or "The dependency map matches HEAD.")
        return 1 if stale else 0
    rows = collect(Repo(), gh, args.repository, args.limit)
    if args.json:
        Path(args.json).write_text("".join(json.dumps(row, sort_keys=True) + "\n" for row in rows))
    print(render(rows))
    return 1 if any(map(missed, rows)) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
