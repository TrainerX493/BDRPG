#!/usr/bin/env python3
"""Summarize sharded cargo-mutants results as Markdown for a GitHub Actions run summary.

Each shard's results are a folder that holds run.json and the mutants.out folder that
`cargo mutants -o FOLDER` writes. The workflow writes run.json before cargo-mutants starts, with a
null status, and again after it stops:

    {"shard": 1, "shards": 8, "status": 2, "budget_minutes": 100, "minutes": 43}

`shard` counts from 1. `status` is cargo-mutants' exit status, 124 (or 137) when `timeout` stopped
it at the shard's time budget, or null when the job ended before cargo-mutants did. `minutes` is how
long cargo-mutants ran, rounded up, or null (or absent) when unknown. mutants.json
lists every mutant the shard was given, and the caught, missed, timeout and unviable lists grow as
each mutant finishes, so a stopped shard still reports what it finished.

Give shard folders as arguments, or --root DIR to find run.json files and numbered mutants-shard-N
artifact folders. A lone artifact can unpack directly into DIR instead of a numbered folder; its
results can't be attributed to a shard without readable run.json. With --shards N, each run.json
must name the same count and every shard with no attributable artifact is reported. Exits 1 when
anything is missing, unreadable, stopped, failed or short.
A shard that finished but used more than NEAR of its budget gets a note, so shards can be added
before one runs out; that alone doesn't fail.
"""
import argparse
import json
from pathlib import Path
import re
import sys

KINDS = ("caught", "missed", "timeout", "unviable")
# 0: every mutant caught. 2: some survived. 3: some timed out (cargo-mutants 27 also uses 3 when
# some survived as well). These are results to read, not failures.
RESULTS = {0, 2, 3}
# 124: `timeout` sent SIGINT at the budget. 137: it had to send SIGKILL as well.
STOPPED = {124, 137}
SHARD_ARTIFACT = re.compile(r"mutants-shard-([1-9][0-9]*)")
NAME = re.compile(r"^(.*?):(\d+):(\d+): (.*)$")
NEAR = 0.7


def read_lines(path):
    if not path.is_file():
        return None
    # A torn last line can hold a broken character; it still counts as one line.
    return [line for line in path.read_text(errors="replace").splitlines() if line.strip()]


def read_shard(folder):
    run = json.loads((folder / "run.json").read_text())
    status = run["status"]
    shard = {
        "shard": int(run["shard"]),
        "shards": int(run["shards"]),
        "status": None if status is None else int(status),
        "budget": int(run["budget_minutes"]),
        "minutes": None if run.get("minutes") is None else int(run["minutes"]),
        "lists": {kind: read_lines(folder / "mutants.out" / f"{kind}.txt") for kind in KINDS},
    }
    try:
        shard["given"] = len(json.loads((folder / "mutants.out" / "mutants.json").read_text()))
    except (OSError, ValueError, TypeError):
        shard["given"] = None
    shard["finished"] = sum(len(lines or []) for lines in shard["lists"].values())
    if shard["status"] is None:
        shard["state"] = "unfinished"
    elif shard["status"] == 137 and shard["minutes"] is not None and shard["minutes"] < shard["budget"]:
        # Killed before `timeout` sent anything, such as by the out-of-memory killer. 124 comes
        # only from `timeout` itself, at the budget.
        shard["state"] = "killed"
    elif shard["status"] in STOPPED:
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
    if shard["state"] == "stopped":
        return f"stopped at its {shard['budget']}-minute budget after {shard['finished']} of {given}"
    if shard["state"] == "killed":
        return (f"was stopped with exit status {shard['status']} after {shard['minutes']} minutes, "
                f"before its {shard['budget']}-minute budget, after {shard['finished']} of {given}")
    if shard["state"] == "unfinished":
        return (f"the job ended before cargo-mutants did (cancelled or out of time), "
                f"after {shard['finished']} of {given}")
    if shard["state"] == "failed":
        return f"failed with cargo-mutants exit status {shard['status']}"
    return f"finished {shard['finished']} of {given} mutants"


def survivor_order(line):
    """Sort by file, then line and column as numbers, so line 40 comes before line 118."""
    match = NAME.match(line)
    if not match:
        return (line, 0, 0, "")
    return (match[1], int(match[2]), int(match[3]), match[4])


def report(shards, unreadable, expected, out, *, anonymous_upload=False):
    shards = sorted(shards, key=lambda s: s["shard"])
    # A numbered artifact without usable metadata is uncountable, not absent.
    uploaded = {int(match[1]) for folder, _ in unreadable if (match := SHARD_ARTIFACT.fullmatch(folder.name))}
    seen = {s["shard"] for s in shards} | uploaded
    missing = [k for k in range(1, expected + 1) if k not in seen] if expected else []
    problems = [s for s in shards if s["state"] != "complete"]
    near = [s for s in shards if s["state"] == "complete" and s["minutes"] is not None
            and s["minutes"] > NEAR * s["budget"]]
    total = expected or len(seen)
    single = len(shards) == 1 and not expected and not unreadable
    incomplete = bool(problems or missing or unreadable)

    if single:
        out.write(f"## Mutation testing: shard {shards[0]['shard']} of {shards[0]['shards']}\n\n")
    else:
        out.write("## Mutation testing\n\n")
    if incomplete:
        if single:
            finished = "This shard did not finish."
        elif anonymous_upload and not shards:
            finished = (f"0 of {total} shards could be verified as finished." if total
                        else "No shards could be identified.")
        else:
            finished = f"{len(shards) - len(problems)} of {total} shards finished."
        out.write(f"**Incomplete:** {finished} "
                  "Only finished outcomes that could be attributed to a shard are counted.\n\n")
        no_results = ("no results could be attributed to this shard" if anonymous_upload else
                      "no results (the job was cancelled, timed out or failed before uploading)")
        for k in missing:
            out.write(f"- Shard {k}: {no_results}\n")
        for s in problems:
            out.write(f"- Shard {s['shard']}: {describe(s)}\n")
        for folder, err in unreadable:
            out.write(f"- `{folder}`: {err}\n")
        out.write("\n")
    elif single:
        out.write("This shard finished every mutant it was given.\n\n")
    else:
        out.write(f"All {total} shards finished every mutant they were given.\n\n")

    for s in near:
        out.write(f"**Near the budget:** shard {s['shard']} took {s['minutes']} of its {s['budget']} minutes. "
                  "Add shards before one runs out (see WORKFLOW.md).\n\n")

    if shards:
        out.write("| Shard | Exit status | Finished | Caught | Missed | Timed out | Unviable | Minutes |\n")
        out.write("|---|---|---|---|---|---|---|---|\n")
        sums = dict.fromkeys(("finished", "given") + KINDS, 0)
        for s in shards:
            cells = []
            for kind in KINDS:
                lines = s["lists"][kind]
                cells.append("not produced" if lines is None else str(len(lines)))
                sums[kind] += len(lines or [])
            sums["finished"] += s["finished"]
            sums["given"] += s["given"] or 0
            given = "?" if s["given"] is None else s["given"]
            status = "none" if s["status"] is None else s["status"]
            minutes = "?" if s["minutes"] is None else s["minutes"]
            out.write(f"| {s['shard']} of {s['shards']} | {status} | {s['finished']} of {given} | "
                      + " | ".join(cells) + f" | {minutes} |\n")
        if len(shards) > 1:
            label = "Reported shards" if incomplete else "All"
            given = "?" if any(s["given"] is None for s in shards) else sums["given"]
            out.write(f"| **{label}** | | **{sums['finished']} of {given}** | "
                      + " | ".join(f"**{sums[k]}**" for k in KINDS) + " | |\n")

    survivors = sorted((line for s in shards for line in (s["lists"]["missed"] or [])), key=survivor_order)
    if survivors:
        # A fence longer than any run of backticks in the names, so a name can't end the block.
        longest = max((len(run) for line in survivors for run in re.findall("`+", line)), default=0)
        fence = "`" * max(3, longest + 1)
        out.write(f"\n### Survived (no test failed)\n\n{fence}\n")
        out.write("\n".join(survivors))
        out.write(f"\n{fence}\n")
    return int(incomplete)


def refuse(message):
    """Write a summary that says why there is no table, and fail."""
    sys.stdout.write(f"## Mutation testing\n\n**Cannot summarize:** {message}\n")
    print(f"mutants-report: {message}", file=sys.stderr)
    return 1


def discover_folders(root):
    metadata = {path.parent for path in root.rglob("run.json")}
    # An artifact's run.json may be nested inside its extraction folder. Count the result
    # folder, not also the outer directory named after the artifact.
    wrappers = {parent for folder in metadata for parent in folder.parents}
    artifacts = {folder for folder in (root, *root.rglob("mutants-shard-*"))
                 if SHARD_ARTIFACT.fullmatch(folder.name) and folder.is_dir()}
    return sorted(metadata | (artifacts - wrappers))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--shards", type=int, help="expected number of shards; a shard with no folder is missing")
    parser.add_argument("--root", type=Path, help="find run.json files and mutants-shard-N artifact folders")
    parser.add_argument("folders", nargs="*", type=Path, help="one folder per shard, holding run.json and mutants.out")
    args = parser.parse_args()
    folders = list(args.folders)
    flattened = None
    if args.root:
        discovered = discover_folders(args.root)
        folders += discovered
        # A lone match is unpacked directly into --root by download-artifact. Without usable
        # run.json, only a numbered folder identifies which shard uploaded.
        if not SHARD_ARTIFACT.fullmatch(args.root.name):
            if discovered == [args.root]:
                flattened = args.root
            elif not discovered and (args.root / "mutants.out").is_dir():
                flattened = args.root
                folders.append(flattened)
    if not folders and not args.shards:
        parser.error("give at least one folder, --root, or --shards")
    shards, unreadable = [], []
    for folder in folders:
        try:
            shards.append(read_shard(folder))
        except FileNotFoundError:
            message = "no run.json, so its results can't be counted"
            if folder == flattened:
                message = ("anonymous artifact has no run.json, "
                           "so its shard is unknown and its results can't be counted")
            unreadable.append((folder, message))
        except (OSError, ValueError, KeyError, TypeError) as err:
            message = f"unreadable run.json ({err.__class__.__name__}: {err})"
            if folder == flattened:
                message += "; the artifact's shard is unknown and its results can't be counted"
            unreadable.append((folder, message))
    numbers = sorted(s["shard"] for s in shards)
    if len(numbers) != len(set(numbers)):
        return refuse(f"the same shard appears twice: {numbers}")
    counts = {s["shards"] for s in shards} | ({args.shards} if args.shards else set())
    if len(counts) > 1 or any(not 1 <= s["shard"] <= s["shards"] for s in shards):
        return refuse(f"shards disagree on the shard count: {sorted(counts)}, shards {numbers}")
    anonymous_upload = any(folder == flattened for folder, _ in unreadable)
    status = report(shards, unreadable, args.shards, sys.stdout, anonymous_upload=anonymous_upload)
    if status:
        print("mutants-report: the mutation run is incomplete; see the summary", file=sys.stderr)
    return status


if __name__ == "__main__":
    sys.exit(main())
