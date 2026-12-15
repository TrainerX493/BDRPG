# Corrections to R1b

The [independent findings](../r1b/README.md) and older hosted failures are preserved. Use disposable synthetic data only. The following focused checks preceded the integrated runs.

## Flat landings

See [K1b and its measured controls](kernel/README.md). The correction uses the actual signed contact rule at the boundary of a profiled walk. An affected flat stop must agree with incident movement. Extending the entire exact solver to every map, or adding an epsilon, would also change unrelated older behavior. The portal case uses the final standing result with no invented swept route. The old flight sweep keeps its geometry and every earlier refusal. Only a newly blocked endpoint of a previously clear flight adds a refusal.

The independent probe contains a deliberate legacy tangent control. With Smooth off, the rounded legacy solver can reject a mathematically exact tangent. The focused rerun reproduces that unchanged limitation. Neither the new predicate nor a signed model now proves general production correctness.

The [negative controls](kernel/mutations.py) check the candidate as it stood immediately before commit. They require a **new disposable** checkout named `review-grade-seam-kernel`, detached at `b8a474cdf9f19573587e54a246f96527f400d4f3`. From there, with `K` pointing to an absolute copy of the [kernel receipt](kernel/) outside the checkout, apply only the indicated correction **without** committing it. Do not point this at a working copy with other changes.

```sh
git cherry-pick --no-commit 2fcf247043ff46461a8cf83587f1d0ecc3251986
sha256sum -c "$K/source.sha256"
python3 -B "$K/mutations.py" "$K/source.sha256"
```

The script changes one expression at a time in that isolated candidate and requires a particular behavioral failure, not a compile error. The [receipts](kernel/mutations.txt) record eight such failures and the restored suites. For the separate pre-fix red check, use only `tests/graded_seams.rs` from that correction on another clean, disposable `b8a474c` tree. Run the commands under the same pinned offline toolchain and memory limits as [the first comparison](kernel/README.md).

## Typed elevation and tape ordering

[Focused editor checks](editor.md) preserve the existing digest and all 64 samples. The [two original streams](../r1b/ui/tapes/) differ in object-key order, not numeric values. Comparing object keys in sorted order takes place only in the regression test.

## Integrated native and stock checks

The [worker receipt](worker-gates.txt) records the exact clean `5679293a` build, 224 workspace and 149 editor checks per profile plus 39 Workshop checks. Use the repository's standard locked commands. These are local, default-feature results. Hosted results are separate.

- [Two colors and wall bases](scene.md) gives the coordinates, view angles, limitations and raw trace digests. The added inside face is a presentation finish. It cannot support a player, grant permission or change physical headroom.
- [Typed-entry observations](editor.md) distinguish field text from authored data and the failed attempts to read narrow fields automatically.
- [Pinned files](https://github.com/TrainerX493/BDRPG/tree/9cd3ec06b4815c4616c8fa468f91f7f4886279ab/pr-111) include the synthetic fixtures, matched captures, route scripts, exact file hashes and a lossless wrapper of the 55-frame copy trace. To reconstruct the trace, join the original line strings with LF, append one LF, and encode as UTF-8. The SHA-256 must be `795c9342ab02818f9f3d61aa25ec2f22eb81cb43a3ac033818177b54f49cd16b`. It matches the earlier R1b poses. This does not mean that the two builds show the same floor finish.
- On the untouched read-only input `d91242710abd5c4b0ab2d09b094a93f21cdca2623c9bc8212ced52df26f7336f`, author the lane and create one new project, then reopen it. The synthetic result was `4de423c1fb093b23ae8238ad8904f978b5f9fc326513b1560b7bff1e6e85126c`. Check Start, IDs, heights and preference ownership separately from the camera. This test covers only that initial copy, not later saves.

## Independent replay on this candidate

- [Kernel](independent-kernel/README.md): 216 seam maps with 1,448 permission and refusal checks, 288 underpass maps and the original R1b probe, including the deliberately unchanged Smooth-off legacy tangent case. The original extra LF is part of the replay.
- [Scene](independent-scene/README.md): 552 analytical views and 210 native frames. The old 75 mm wall gaps are gone. The initial strict result, classification of all differences and coordinates of the remaining raster sample ties are kept separately. A floor-colored pixel at a shared wall edge does not make a traversable opening.
- [Editor](independent-ui/README.md): the 160 earlier nudge cases passed, but 32 of the 96 ordered cases failed. Both native scales reproduced a different authored height after replacing the field, as well as a refused Fill. The [receipt](independent-ui/receipts.txt) includes movement, first-copy and native frame checks. The R1c button and field stages are not evidence for a later correction.
- To check the editor package, put the [12 original PNGs](https://github.com/TrainerX493/BDRPG/tree/f79e6db28991926675b06968ef21c87769b61904/pr-111/r1c-ui-original) into `1x/` and `1-5x/` under a disposable copy of `independent-ui/`. Run `sha256sum -c SHA256SUMS` there to verify 20 files. The public reviewer manifest hash is `f80309342e4e0a5475033e54a6acf7274f6ae623c1a6f502c05d8fa0ad44b5f4`. The reviewer removed a single extra LF at EOF from `input-controls.rs` before freezing the public package. The original, with that LF, hashes to `f02809f463221a67c3b14c532b9138949903ea63c2c301bb97990710b9d9613f`.
