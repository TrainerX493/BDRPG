# Auto Wall held stroke · #383

Base 5036d6f1aefe94d89c854373721807df0f683a5b and GitHub merge trial 4bb29baef8d13b33a086bcaea7559905c91cb8fa were clean. Both used Rust 1.100.1, tools/build-desktop.sh with the default release profile and identical tools/native-check.py. The binary hashes are in each result.json.

Use fixture.json as fixture/project.json with a fresh output directory for each run. From the corresponding checkout, run tools/native-check.py desktop/target/release/bdrpg-editor fixture OUT --steps steps.py. Run the same command without --steps for standard. Both custom runs used the same Cardinal and Archive fixture from #224, no seed, opening camera, dark theme, default grid and generated walls, no simulation, 1280×720 at scale 1, private headless Sway with gles2, Vulkan on Intel Iris Xe with Mesa 26.3.1-arch1.3.

The base deliberately fails the setting-only assertion after adding two floors at (4,0) and (5,0). The trial saves only the setting. Escape after the release capture gives keyboard focus back to the editor before saving. A fresh click adds floor 41 at (6,0). Undo keeps the ID retired. The traces include all input, original PNG hashes and model snapshots. Only captures before the save message appear here. The pan and zoom captures contain a local path and stay private. The standard run ended with 4-zoom.

The two control diffs use the exact regression on author head 292083f3799d372ed0183305c819b5bd0470c363. They remove both operations or just the pass guard. Both compiled and failed on the active stroke assertion. The clean test passed.

The clean test transcript excerpt had its trailing blank line removed for the repository whitespace check; original excerpt SHA-256 `f468d69aa28b17faf32491d1330ed08691ca9630b3537851b75dc7f9afea099d`. All screenshot, model and trace bytes are unchanged.
