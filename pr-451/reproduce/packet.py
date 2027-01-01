#!/usr/bin/env python3
"""One explicit named native stage, calibrated from latest actual screenshot. No input outside native-check."""
import argparse
import hashlib
import json
import os
from pathlib import Path

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("out",type=Path)
    p.add_argument("action")
    p.add_argument("--from-capture",required=True,help="latest actual source shot name without .png")
    p.add_argument("--seen",required=True,help="actual observed exact target/state or focus")
    p.add_argument("--point",nargs=2,type=int)
    p.add_argument("--neutral",nargs=2,type=int)
    p.add_argument("--end",nargs=2,type=int)
    a=p.parse_args()
    state=json.loads((a.out/"stage.json").read_text())
    assert a.action in [state["expected"],*state["auxiliary"]], state
    assert a.from_capture == state["latest"], "first read the latest actual screenshot"
    image=(a.out/(state["latest"]+".png")).read_bytes()
    assert hashlib.sha256(image).hexdigest()==state["latest_sha256"]
    packet=dict(sequence=state["sequence"],source=state["latest"],
                source_sha256=state["latest_sha256"],action=a.action,seen=a.seen)
    for key in ("point","neutral","end"):
        if getattr(a,key) is not None:
            packet[key]=getattr(a,key)
    path=a.out/"requests"/f"{state['sequence']:03}.json"
    assert not path.exists(), "packet already issued; inspect actual ack before next operation"
    pending=path.with_suffix(".partial")
    with pending.open("x") as f:
        json.dump(packet,f,indent=2)
        f.write("\n")
    # Atomic publish once; no replacement of an earlier request.
    os.link(pending,path)  # exclusive publish; do not overwrite a request
    pending.unlink()
    print(path.name)

if __name__ == "__main__":
    main()
