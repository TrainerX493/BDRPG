"""Check a one-step Abbey take at elevation 0 and its counterpart at elevation 4."""
import json
from pathlib import Path
import runpy
import shutil
import sys
import tempfile


def verify(read_take, level, higher):
    key, poses = read_take(level)
    high_key, high_poses = read_take(higher)
    assert len(poses) == 10 and poses == high_poses
    first = json.loads((level / "0000.json").read_text())
    upper = json.loads((higher / "0000.json").read_text())
    assert first["elevation"] == 0 and upper["elevation"] == 4
    assert first["camera"] == upper["camera"]
    assert (level / "0000.png").read_bytes() != (higher / "0000.png").read_bytes()
    failures = []
    if high_key == key:
        failures.append("comparison across elevations")
    with tempfile.TemporaryDirectory() as tmp:
        take = Path(tmp) / "copy"
        shutil.copytree(level, take)
        image, last = take / "0000.png", take / "0009.png"
        raw, other = image.read_bytes(), last.read_bytes()
        assert len(raw) > 65536 and raw[:24] == other[:24] and raw != other
        meta = take / "0000.json"
        original = meta.read_bytes()

        def reject(label):
            try:
                read_take(take)
            except ValueError:
                return
            failures.append(label)

        image.write_bytes(other)
        last.write_bytes(raw)
        reject("swapped frames")
        last.write_bytes(other)
        image.write_bytes(raw[:65536] + bytes([raw[65536] ^ 1]) + raw[65537:])
        reject("changed payload beyond first 64 KiB")
        image.write_bytes(raw)
        meta.write_text(json.dumps({k: v for k, v in first.items() if k != "png_crc32"}))
        reject("missing checksum")
        meta.write_text(json.dumps({**first, "elevation": 4}))
        reject("elevation changes within take")
        meta.write_bytes(original)
        assert read_take(take) == (key, poses)

        # Another build may legitimately paint different pixels. The pair must
        # still match internally: substitute the PNG and both of its digests.
        image.write_bytes((higher / "0000.png").read_bytes())
        meta.write_text(json.dumps({**first, "png_blake3": upper["png_blake3"],
                                    "png_crc32": upper["png_crc32"]}))
        assert read_take(take) == (key, poses)
    assert not failures, f"Accepted: {failures}"
    print("Rejected swaps, damage, missing checksums and both elevation mismatches.")
    print("Matched capture settings permit a changed image with its own checksums.")


if __name__ == "__main__":
    read = runpy.run_path("tools/record-tour.py")["read_take"]
    verify(read, Path(sys.argv[1]), Path(sys.argv[2]))
