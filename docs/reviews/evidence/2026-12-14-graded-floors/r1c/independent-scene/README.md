# R1c independent scene replay

Use a separate detached clean source checkout at 5679293a65d02e9c6f0bb827dcc42a39bdfb783e (tree 5fe0985a7bd86c188aa1aeeb49bfe994092ed749). The base is a553bb85db7043ac52cc24bfbee22d78d5fda7a0. All fixtures here are synthetic. The native tests use default features only.

In a fresh scratch directory outside the checkout make two sibling directories, proof and run. Put these files in proof. Set P to the absolute proof directory and A to the local pr-111 directory from evidence commit 9cd3ec06b4815c4616c8fa468f91f7f4886279ab. Run each command from the checkout, with the project toolchain in PATH, CARGO_NET_OFFLINE=true, CARGO_BUILD_JOBS=2 and CARGO_PROFILE_DEV_DEBUG=0. Run one command at a time with systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- before each build, test and native command.

    cargo test --release --manifest-path desktop/Cargo.toml --offline --locked
    cargo test --locked --offline --release --test graded_seams --test graded_contacts --test graded_floors --test graded_planes --test graded_project --test bridge_route
    bash "$P/oracle.sh"

The oracle imports the exact scene modules and kernel from that checkout. It copies the desktop manifest with only the scratch package name and checkout paths adjusted and uses the same locked dependencies. The manifest may warn that the standalone probe does not use all the editor dependencies. The probe uses an isolated lane with two flats at each end, all four directions, negative heights and near signed plan limits. Eye offsets and lower-than-normal views are diagnostic, not the game camera. Compare the vertical contact rays against independent intersections with the continuous surface, flat landings and inside walls; color includes the existing material, lighting and fog. The counter for the old seam counts hits in the four former gaps. It is not a measurement of gaps still present. The 720 supplemental rays cross the inside face, just below the floor and from outside. An actual lower walk crosses beneath each of the three grade nodes in both directions.

The initial 387 × 217 strict probe reported 322 differences and exited at its final equality assertion. Its source and captured summary are initial.rs.txt and initial.txt. To repeat it, put a copy of the initial source in place of scene.rs.txt in a *separate* replay folder. The second pass also uses the real 768 × 432 texture for the default northward lane. It breaks out two classes explicitly rather than allowing an unexplained error: 32 wall-base edge pixels (within 1e-10 m of a vertical join) and 290 maximum-one-byte channel differences at extreme coordinates only. All other sampled interior pixels are strict. These are different samples, not a before/after comparison. No renderer code changed. See oracle.txt for the shared-edge cases. The remaining pixel classification difference at the exact wall/finish join is a raster defect, not a physical opening.

## Native replay

Build the ordinary editor with cargo build --manifest-path desktop/Cargo.toml --release --locked --offline if it is not already built. The reviewer used the prebuilt, verified clean candidate release (SHA-256 8b5c820b109b168ac2a3b9997e9ec4b604f518c182e123b341c88af058784311). Intel Iris Xe TGL GT2, Mesa 26.3.1-arch1.3, Vulkan. The script uses an isolated temporary Sway headless compositor with no physical input and the Intel Vulkan ICD. Do not run a tour on the active desktop.

    bash "$P/tours.sh" "$A/replay-fixture"
    python3 -B "$P/check.py" "$RUN" "$A"

Set RUN to the fresh path printed after "disposable:" in the first command. The second needs Pillow, and checks all 210 image checksums against their sidecars, all traces against the samples, the independent support function on both lane orientations and the pinned 55-sample copy trace. Seven pinned images matched full-frame RGB. The lane and perch input hashes remained intact and the new synthetic east-west run returned to the initial tile. The four sample hashes from that run are in cross-shots.sha256; compare on the same host only. The perched viewpoint is a separate diagnostic floor. These observations do not establish interactive timing, general geometry equivalence or a formal proof.
