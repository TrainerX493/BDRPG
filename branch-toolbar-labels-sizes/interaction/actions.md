# Real-input action log

Each click and capture sent to the after editor through Sway's virtual pointer and keyboard, with frame sha256s.

```json
{"ns": 3178091759687, "event": "start", "argv": ["/usr/bin/sway", "-c", ".evidence/tools/sway.conf"]}
{"ns": 3178148849429, "event": "start", "argv": ["desktop/target/release/bdrpg-editor", "fixture", "--map", "1", "--scale", "1"]}
{"ns": 3180345169671, "event": "capture", "name": "00-start", "sha256": "a7904fb9c3d148fdaabcb07e41e992681c86bca851cc0fc3d5c749f9d2ddd700"}
{"ns": 3180354276202, "event": "click", "target": "draw_size", "at": [910, 34]}
{"ns": 3181329733685, "event": "capture", "name": "01-draw-size-click-1", "sha256": "464330d58974044b077d8214614c45c45ace90d01f40b2c1d928cdda211a01b6"}
{"ns": 3181338323903, "event": "click", "target": "draw_size", "at": [910, 34]}
{"ns": 3182316643347, "event": "capture", "name": "02-draw-size-click-2", "sha256": "d73b458e66d747046c70e1fc60409d2a88523a32d4605eb2b536a746c45786dd"}
{"ns": 3182325246307, "event": "click", "target": "draw_size", "at": [910, 34]}
{"ns": 3183302130529, "event": "capture", "name": "03-draw-size-click-3", "sha256": "4432bc733cb935eae072e3473438c4218d4dcd47ac2d31127f831aefe326e490"}
{"ns": 3183311270411, "event": "click", "target": "steps", "at": [612, 34]}
{"ns": 3184283596125, "event": "capture", "name": "04-ramps", "sha256": "3c2d742b064e5401cffb9ad673d904e0f95b97f7be29527cca8c1922ad41a90f"}
{"ns": 3184292563880, "event": "click", "target": "steps", "at": [612, 34]}
{"ns": 3185274254311, "event": "capture", "name": "05-steps-again", "sha256": "4432bc733cb935eae072e3473438c4218d4dcd47ac2d31127f831aefe326e490"}
{"ns": 3185284588073, "event": "click", "target": "zoom_in", "at": [263, 34]}
{"ns": 3186276265977, "event": "capture", "name": "06-zoom-in", "sha256": "f842c3a97e13313d0d4c01c64c20b08d4f47c3f3b00ade901ec1afeeb7f5d1a3"}
{"ns": 3186285345092, "event": "click", "target": "zoom_out", "at": [282, 34]}
{"ns": 3187261911898, "event": "capture", "name": "07-zoom-out", "sha256": "4432bc733cb935eae072e3473438c4218d4dcd47ac2d31127f831aefe326e490"}
{"ns": 3187270976044, "event": "click", "target": "auto_wall", "at": [534, 34]}
{"ns": 3188244308346, "event": "capture", "name": "08-auto-wall-on", "sha256": "18e295196611c71eda0f42e82a261e3507c975e6f8a75743c463f4d4f336ed11"}
{"ns": 3188252461373, "event": "click", "target": "field", "at": [385, 34]}
{"ns": 3189372448422, "event": "type", "keys": "End, Backspace x5, -1.2, Enter"}
{"ns": 3190642891728, "event": "capture", "name": "09-elevation-minus-1.2", "sha256": "f19f8eb92a80bbcbf34fc4a395c5922653ea7ba14d42cb88dcb78afb6e68c9f3"}
```

## Pixel checks between frames

```
zoom in changes map: (0, 0, 793, 660)
zoom out returns map: None
auto wall changes map: (350, 285, 441, 346)
ramps: controls right of the checkbox unchanged: None
```
