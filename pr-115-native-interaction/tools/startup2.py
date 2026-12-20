import sys, time
sys.path.insert(0, "HARNESS/tools")
from run115 import Run, EDITOR
r = Run(sys.argv[1]); seq=[]
try:
    r.sway(); r.start(str(EDITOR), str(r.project), "--map", "1", "--scale", "1")
    end = time.monotonic()+12; i=0
    while time.monotonic()<end:
        img, c = r.frame()
        top = sorted(img.getcolors(1<<21), reverse=True)[0][1]
        state = "gray" if top==(63,63,63) else "black" if top==(0,0,0) and c<12 else "editor" if c>100 else f"other{top}/{c}"
        if not seq or seq[-1][1]!=state:
            seq.append((r.t(), state)); r.frame(f"{len(seq):02d}-{state}")
        i+=1
finally:
    r.close()
print(seq)
