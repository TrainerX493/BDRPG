# #404 / #136 independent Move controls

**PASS for both assigned controls.** Each clean test passed on the primary review’s stock executable. Each failed on the same freshly compiled specimen at its new Move case. The manager can audit these two results against the existing primary review.

## Identity and scope

TrainerX493’s open draft #404 at `e064ece46e50c15d4bdac54dbd546346be179cad` against master `2b1ebd3a0659c47ea4083f77a9740268f6e58f46`. The hosted merge trial was `56a1c823c6395e6827caa377d0517ff9d2062bc7`, tree `437dc8a4dc888a043b517daeb7dd932387fcbafc`, with master then head as parents. I checked the remote refs, PR, detached clean trial and competing processes before each stage and at completion. The scope is Master §7 and TEST-PLAN T8a, specifically stable Map View placement and Preview Show retaining Move.

I read the primary report, the two name lists, stock log and JSON, all 20 exact positive logs and receipts, the ten seed manifests, patches, compile records and actual executable hashes, and the prior scripts. I verified the original receipt hashes against the primary SHA256SUMS. The stock log records 689 passes. All 20 named tests appear once there and passed individually with 688 filtered. The clean stock executable named by the log hashed to `f775df3f01531433a3806678b40391140c4e5ab058e3583f14fef7b8ecd39637` before and after this work. See `primary-audit.json` for the exact original paths, names and hashes.

The earlier guards patch removed the shared mode allocation and unconditionally set Pointer after reveal. Its layout log failed on Select at 114 against Floor at 96. Its Show log failed with Pointer against Pencil. Both failures preceded the new Move cases. The new specimen isolates the two behaviors in Move.

## Observed failures

- `workspace::tests::map_view::switching_brushes_leaves_the_map_view_top_where_it_was` recorded brushes and Pointer before Move. At 1280 × 720, 1×, Range false, the Move row placed the top at **69** against **75** for Floor. The test requires a difference below 0.01. It failed at `src/workspace/tests/map_view.rs:329:17` with exit 101. The Move sample is at line 321.
- `preview::panel::tests::show_authored_blockers_selects_and_frames_without_authoring_or_moving` reached the Show wall case at line 1472 after the Pencil wall, Pointer door and Pencil tile cases. The target assertion passed before the mode assertion at `src/preview/panel/tests.rs:1552:13`. The observed mode was **Pencil** and the expected mode was **Move**. Exit 101.

Each invocation used the compiled path with `--exact <full test name> --nocapture` from the specimen’s desktop directory. Each ran one test with one failure and 688 filtered. The JSON records include the exact commands, exit codes, values, panic locations and hashes.

| Receipt | SHA-256 |
|---|---|
| Primary positive-15.log | `648a1741bb09bd2f7cc64be958591a337e1bcbc44c1ec8f5f49f6369e2009445` |
| Primary positive-17.log | `5957525b6ad8d760144ae389929b179d22d424819cfd900b51648076d357369a` |
| move-15.log | `9afc52bf8bee8c07aec744212b81255d8c7953d72e74447e6358dbba88ef34b4` |
| move-17.log | `723ef594b6613c0961882b536177a30807a14fe7ee2207f358c5f66f1e23cc98` |
| move-only.patch | `e6f5353d4c868639e5783f8771235575dff2aa5a027e99beb084733d50665b00` |
| Compiled test executable | `f1ed7617e2ed87ab65e10fb93751e4b5d7496aed4bf1346413f2a8eefd6d919f` |

## Specimen and guards

The registered detached worktree is `the private detached Move-only control specimen`. Only `desktop/src/workspace.rs` differs. In `tool_options`, Move returns zero for the tallest height. In `show_blocker`, only Move switches to Pencil after revealing the exact target and before framing. The two test files match the trial byte for byte. The build script recorded the trial revision and `BDRPG_DIRTY=true`. See `source.json`, `binary.json`, `build-stamp.log` and `control.json`.

I matched the toolchain, Cargo manifests, locks, desktop configuration and build script. Cargo initialized the initially absent private target with the guarded offline kernel library check. I used `cp -p --reflink=always` for 4,426 registry files totaling 2,251,370,449 logical bytes from this trial’s release/build. I checked registry membership, excluded all three local packages, and verified each file’s SHA-256, size, mtime, distinct inode and single link against the source and prior seed. Cargo managed its own markers and fingerprints. The guarded optimized test compilation rebuilt bdrpg, editor-model and bdrpg-editor in 50.96 seconds. Both Cargo commands exited 0 with Rust 1.100.1, locked offline, four jobs, 6 GiB memory and zero swap. See `config.json`, `init.json`, `seed.json` and `compile.json`.

The lowest recorded conservative free space was 10,031,595,520 bytes with 11,049,762,816 bytes available by statfs. The final usage reading showed 79% of the five-hour window and 12% of the weekly window used, with no limit reached. The preflight records include the forecasts, live references, usage and process samples.

The controller had already created the output directory. My first checkout preparation stopped before Git ran because my reader stripped the compiler version’s trailing newline. I verified both version strings and corrected the comparison. The first actual checkout, initialization, compilation and both intended failures completed as requested.

The primary review retains responsibility for the clean release, stock, type and native results. This addendum used existing positive evidence and ran only the two assigned controls. The specimen and receipts remain available for the manager at `the private addendum receipt folder`. SHA256SUMS covers the addendum artifacts and the compiled executable. The controller’s live logs and response files are outside that manifest.

**PASS** for the two Move-specific sensitivity checks. No outstanding finding within this assignment.
