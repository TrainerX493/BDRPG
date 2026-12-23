"""Read the Preview dock out of a captured frame: where its buttons are and what they say."""
import csv, functools, hashlib, io, os, re, subprocess
from PIL import Image, ImageOps


@functools.lru_cache(maxsize=None)
def _ocr(raw, size, zoom):
    image = Image.frombytes("RGB", size, raw)
    image = ImageOps.autocontrast(ImageOps.invert(image.convert("L")).resize([n * zoom for n in size], Image.Resampling.LANCZOS))
    data = io.BytesIO()
    image.save(data, "PNG")
    out = subprocess.run(["tesseract", "-", "-", "--psm", "11", "tsv"], input=data.getvalue(), capture_output=True, check=True,
                         env={**os.environ, "OMP_THREAD_LIMIT": "1"}).stdout.decode()
    rows = csv.DictReader(io.StringIO(out), delimiter="\t", quoting=csv.QUOTE_NONE)
    return [(r["text"], *(int(r[k]) / zoom for k in ("left", "top", "width", "height"))) for r in rows if r["text"].strip()]


def words(image, box, zoom=3):
    """Every word in a box of the frame, with its centre in the frame's pixels."""
    crop = image.crop(box)
    return [(t, (round(box[0] + x + w / 2), round(box[1] + y + h / 2))) for t, x, y, w, h in _ocr(crop.tobytes(), crop.size, zoom)]


def find(image, box, *texts):
    """The centre of the first of these words that reads clearly at one of three sizes."""
    seen = []
    for zoom in (3, 2, 1, 4):
        for word, at in words(image, box, zoom):
            seen.append(word)
            if re.sub("[^A-Za-z]", "", word) in texts:
                return at
    raise LookupError(f"none of {texts} in {seen}")


def state(dock):
    """(playing or paused, Tile Space, facing, revision) as the dock's buttons and status line say."""
    text = " ".join(w for w, _ in words(dock, (0, 0, *dock.size)))
    # Resume and Teleport show only while paused, "Hold ... to run" only while playing.
    play = "paused" if re.search("Resume|Teleport", text) else "playing" if re.search("Pause|Hold|to run", text) else "stopped"
    line = re.search(r"Space\s+#?(\d+)\D+?(North|East|South|West)\W+r?(\d+|O)\b", text)
    return {"playback": play, "tile": int(line[1]) if line else None, "facing": line[2] if line else None,
            "revision": int(line[3].replace("O", "0")) if line else None, "text": text}


def digest(image):
    return hashlib.sha256(image.tobytes()).hexdigest()
