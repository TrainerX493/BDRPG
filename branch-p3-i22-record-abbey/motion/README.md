# Lantern Abbey recording

The [animation](abbey.gif) uses all 82 native frames. The GIF scales the 1366×768 source to 1024×576 and reduces the palette. The editor records a fixed-size window. FFmpeg encodes the original frames at 12 fps to `tour.mp4` and the same folder holds `command.txt`, `trace.jsonl` and the per-frame metadata.

The repository’s [script](https://github.com/TrainerX493/BDRPG/blob/5afadabcf5a8bf8d915d2cd3a3c263512da6c6ad/fixtures/abbey-tour.json) uses seed 493. Run from the root with a fresh demo and a clean release editor:

```sh
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-a
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-b --compare .evidence/take-a
```

The [trace](trace.json) is the same take as the animation, presented as a JSON array. The two takes produce identical JSON lines, PNGs, sidecars and MP4s on the recorded host. This compares a build with itself, not against a nonexistent previous motion recorder.
