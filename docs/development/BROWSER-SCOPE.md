# When Verify needs its browser tests

[Verify](../../.github/workflows/verify.yml) ends by installing Chromium and running three real-browser tests on the built Passage Workshop page. This page maps what those steps depend on, and describes a **shadow report** that predicts, for each pull request, whether they could have been skipped (#278). **It skips nothing.** Verify doesn't read the prediction, and every step still runs. Skipping for real is separate work (#279), and may start only if the shadow results support it.

"The browser steps" are `npm ci`, the Chromium install, `npx playwright test` and the upload of its report on failure. `tools/verify.sh`, with the Workshop build and both Node suites, always runs.

## What the browser steps depend on

| Input | Files | How it reaches the browser |
|---|---|---|
| The page's movement core | `src/**` (all of the library's modules), `Cargo.toml`, `Cargo.lock`, `crates/editor-model/Cargo.toml` (Cargo reads every workspace member) | Compiled to Wasm and embedded by `editor/build.py`. The library has no dependencies, build script or procedural macro on wasm32. |
| The page itself | `editor/index.html`, `style.css`, `model-view.js`, `painter.js`, `app.js` | Embedded by `editor/build.py`. |
| The build | `editor/build.py`, `tools/verify.sh`, `rust-toolchain.toml` | They choose the compiler and write `target/Passage Workshop.html`. |
| The tests and their setup | `tests/browser/**`, `playwright.config.mjs`, `package.json`, `package-lock.json` | They install Playwright and drive the page, which the config serves from `target/`. |
| The run | `.github/workflows/verify.yml` | Steps, runner image, Node version. |
| Outside the tree | The `ubuntu-24.04` image, Node 26's current release, Chromium's system packages | They can change with no commit. A prediction can't see that; master always runs. |

The two Node suites also read `verification/passage-cases.json` and `verification/movement-routes.json`. The browser steps don't, but neither file is treated as inert. A system-call trace of the build and of Playwright loading its tests backs this table: [evidence](../reviews/evidence/2026-12-22-i278-browser-scope/).

## The prediction

[browser-scope.yml](../../.github/workflows/browser-scope.yml) runs `tools/browser-scope.py classify` on each pull request event, beside Verify, and logs one line, also shown in the run's summary: `would run` or `would skip`, and why. It predicts `would skip` only when all of these hold:

1. **Event.** A pull request into master, tested as the merge of its own head. Every push runs, to master or a branch, and so does any other event. A branch's earlier commits are unreviewed, so they are no baseline.
2. **Tree.** The checkout is the event's commit, unchanged. Its whole tree is compared with the master commit it was merged onto.
3. **Change.** Every difference is an edit to an existing regular file on the allowlist in master's [browser-scope.json](../../tools/browser-scope.json): four proof and coverage records. Additions, deletions, renames, mode changes and every other path run, other documents included. So does a tree with no changes at all.
4. **Map.** The dependency map in the same file still matches the tree (below). The allowlist and the map are read from the master commit, so a pull request can't change the rules it is judged by.
5. **Baseline.** That master commit has a finished, green Verify push run in which the browser tests ran and passed. A run that skipped them can never be a baseline.

Anything missing, unreadable or failing, GitHub's API included, predicts `would run`.

A pull request that edits `tools/browser-scope.py` or its workflow is still judged by its own version of them, as any pull request's checks are. That is harmless while nothing is skipped. If #279 goes ahead, the script must run from master's copy.

## Keeping the map reviewed

An allowlisted document is inert only while no build or test step reads it. `browser-scope.json` records what that was checked against:

- `pinned`: the hash of each file that builds, sets up or runs the browser step, apart from the page's own source and `tools/verify.sh`;
- `root` and `links`: the names at the top of the repository, where npm, Cargo and Playwright look for configuration, and any symbolic links or submodules;
- `mentions`: every line, outside Markdown and stored review evidence, that names an allowlisted document, the built page or its browser tools.

When a merged change alters one of these, predictions read `the dependency map needs review` and say `would run` until someone looks. Nothing fails. To review it, commit your work, then:

```sh
python3 -IB tools/browser-scope.py map           # list what changed
python3 -IB tools/browser-scope.py map --write   # accept it, after checking that nothing now reads an allowlisted document
```

Use the same command after changing `allow`. A new entry needs a reason it can't reach the browser steps and an independent review.
The map can't see a script that finds a document without naming it, such as by listing `docs/`. `tools/verify.sh` and what it calls are watched only through `mentions`, because most changes to that script add an unrelated proof check: pinning it would ask for about 15 reviews a week. So when you review a step that runs before the Workshop build, look for one that reads `docs/` and changes what the build uses.

## Reading the results

```sh
python3 -IB tools/browser-scope.py report --limit 200 --json rows.jsonl
```

This needs `gh`, and reads the newest Verify runs with what really happened in them. It prints queue, setup, test and total times, setup failures, retries, why runs were predicted to run, and runs that tested an identical tree. Setup failures include those that a retry got past. Rows marked `live` use the prediction logged at the time. Rows marked `replayed` rebuild it from GitHub's records as of the job's start, and use today's allowlist without the map check when master had no map yet. A **missed case** is a `would skip` whose browser tests failed in any attempt; the command then exits 1. A `would skip` whose browser tests never finished proves nothing, and is counted apart.

The report has a cost: its job and tests use more runner time than skipping these four documents could save. It is for deciding #279, not for keeping. Once `report` covers about 300 live pull request runs, settle #279 or remove the workflow.

The first report is in the [evidence folder](../reviews/evidence/2026-12-22-i278-browser-scope/).
