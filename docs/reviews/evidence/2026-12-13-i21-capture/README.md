# T13 · Repeatable native screenshots

[PR #75](https://github.com/TrainerX493/BDRPG/pull/75). The clean comparison is the merge base `0844fd676aa2037f5a838ebc1a898c12b26691ac`, built in a detached checkout, against clean `8871cfe6feed4e9772abfbea7c1798938b1e5d0b`. The intervening first-run guide changed documentation only. Both releases ran on a private headless Sway display, Vulkan on Intel Iris Xe with Mesa 26.3.1. No Hyprland. The old executable rejected `--capture`, so the before images came from its ordinary window via grim. The editor now captures the real window itself.

| SHA-256 | Artifact |
|---|---|
| `bc9ef8c17e56b02727a8836022971a70e8cf9b279c12ab77ade785d5b711d93a` | Before executable |
| `a5e2fa565ff295d366b5c39e9a6aa2b0b913eb6d3ca0f63dd53849f22692cfaa` | After executable |
| `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe` | Generated Lantern Abbey project.json before and after every case |

## Replay

Build from the repository root. Use a working display and a new, empty scratch folder. Keep the project argument relative so the recorded folder name stays the same.

```sh
set -eu
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml
cargo build --release --locked --offline --example demo_project
bin=$PWD/desktop/target/release/bdrpg-editor
make_sample=$PWD/target/release/examples/demo_project
scratch=$(mktemp -d)
cd "$scratch"
"$make_sample" lantern-abbey
pair() {
    name=$1
    shift
    for shot in a b; do
        "$bin" lantern-abbey "$@" --capture "$name-$shot.png"
    done
    cmp "$name-a.png" "$name-b.png"
    cmp "$name-a.json" "$name-b.json"
}
pair default
pair small15 --map 1 --elevation 0 --size 1280x720 --scale 1.5
pair repeat-1 --map 1 --size 1366x768 --scale 1 --view 11.5,6.5,28
pair repeat-15 --map 1 --size 1366x768 --scale 1.5 --view 11.5,6.5,28
pair light --map 1 --size 1366x768 --scale 1.5 --view 11.5,6.5,18 --theme light
pair clean --map 1 --size 1366x768 --scale 1 --view 11.5,6.5,28 --grid off --generated-walls off
pair landing --map 1 --elevation 4 --size 1366x768 --scale 1 --view 11.5,6.5,50 --theme light --grid off
```

[All seven pairs](https://github.com/TrainerX493/BDRPG/blob/7484f5885353c37ca3254b7cbd8aad6044e6c5c8/branch-p2-i21-deterministic-capture/captures.json) matched byte for byte, PNG and JSON. Defaults are dark, grid and generated walls on, elevation 0 for this map. Both 1366×768 dark views at zoom 28 matched the old window in every RGB channel. No assertion of identical rendering across machines or drivers. 3D views, simulation, seeds and analysis overlays not implemented in this build are null.

## Interactions

Use the 1366×768 view at scale 1 and zoom 28 without `--capture`. The checks used a virtual Wayland pointer in an ordinary native window, not a physical mouse. In **View**, toggle Grid, Generated walls, Grid and Generated walls in that order. The opening and restored frames matched exactly. The frame with both off matched `clean`. In the Map View, the generated-wall color covered 12,474 pixels before hiding and none afterward. The masks of the painted wall (336), door (312) and opening (28) colors did not change at any step. [Before, after and differences](https://github.com/TrainerX493/BDRPG/tree/7484f5885353c37ca3254b7cbd8aad6044e6c5c8/branch-p2-i21-deterministic-capture).

In fresh ordinary windows on both builds, middle-drag from (620,625) to (676,625), scroll vertically by −20 at (673,395), then place a single floor at (278,155). Move the pointer to (660,11) before each screenshot. Each action changed the screen. The opening, pan, zoom and paint frames matched byte for byte between builds. The last frame showed 159 floors, revision 1, unsaved. No changes were saved.

## Regression checks

`tools/verify.sh` and `tools/verify-desktop.sh` passed, including 32 default desktop tests, 12 input cases and the temporary folder-picker checks. In a separate throwaway source copy, each new capture test failed on its own assertion: changing the default grid to off, accepting a JPEG extension, reporting success for an occupied image name, and staging `[]` instead of `{}` for the test sidecar. The production tests require existing names and the project manifest to survive unchanged.
