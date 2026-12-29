"""Open the saved synthetic normal run in a new private native window."""
import runpy
from pathlib import Path
run=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))["reopen"]
