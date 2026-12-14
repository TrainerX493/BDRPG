# Lantern Abbey recording

The [animation](abbey.gif) uses all 82 native frames. The GIF scales the 1366×768 source to 1024×576 and reduces the palette. The editor records a fixed-size window. FFmpeg encodes the original frames at 12 fps to `tour.mp4` and the same folder holds `command.txt`, `trace.jsonl` and the per-frame metadata.

The repository’s [script](https://github.com/TrainerX493/BDRPG/blob/4e6a5d105f97c89209c2528822ce11503fcb352b/fixtures/abbey-tour.json) uses seed 493. Run from the root with a fresh demo and a clean release editor:

```sh
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-a
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-b --compare .evidence/take-a
```

The [trace](trace.json) is the same take as the animation, presented as a JSON array. The two takes produce identical JSON lines, PNGs, sidecars and MP4s on the recorded host. This compares a build with itself, not against a nonexistent previous motion recorder.

The short recording comparison shows Inspector rows [before](short-before.png) (5afadab) and [after](short-after.png) (4e6a5d1) the review correction. Both are frame 9 of a one-step Abbey route from #288 to #265, seed 493, 1280×720, 1.5×, dark, elevation colors on. In the corrected recording the four map details fit above Diagnostics.
