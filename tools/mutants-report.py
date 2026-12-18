#!/usr/bin/env python3
"""Summarize sharded cargo-mutants results as Markdown for a GitHub Actions run summary.

Each argument is a mutants.out folder from one shard. Beside cargo-mutants' own files it holds
run.json, which the workflow writes after cargo-mutants stops:

    {"shard": 1, "shards": 8, "status": 2, "budget_minutes": 100}

`shard` counts from 1. `status` is cargo-mutants' exit status, or 124 when `timeout` stopped it
at the shard's time budget. mutants.json lists every mutant the shard was given, and the
caught, missed, timeout and unviable lists grow as each mutant finishes, so a stopped shard still
reports what it finished.

With --shards N, a shard with no folder is reported as missing, and every run.json must name
the same count. Exits 1 when any shard is
missing, stopped at its budget, failed, or finished fewer mutants than it was given.
"""
import argparse
import json
from pathlib import Path
import sys

KINDS = ("caught", "missed", "timeout", "unviable")
# 0: every mutant caught. 2: some survived. 3: some timed out. cargo-mutants also uses 2 when
# both happen. Both are results to read, not failures.
RESULTS = {0, 2, 3}
# 124: `timeout` sent SIGINT at the budget. 137: it had to send SIGKILL as well.
STOPPED = {124, 137}


def read_lines(path):
    if not path.is_file():
        return None
    return [line for line in path.read_text().splitlines() if line.strip()]


def read_shard(folder):
    run = json.loads((folder / "run.json").read_text())
    shard = {
        "shard": int(run["shard"]),
        "shards": int(run["shards"]),
        "status": int(run["status"]),
        "budget": int(run["budget_minutes"]),
        "lists": {kind: read_lines(folder / f"{kind}.txt") for kind in KINDS},
    }
    try:
        shard["given"] = len(json.loads((folder / "mutants.json").read_text()))
    except (OSError, ValueError):
        shard["given"] = None
    shard["finished"] = sum(len(lines or []) for lines in shard["lists"].values())
    if shard["status"] in STOPPED:
        shard["state"] = "stopped"
    elif shard["status"] not in RESULTS:
        shard["state"] = "failed"
    elif shard["given"] is None or shard["finished"] != shard["given"]:
        shard["state"] = "short"
    else:
        shard["state"] = "complete"
    return shard


def describe(shard):
    given = "?" if shard["given"] is None else shard["given"]
    if shard["state"] == "complete":
        return "complete"
    if shard["state"] == "stopped":
        return f"stopped at its {shard['budget']}-minute budget after {shard['finished']} of {given}"
    if shard["state"] == "failed":
        return f"failed with cargo-mutants exit status {shard['status']}"
    return f"finished {shard['finished']} of {given} mutants"


def report(shards, expected, out):
    shards = sorted(shards, key=lambda s: s["shard"])
    seen = {s["shard"] for s in shards}
    missing = [k for k in range(1, expected + 1) if k not in seen] if expected else []
    problems = [s for s in shards if s["state"] != "complete"]
    total = expected or len(shards)

    single = len(shards) == 1 and not expected
    if single:
        out.write(f"## Mutation testing: shard {shards[0]['shard']} of {shards[0]['shards']}\n\n")
    else:
        out.write("## Mutation testing\n\n")
    if problems or missing:
        finished = "This shard did not finish." if single else \
            f"{total - len(problems) - len(missing)} of {total} shards finished."
        out.write(f"**Incomplete:** {finished} Mutants a shard did not finish were not tested; "
                  "the counts below cover only what finished.\n\n")
        for k in missing:
            out.write(f"- Shard {k}: no results (the job was cancelled, timed out or failed before uploading)\n")
        for s in problems:
            out.write(f"- Shard {s['shard']}: {describe(s)}\n")
        out.write("\n")
    elif single:
        out.write("This shard finished every mutant it was given.\n\n")
    else:
        out.write(f"All {total} shards finished every mutant they were given.\n\n")

    out.write("| Shard | Exit status | Finished | Caught | Missed | Timed out | Unviable |\n")
    out.write("|---|---|---|---|---|---|---|\n")
    sums = dict.fromkeys(("finished", "given") + KINDS, 0)
    for s in shards:
        cells = []
        for kind in KINDS:
            lines = s["lists"][kind]
            cells.append("not produced" if lines is None else str(len(lines)))
            sums[kind] += len(lines or [])
        given = "?" if s["given"] is None else s["given"]
        sums["finished"] += s["finished"]
        sums["given"] += s["given"] or 0
        out.write(f"| {s['shard']} of {s['shards']} | {s['status']} | {s['finished']} of {given} | "
                  + " | ".join(cells) + " |\n")
    if len(shards) > 1:
        out.write(f"| **All** | | **{sums['finished']} of {sums['given']}** | "
                  + " | ".join(f"**{sums[k]}**" for k in KINDS) + " |\n")

    survivors = sorted(line for s in shards for line in (s["lists"]["missed"] or []))
    if survivors:
        out.write("\n### Survived (no test failed)\n\n```\n")
        out.write("\n".join(survivors))
        out.write("\n```\n")
    return 1 if problems or missing else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--shards", type=int, help="expected number of shards; a shard with no folder is missing")
    parser.add_argument("folders", nargs="*", type=Path, help="one mutants.out folder per shard")
    args = parser.parse_args()
    shards = []
    for folder in args.folders:
        try:
            shards.append(read_shard(folder))
        except (OSError, ValueError, KeyError, TypeError) as err:
            print(f"mutants-report: {folder}: unreadable run.json: {err}", file=sys.stderr)
            return 1
    numbers = [s["shard"] for s in shards]
    if len(numbers) != len(set(numbers)):
        print(f"mutants-report: the same shard appears twice: {sorted(numbers)}", file=sys.stderr)
        return 1
    if not shards and not args.shards:
        parser.error("give at least one folder, or --shards")
    counts = {s["shards"] for s in shards} | ({args.shards} if args.shards else set())
    if len(counts) > 1 or any(not 1 <= s["shard"] <= s["shards"] for s in shards):
        print(f"mutants-report: shards disagree on the shard count: {sorted(counts)}, "
              f"shards {sorted(numbers)}", file=sys.stderr)
        return 1
    status = report(shards, args.shards, sys.stdout)
    if status:
        print("mutants-report: the mutation run is incomplete; see the summary", file=sys.stderr)
    return status


if __name__ == "__main__":
    sys.exit(main())
