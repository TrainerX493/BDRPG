"""Bundle the editor and its Rust movement core into an offline HTML file."""
import base64
import json
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
build = subprocess.run(
    ["cargo", "build", "--lib", "--locked", "--release", "--target", "wasm32-unknown-unknown",
     "--message-format=json-render-diagnostics"],
    cwd=root, check=True, stdout=subprocess.PIPE, text=True,
)
artifacts = (json.loads(line) for line in build.stdout.splitlines())
[wasm_path] = [
    Path(name) for artifact in artifacts
    if artifact["reason"] == "compiler-artifact" and artifact["target"]["name"] == "bdrpg"
    for name in artifact["filenames"] if name.endswith(".wasm")
]
wasm = wasm_path.read_bytes()
target = root / "target"
target.mkdir(exist_ok=True)
page = (root / "editor/index.html").read_text()
page = page.replace("/* STYLE */", (root / "editor/style.css").read_text())
page = page.replace("/* SCRIPT */", "\n".join((root / "editor" / name).read_text() for name in ("model-view.js", "painter.js", "app.js")))
output = target / "Passage Workshop.html"
output.write_text(page.replace("__WASM__", base64.b64encode(wasm).decode()))
print(output)
