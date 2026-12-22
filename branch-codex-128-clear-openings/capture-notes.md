# Clear brush (#128): native evidence, 2026-12-22 UTC

The four-tile fixtures here were created for this check. They do not contain a real project. Auto Wall was on. The original Wall #7 spans the shared side from Tile Space #1 to #2; the west exterior side of #1 is generated. Opening #8 and Door #9 are controls on unrelated sides.

Source candidate: master base 23060735aad757fb136c17b4d08cd876f3f38b72, staged tree 4e27cb74ff621c46de812446077b09dac7ec715a, canonical six-file patch SHA-256 4680c559dd4dde167481ba67216a575ec2ee010e9cdb4e73add6f552bc7179a3. The tested release executable hash was 6865e0c60c54877a2e78eff57830d81c64f462914864a41f8e8d42feb30fab55. Unstaged files were only disposable scratch; no tracked source or runtime configuration changed during the run.

Private headless Sway on Linux, 1280×720 at scale 1, normal dark theme, elevation 0, default framed camera until the deliberate pan and zoom. Intel Iris Xe, Vulkan (Mesa 26.3.1). The interaction used Sway's private virtual pointer and keyboard, not editor remote control and not the owner's desktop.

- **00-open** shows a fresh project before edits on the candidate. **02-hover-shared** shows Ctrl+Shift+C selected Clear and previews the resolved edge. There is no separate Opening brush.
- Clicking Clear on the shared wall leaves Opening #7, preserving the boundary ID. On the generated exterior edge it leaves new Opening #10 without turning Auto Wall off (**05-clear-exterior**).
- **06-undo** and **07-redo** record revisions 1 and 2 and boundary counts 3 and 4. The exterior wall returns on Undo and the gap returns on Redo.
- The writer persisted exactly the two named openings and advanced the allocation high-water mark from 9 to 10. All other decoded project values match; unrelated #8 Opening and #9 Door stayed byte-equivalent as records. **reopened** shows the newly opened copy at its saved baseline, with both gaps.
- **pan**, **zoom** and **walk-through-gap** show the ordinary controls still working; after reopening, Preview reaches Tile Space #2 facing East from Tile Space #1. The map stays at reopened revision 0/Saved.

The original Save screenshot is not included: the app shows a local absolute directory in its message. The observable saved state, reopened screenshot, bounded native report and the actual written portable JSON establish persistence without exposing that directory.

This checks an intentional inside opening and a generated exterior gap on a finite fixture. It does not migrate maps, remove historical Opening records or claim hardware input coverage on a physical touchpad.

**legacy-opening-and-clear** is the same four-tile fixture, same map pose, 1280×720 and scale 1 before the change on #288 stock release (master 23060735, compile source matching that product code), binary SHA-256 0da97c8f8f67618354bf11bf52af5385562c3e43a86c246171d73083b0fdcb47. The brush list shows separate Opening and Clear controls. This before image is input-free; the candidate native interaction trace and tests supply the behavioral evidence.
