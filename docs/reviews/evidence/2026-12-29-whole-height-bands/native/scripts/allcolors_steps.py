"""Separate all-height rendering run if menu item was not calibrated."""
import runpy
from pathlib import Path
run=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))["allcolors"]
