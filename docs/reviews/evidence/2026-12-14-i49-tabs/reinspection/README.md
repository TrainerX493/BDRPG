# Reinspect the tab fixes

Use a disposable checkout at the named source revision, one Cargo process at a time with two build jobs and 6 GiB of memory, no swap. The checks create their own synthetic projects. Do not append the tests to a checkout you use for development.

| Original report | Failing source | Correction | Original probe kit |
|---|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/82#issuecomment-7687055254) | `7da9a15` | [`6555baa`](https://github.com/TrainerX493/BDRPG/pull/82#issuecomment-7687278776) | [Eight controls](r1/), including reciprocal links, Enter and adjacent rows |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/82#issuecomment-7687434132) | `6555baa` | [`92b0098`](https://github.com/TrainerX493/BDRPG/pull/82#issuecomment-7687576303) | [Six controls](r1b/), including the click interval, ownership and filter widening |

Set `kit` to the absolute path of this directory. Run the following from the disposable checkout root at `92b0098`. To replay R1 alone at earlier revisions omit the third line.

```sh
cat "$kit/r1/whole49-controls.rs" >> desktop/src/workspace.rs
cat "$kit/r1/whole49-ui.rs" >> desktop/src/workspace/tabs.rs
cat "$kit/r1b/whole49-r1b.rs" >> desktop/src/workspace.rs
cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- whole49 --nocapture --test-threads=1
```

The original result files include the failures, not just the successful rerun. Compare the [eight-control rerun](r1-corrected.txt) and the [combined rerun](r1b-corrected.txt). The extra R1 history probe uses the same allocator and fixture helpers as [the history replay](../history/).

For the mutation checks use a clean disposable copy at the *correction* in the table, without appended probes. Each entry in `r1-mutations.json` or `r1b-mutations.json` gives a name, a list of [file, original, replacement] substitutions to make once and the tests expected to fail. Use a fresh copy for each group. Run `cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- map_tabs_ --test-threads=1`. The expected names all failed on their own targeted runs. The unmodified suites passed.

The [native check](../README.md#what-to-look-for) used the same two synthetic manifest files at both corrections. For each source, all ten final Map List, Outliner and tab frames matched the original before-review renderings exactly. The first startup frame at `92b0098` was black before the editor drew; the replacement was acquired after startup. [Frame hashes](native-rechecks.json) identify the two published after images and eight controls. This is not a new performance measurement or physical device test.
