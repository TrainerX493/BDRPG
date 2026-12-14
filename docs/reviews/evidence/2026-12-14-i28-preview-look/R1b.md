# Independent check of the captured drag correction

[Report](https://github.com/TrainerX493/BDRPG/pull/107#issuecomment-7711640819) · [Earlier probe and build instructions](R1.md)

On `f8d81a18fa7108a0133a4527b96e2eff09417902` the eight native Preview tests passed in both default-feature profiles. In separate disposable copies the [R1 probe](i107-r1-probe.rs) reproduced both failures at `ecee5f1007261c4054e51d5602a2e1a8220d0e34` and all seven cases passed at `c1786582fee105aaa16419c7eaf9210101330d8a`. For each revision, the scripted trace in both profiles had SHA-256 `12664fcd7860a6f62f4e830864f1b787c0abfc03337cabcd53ee8f7ac274e94c`.

For the three additional checks, use a clean disposable copy of `f8d81a18fa7108a0133a4527b96e2eff09417902`. Copy [i107-r1b.rs](i107-r1b.rs) unchanged to its root (SHA-256 `c0b6712c73c592ac4676e3d6736f9ab339589777c3121ceb039e668fd369a049`). This is a windowless Bevy test with the production pointer translator. It is not an estimate of how often a physical device will send this sequence.

```sh
printf '\ninclude!("../../../../../i107-r1b.rs");\n' >> desktop/src/preview/panel/tests/native.rs
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- preview::panel::tests::native::i107_r1b:: --test-threads=1 --nocapture
cargo test --manifest-path desktop/Cargo.toml --locked --offline --release -- preview::panel::tests::native::i107_r1b:: --test-threads=1 --nocapture
```

Two pass. A quarter-width drag turns the camera 30° at the tested scales. The last interior position works. Crossing any edge cancels the drag, including during the first press. A release on Pause or Stop does not activate it.

**Expected failure, R1b-L1.** `compare_fresh_press_after_out_and_back` checks both ways of grouping an exit, return, release and fresh drag. With the release and new press in separate updates, the camera turns 20.282° then 30.986°. In the same update it stays at 0° on both frames. To see the difference, repeat with only this test on the initial revision `ecee5f1007261c4054e51d5602a2e1a8220d0e34` using the filter `preview::panel::tests::native::i107_r1b::compare_fresh_press_after_out_and_back`. Both groupings turn on that revision, but its captured exit fails the R1 tests.
