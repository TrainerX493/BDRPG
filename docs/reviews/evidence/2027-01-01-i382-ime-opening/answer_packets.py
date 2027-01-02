"""Scripted operator for Dot's steps.py: answers each packet with points measured once per window size."""
import hashlib, json, sys, time
from pathlib import Path
out, key = Path(sys.argv[1]), sys.argv[2]
P = {
 "1280x720-1":   dict(wall=(1148,245), field=(564,387), apply=(430,426), outliner=(101,61), floor=(90,261), fs=(120,261), ps=(221,34), find=(80,100), elev=(551,34), target=(624,412)),
 "1280x720-1.5": dict(wall=(1082,368), field=(526,400), apply=(326,458), outliner=(151,91), floor=(135,392), fs=(180,392), ps=(331,51), find=(130,150), elev=(448,78), target=(618,484)),
 "1366x768-1":   dict(wall=(1234,245), field=(607,411), apply=(473,450), outliner=(101,61), floor=(90,261), fs=(120,261), ps=(221,34), find=(80,100), elev=(551,34), target=(667,436)),
 "1366x768-1.5": dict(wall=(1168,368), field=(568,424), apply=(368,482), outliner=(151,91), floor=(135,392), fs=(180,392), ps=(331,51), find=(130,149), elev=(361,82), target=(660,493)),
}[key]
click = {"open-wall":"wall","focus-wall":"field","apply-wall":"apply","outliner":"outliner","choose-floor":"floor","focus-find":"find","focus-floor-cancel":"elev","focus-floor":"elev","paint-floor":"target"}
done = 0
while True:
    try: s = json.loads((out/"stage.json").read_text())
    except (FileNotFoundError, ValueError): time.sleep(.05); continue
    if s["sequence"] == done: time.sleep(.05); continue
    done = s["sequence"]; a = s["expected"]
    v = dict(sequence=done, source=s["latest"], source_sha256=s["latest_sha256"], action=a, observed=s["expected_observation"],
             seen="scripted operator, not read by eye here; required: " + s["required_seen_literal"])
    if a in click: v["point"] = list(P[click[a]])
    if a == "choose-floor": v["pencil_sample"], v["floor_sample"] = list(P["ps"]), list(P["fs"])
    t = out/"requests"/f"{done:03}.part"; t.write_text(json.dumps(v)); t.rename(out/"requests"/f"{done:03}.json")
    if a == "finish": break
