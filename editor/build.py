"""Bundle the editor and its Rust movement core into an offline HTML file."""
import base64
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
subprocess.run(["cargo", "build", "--release", "--target", "wasm32-unknown-unknown"], cwd=root, check=True)
target = root / "target"
wasm = (target / "wasm32-unknown-unknown/release/bdrpg.wasm").read_bytes()
page = (root / "editor/index.html").read_text()
page = page.replace("/* STYLE */", (root / "editor/style.css").read_text())
page = page.replace("/* SCRIPT */", "\n".join((root / "editor" / name).read_text() for name in ("model-view.js", "painter.js", "app.js")))
output = target / "Passage Workshop.html"
output.write_text(page.replace("__WASM__", base64.b64encode(wasm).decode()))
print(output)
