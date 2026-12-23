# Cooler Preview colors (#292)

[PR #296](https://github.com/TrainerX493/BDRPG/pull/296) gives the 3D Preview blue-gray walls and floors, teal step fronts and stairs, and gold door frames in place of the brown tones. Seven RGB constants change and nothing else does.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/296#issuecomment-7985861203) | `e266ded` | PASS WITH FOLLOW-UPS: three Low, one suggestion |

**Owner decision:** the owner approved these exact values from [matched captures](https://github.com/TrainerX493/BDRPG/tree/943d809b3b81610033ba3dc1efd6ac62b43684b4/branch-codex-292-preview-palette) of `adc376a`. They haven't changed since.

**Fixed after R1:** the evidence said direction shading keeps painted and automatic walls apart, but at some corners it brings them closer. It now says so and shows such a corner (R1-1). It also says that floors are a little closer to the void (R1-2). The PR description was rewritten for the current revision (R1-3).

**Left as it is:** in simulated red-green color blindness, teal steps look nearly gray beside the walls, though their shape still shows (R1-4). Changing that needs new colors and the owner's approval, and no requirement asks for it.

**Update:** master with #342 was merged in after R1. It changes no editor code. Its new check, `tools/native-check.py`, passes on the merged build.

Method, results and scripts: [evidence](evidence/2026-12-23-i292-preview-palette/README.md). Not covered: macOS, a real GPU on the merged revision and the owner's desktop.
