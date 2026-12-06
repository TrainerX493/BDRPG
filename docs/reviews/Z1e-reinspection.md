# Z1e · Reinspection of the Z1d corrections

- **Scope:** BDRPG commit `954d75e` (on `11c5102`), the corrections for Z1d's findings D1–D4, as claimed in the "Z1d findings" section of [Z1-resolution.md](Z1-resolution.md). My checkout's head is `968afb0`, which only adds the brief. I also looked for regressions in the files the commit touches. Z1, Z1b, Z1c and Z1d verified everything else, and I did not redo it.
- **Reviewer role:** independent reviewer following `docs/reviews/briefs/Z1e-reinspection.md` and `docs/INDEPENDENT-REVIEWER-PROMPT.md`. I did not review Z1, Z1b, Z1c or Z1d, and I did not implement the change. I read AGENTS.md, [Z1d-reinspection.md](Z1d-reinspection.md) and the resolution.
- **What I changed:** I edited no tracked file. I committed, pushed and published nothing, and I touched no GitHub issue or PR. This report is the only file I created in the worktree, and it is uncommitted.
- **Side effects outside the worktree, all reverted:**
  - I built the probe in debug into a scratch `CARGO_TARGET_DIR` and ran the workspace tests in another scratch target. I deleted both, along with my scratch captures and helper scripts.
  - The capture runs opened probe windows. The script closed all of them except the deliberate orphan from run 3e (pid 636493), which I killed. At the end, `pgrep -a bdrpg-desktop` finds nothing, and `git status --porcelain --ignored` is empty apart from this report.
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

D1, D2, D3 and D4 are all resolved. There are no Critical, High or Medium findings and no regressions in the protected areas:

- no Rust, Cargo, fixture, workshop, Master, reviewer-prompt, AGENTS.md or GLOSSARY.md file changed;
- no generated file is tracked;
- `cargo test` passes 56 of 56 with warnings denied;
- a direct capture gives the expected PNG `cd08a585…`, and `binarySHA256` equals `sha256sum` of the binary.

There is one new Low finding and there are two Suggestions. None of them blocks integration:

- **E1 (Low):** the corrected D1 wording still claims too much. The script names an escaped process only when its window appears within the roughly 5 s poll after the failure. A slower escapee is left running and isn't named.
- **E2 (Suggestion):** `hashlib.file_digest` needs Python 3.11, and the script neither states nor checks that requirement.
- **E3 (Suggestion):** the vocabulary's intro and SKILL.md §3 don't mention the exception the new no-row section makes. Nothing checks that the items the umbrella line names exist.

## Commands run and observed results

| # | Command / check | Observed result |
|---|---|---|
| 1a | `git diff 11c5102 954d75e --stat`; I read every hunk except the body of the added Z1d report | 5 files, +162/−6: vocabulary.md, `docs/agents/z-stack.md`, Z1-resolution.md, the new Z1d-reinspection.md and `tools/capture-native.sh`. The script hunks change only the header comment (l. 10–12) and the hash (l. 161–162). |
| 1b | `git diff --name-only 11c5102 954d75e \| grep -Ei '\.rs$\|Cargo\|fixture\|workshop\|MASTER-DEV\|INDEPENDENT-REV\|AGENTS.md\|GLOSSARY'`; `git ls-files \| grep -Ei '__pycache__\|\.pyc$\|/target/'` | First command: no match (exit 1). Second: no generated file. The only tracked PNGs are reference images and the 2026-12-05 evidence image, none of which this commit adds. |
| 1c | `diff` of the committed `Z1d-reinspection.md` against the Z1d reviewer's uncommitted copy in its worktree (`t3/z1d-reinspection-review`) | Identical. |
| 2a | `docs/agents/z-stack.md` § Capturing (l. 51) against the sidecar keys the script prints (l. 176–193) | The doc now covers every key that isn't self-describing: `command`, `cwd`, the executable with its hash, `commit`, `commitOf`, `dirty` (null when unknown), size, monitor scale, Hyprland version, `firstVulkanDevice` with its driver, and `binaryReplacedSinceLaunch`. When that flag is true, it says the hash still identifies the running image but `commit` and `dirty` may describe newer code: recapture. This matches run 3d. |
| 2b | The D1 text in the doc and in the script header (l. 8–12), against `escaped` (l. 99–121) and its callers (l. 127, l. 130) | Both texts now limit naming to failed captures where the command left its session, and they say other escaped processes aren't detected. That matches the code: `escaped` runs only on the two no-window failure paths. It polls for 10 × 0.5 s and reports only new windows with the title outside the session. The time limit isn't stated (E1, run 3e). |
| 3a | `HYPRLAND_INSTANCE_SIGNATURE` set; `hyprctl version` | Set; `0.57.2`. `spikes/desktop/target/debug/bdrpg-desktop-probe` didn't exist. |
| 3b | `cargo build --locked --offline` in `spikes/desktop`, debug, scratch `CARGO_TARGET_DIR` | Exit 0 in 179 s. The binary is 1,847,389,952 bytes, and `sha256sum` gives `39542c70…2e642e2d`. |
| 3c | Direct capture with nothing running: `tools/capture-native.sh <scratch>/cap1.png bdrpg-desktop-probe 3 -- <bin>` | Exit 0. PNG sha256 **`cd08a585b97ef9f3…`**. **`binarySHA256 39542c70…2e642e2d`, equal to `sha256sum`.** `binaryReplacedSinceLaunch false`. `commit`, `commitOf` and `dirty` are null, as expected for a binary outside any checkout. `cwd` is this worktree. Size 1280x720, scale 1, Hyprland 0.57.2, Intel Iris Xe (TGL GT2), Mesa 26.3.1. No probe was left running. A repeat run (cap4) took 7 s and gave the same PNG hash. |
| 3d | Streamed hash on the deleted-binary path: the binary copied to `<scratch>/del/bdrpg-desktop-probe`, captured with wait 8, file deleted 6 s after launch | Exit 0. PNG `cd08a585…`. `binarySHA256` is the original `39542c70…`, `binaryReplacedSinceLaunch true`, `commit` and `dirty` null. My first attempt named the copy `probe`, which failed with "no window … within 30 s". Bevy names the window after the executable (`Creating new window probe`), so that was a mistake in my test setup, not a defect. |
| 3e | Escape whose window appears after the poll: `-- sh -c "setsid -f sh -c 'sleep 7; exec <bin>'"` | Exit 1 after 6 s with only "the command exited, or left its session, before opening a window …", and **no warning**. 12 s later, pid 636493 was running and owned a window titled `bdrpg-desktop-probe` (E1). I killed it. |
| 3f | Hash memory, measured separately in Python 3.14.10 with `resource.getrusage` against the 1.8 GB binary | `hashlib.file_digest` (streamed): 1.30 s, **peak RSS 13 MiB**, the same as the interpreter baseline of 13 MiB. The old `sha256(open().read())`: 1.74 s, **peak RSS 1775 MiB**. Both give the same digest. This agrees with the resolution's 14 MiB and Z1d's 1775 MiB. |
| 3g | Python versions available: `uv python list --only-installed` | Only 3.14.10. I couldn't run the script under Python < 3.11 (E2). |
| 3h | `bash -n tools/capture-native.sh` | Syntax OK. `shellcheck` isn't installed. |
| 4a | The new "Umbrella terms (no rows)" section against GLOSSARY.md | `**Geometry**` (l. 178), `**Traversal**` (l. 211) and `**Asset**` (l. 339) are glossary terms. Every item the line names exists as a vocabulary head: Render Geometry / Collision Geometry (l. 75), Structural dimensions (l. 9), Topological Validity / Physical Traversal Validity / Runtime Permission (l. 31), Traversal Path (l. 37), Asset Workshop (l. 72) and Asset Definition / Asset Library / Prefab (l. 74). Each covering item that is itself a term matches a glossary entry. The mapping fits the definitions: Geometry is dimensions, position and shape; Traversal is following one link under the three validities; Asset is a reusable resource. The old pre-section bullet is gone. |
| 4b | `python3 -I .claude/skills/bdm-editor-audit/scripts/coverage.py GLOSSARY.md` | `127 of 127 glossary terms named in an audit item`, exit 0. |
| 4c | Scratch mutation: the umbrella bullet deleted; then `11c5102`'s vocabulary | With the bullet deleted: `124 of 127`, missing Geometry, Traversal and Asset, exit 1. So the new section is what covers them. `11c5102`'s vocabulary: 127 of 127. GLOSSARY.md is unchanged by the commit. |
| 4d | SKILL.md §3 ("Use one `##` heading per vocabulary section. One row per checklist item"), `--sections` usage, and `tally.py` | The new heading carries no `(slug)`, so `--sections` can't select it, which is fine because it has no rows. `tally.py` counts only table rows, so a heading with no rows or a missing heading doesn't change the totals. §3 and the vocabulary intro ("Each bullet is an audit item … enumerate all for a full run") don't mention the exception, but the section's own sentence "They get no row of their own" resolves it for a careful reader (E3). |
| 5a | Relative-link and anchor checker over vocabulary.md, SKILL.md, z-stack.md, Z1-resolution.md, Z1d-reinspection.md and the brief | 33 links. The only broken one was Z1-resolution's link to `Z1e-reinspection.md`, which this report now satisfies. `#z1d-findings` resolves. |
| 5b | `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline`, with the brief's `CARGO_HOME`/`RUSTUP_HOME` and a scratch target | Exit 0. 10 + 11 + 4 + 1 + 10 + 4 + 4 + 12 + 0 = **56 passed**, 0 failed. |

## Resolution of the Z1d findings

| ID | Z1d severity | Status | Evidence |
|---|---|---|---|
| D1 | Low | **Resolved.** | 2b. Both texts now restrict the claim to failed captures where the command left its session and say other escapees aren't detected, which matches the code. One residual remains, the time window, raised separately as E1 (3e). |
| D2 | Suggestion | **Resolved.** | 2a, 3c, 3d. `cwd`, `commitOf` and `binaryReplacedSinceLaunch` are documented, along with the recapture advice. |
| D3 | Suggestion | **Resolved.** | 3c, 3d, 3f. The hash is streamed. Peak RSS falls from 1775 MiB to the 13 MiB baseline. The digest is unchanged and equals `sha256sum`, including for a deleted binary. The PNG is still `cd08a585…`. |
| D4 | Suggestion | **Resolved.** | 4a–4c. The umbrella terms have their own section, which says they get no row and names existing covering items for each term. Coverage is 127 of 127, and removing the line drops all three terms. |

## New findings

### E1 · Low · An escapee whose window appears after the 5 s poll isn't named, but the doc says "any"

- **Location:**
  - `docs/agents/z-stack.md:51`: "the script names any process that opened a window with the title outside it".
  - `tools/capture-native.sh:10-12`, with `escaped` at `:99-121` (`seq 1 10` × `sleep 0.5`).
- **Evidence:** run 3e. The launcher left its session, and the escaped process mapped its window about 7 s later. The script failed after 6 s without a warning. The window owner, pid 636493, was still running afterwards with a window that had the title.
- **Why it matters:** this is the same risk D1 addressed. Agents read z-stack.md. A failure without a warning reads as "nothing escaped" and can leave a GPU-holding app running. A cold-cache debug Bevy start, a `sleep`-then-launch wrapper or a slow single-instance handoff can all exceed 5 s. It is Low because the documented use (pass the built binary) doesn't escape at all.
- **Recommended correction:** state the time limit in both texts, for example: "names any process outside it that opened a window with the title within about 5 s of the failure". Don't lengthen the poll: Z1d's 2h showed it already delays every clean failure. Optionally print "no new window appeared within 5 s" so the silence is explicit.
- **Regression check:** none needed for a wording change. Run 3e is the reproduction.

### E2 · Suggestion · The streamed hash needs Python 3.11, which the script neither states nor checks

- **Location:** `tools/capture-native.sh:162` (`hashlib.file_digest`) and the requirements line `:25`.
- **Evidence:** read only. `hashlib.file_digest` was added in Python 3.11. On an older interpreter, the `AttributeError` isn't caught by `except OSError` (l. 163). The sidecar step would then fail under `set -e` after `grim` has already written the PNG. The capture would exit non-zero, leaving the image with no conditions JSON. The cleanup trap still runs. I could not run this: only Python 3.14.10 is installed (3g). Hyprland 0.57+ makes a pre-3.11 system unlikely, so this is a Suggestion, not a defect.
- **Recommended correction:** add "Python 3.11+" to the "Needs" line. Alternatively, use the 1 MiB read loop that Z1d offered as the alternative, which works on any Python 3.

### E3 · Suggestion · The no-row exception isn't mentioned where an auditor reads the rules, and nothing checks the named items

- **Location:** the vocabulary intro, `.claude/skills/bdm-editor-audit/references/vocabulary.md:3` ("Each bullet is an audit item … enumerate all for a full run"); SKILL.md §3, l. 33 ("one `##` heading per vocabulary section, one row per checklist item"); `coverage.py`.
- **Evidence:** 4d. The section's own sentence resolves the conflict, so the risk is small. Separately, `coverage.py` counts the umbrella bullet's head as naming Geometry, Traversal and Asset, but nothing checks that the "through …" items exist (4a and 4c show they do today). A later rename could leave a stale pointer without any warning.
- **Recommended correction:** add "except the no-row Umbrella terms section" to the intro sentence and to SKILL.md §3. Optionally have `coverage.py` confirm that each item named after "through" is a vocabulary head.

## Other observations (no action required by this review)

- **The probe's window title is its executable's file name.** That's Bevy's default (3d). A renamed or copied binary therefore needs a matching `<window-title>`. The "build the before side in a detached worktree" advice keeps the name, so this doesn't affect the documented workflow.
- **The script header (l. 18–23) doesn't list `cwd` and `commitOf`,** or the recapture advice that z-stack.md now gives. The header describes the output in prose rather than as a key list, so I'm only noting this.

## Confirmed defects, hypotheses and preferences

- **Confirmed by execution:** E1 (3e).
- **Confirmed by reading:** E3.
- **Hypothesis (not executable here):** E2's failure on Python < 3.11.
- **Preferences:** E3, and the observations.

## Unavailable evidence and limits

- **Visual inspection:** I didn't open the captured PNGs. All three successful captures hashed `cd08a585…`, the PR evidence hash that earlier reviews inspected visually.
- **Python < 3.11:** not available, so E2 is unexecuted.
- **Real cargo rebuild during a capture:** not repeated. This commit changes only how the hash is read, and 3d exercises the deleted-file path with the new code.
- **Multi-GPU, older Hyprland, SIGINT/SIGTERM cleanup, flatpak PID namespaces:** not tested, because this commit doesn't touch them.
- **Not re-run:** checks outside the brief: `tally.py` on a real audit, the Z-Stack fork, the PR body and the evidence branch.

## Recoverable checkpoint

This reinspection covers BDRPG `954d75e` (checkout `968afb0` on `t3/z1e-reinspection-review`, which adds only the brief). The report is uncommitted in this worktree. The scratch probe build, test target, captures and helper scripts are deleted. No probe or leaked process is left running.
