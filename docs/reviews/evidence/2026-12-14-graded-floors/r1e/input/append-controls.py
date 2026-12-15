"""In the disposable reviewer package only, add the exact frozen 160-case input control."""
import hashlib
from pathlib import Path

proof = Path(__file__).resolve().parent
fixture = (proof / "input-controls.rs").read_bytes()
assert hashlib.sha256(fixture).hexdigest() == "4ad3767cbfb069e523685be3990973a6e61794ce691568ffff2b228291a2e998"
path = Path(".evidence/probe-order-r1d/src/workspace.rs")
assert path.resolve() == Path.cwd() / path
source = path.read_bytes().rstrip()
assert source.endswith(b"}") and b"fn check_r1d_entry" in source
assert b"fn review_r1c_pressed_together" not in source
path.write_bytes(source[:-1] + b"\n" + fixture + b"}\n")
