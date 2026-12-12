import os
import subprocess
import sys
from pathlib import Path

# Links the probe against the rlibs of a prior `cargo build --release` in desktop/.
root = Path("desktop/target/release")
source, output = map(Path, sys.argv[1:])
artifact_root = root / "build"
artifacts = list(artifact_root.rglob("*.rlib")) + list((root / "deps").glob("*.rlib"))
dirs = sorted({str(path.parent) for path in artifact_root.rglob("out/*") if path.suffix in {".rlib", ".rmeta", ".so"}})
rustc = Path.home() / ".cache/bdrpg/cargo/bin/rustc"
env = dict(os.environ, RUSTUP_HOME=str(Path.home() / ".cache/bdrpg/rustup"))
args = [str(rustc), "--edition=2021", "--crate-name", "portal_probe", "-C", "opt-level=1"]
args.extend("-Ldependency=" + directory for directory in dirs)
args.append("-Ldependency=" + str(root / "deps"))
for crate in ("ashpd", "bevy", "url"):
    lib = max((path for path in artifacts if path.name.startswith(f"lib{crate}-")), key=lambda path: path.stat().st_mtime_ns)
    args.extend(("--extern", f"{crate}={lib}"))
sys.exit(subprocess.run([*args, str(source), "-o", str(output)], env=env).returncode)
