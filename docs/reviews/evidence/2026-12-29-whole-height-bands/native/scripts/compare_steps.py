"""Optional native fixed/Follow exact-offset comparison witnesses."""
import runpy
from pathlib import Path
run=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))["compare_case"]
