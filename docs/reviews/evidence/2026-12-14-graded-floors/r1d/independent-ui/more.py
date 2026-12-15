"""After widget.py; only adds tests to the disposable copy."""
import subprocess, os
from pathlib import Path
probe=Path('.evidence/probe-order-r1d')
work=probe/'src/workspace.rs'
here=Path(__file__).resolve().parent
src=work.read_text().rstrip()
assert src.endswith('}') and 'fn check_r1d_more' not in src
work.write_text(src[:-1]+(here/'more.rs').read_text()+'}\n')
env=dict(os.environ,CARGO_TARGET_DIR=str(Path('desktop/target').resolve()))
raise SystemExit(subprocess.call(['cargo','test','--manifest-path',str(probe/'Cargo.toml'),'--locked','--offline','--','check_r1d_more','--test-threads','1','--nocapture'],env=env))
