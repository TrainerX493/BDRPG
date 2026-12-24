# PR 295: Compare Layers stays open while you change its settings

Before is `master 4fb53d8`, after is `423055a` on `codex/286-compare-layers-editing`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. `binaries.sha256` hashes them.

**Fixture:** the Strata sample as `master 4fb53d8` writes it (`cargo run --release --example strata_project -- DIR`), map 1 (B2F Cistern) open at elevation −0.8, compared with map 2 (B1F Gallery) raised by 0.40. The sample has no random input.

**Display:** `tools/native-check.py` on private headless Sway, pixman, software Vulkan, no Xwayland, dark theme (`host.txt`). The window fills 1280×720 at scale 1 and 1366×768 at scale 1.5. Clicks and keys go through the compositor. Each run starts with an empty home folder and its own copy of the project.

**Run it:** `bash run.sh BIN_DIR FIXTURE OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR` and nothing else running. `drive.py` holds the steps and `points.json` the click positions. `outcomes.txt` is what each run found, `traces/` has each run's input with the hash of every capture, and `screenshots.sha256` hashes the captures.

| Case | What it does | Before | After |
|---|---|---|---|
| `settings` | Open **Layers** and choose **Reference band**. After only: type 0 as the band, tick **Outline only**, press Esc | The first choice closes the menu | The menu stays open through all three changes, the Gallery appears at once, and Esc closes the menu |
| `paint` | Floor brush: open **Layers**, close it with a click on an empty cell, click there again | The closing click paints a floor (Revision 1, Unsaved) | The closing click changes nothing, the next one paints |
| `erase` | The same with the Erase brush on a floor | The closing click erases the floor | The closing click changes nothing, the next one erases |
| `select` | The same with Select on a floor | The closing click selects | The closing click changes nothing, the next one selects |
| `drag` | Floor brush: open **Layers**, drag across empty cells, press Esc, drag again | The first drag paints and the menu stays open | The first drag changes nothing and the menu stays open. After Esc the same drag paints |

Both windows give the same results, and no run writes to `project.json`.

**Mutations** (`mutate.py`, output in `mutations.txt`): five deliberate breakages, such as the old closing rule, a menu that no click closes, and a closing click or drag that reaches the map. Each fails a named test. A sixth attempt was dropped: it let the map listen again once a drag was under way, which changes nothing, because the map had already skipped the press.

**Other desktop checks at `423055a`:** `cargo fmt --check`; Clippy with `-D warnings`, default and `--features remote`; 495 tests in debug and release, 501 with `remote`; `tools/verify-desktop.sh` exits 0; `tools/native-check.py` reports `passed` on Strata at 1366×768, scales 1 and 1.5: paint, save, pan and zoom. Later commits change only docs and this folder.

**Not shown:** the light theme, macOS, a real GPU and the owner's desktop. Codex's [earlier captures](https://github.com/TrainerX493/BDRPG/tree/6e56dd069c3226b40d55e3f26928a735abb1eb8a/branch-codex-286-compare-layers-editing) at `44b2b0a` also cover a reference that can't be drawn (Survey Annex, 3 m cells), where the menu's map settings are greyed out. That part of the code hasn't changed since.

**Earlier run:** review R1 inspected captures of `f803d5b` against `master 06ef585`, on the older Strata sample with stairs and without the `drag` case. The four other cases gave the same results.
