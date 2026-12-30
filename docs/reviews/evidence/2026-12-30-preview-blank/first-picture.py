"""When Play's picture first shows, and what a second editor window shows while it starts."""
import time
def dockshare(raw): return raw.count(b"\x1b\x1b\x1b")*3/len(raw)
def run(c):
    c.move(400,700)
    for i in range(3):
        t0=time.monotonic(); c.press("Space"); time.sleep(.02); c.release(); r=[]
        while time.monotonic()-t0<.8:
            raw=c.grim("-t","ppm","-g","935,170 60x20","-").split(b"\n",3)[3]
            r.append((round((time.monotonic()-t0)*1000), "dock" if raw==b"\x1b"*len(raw) else "picture"))
        ch=[r[0]]+[b for a,b in zip(r,r[1:]) if a[1]!=b[1]]
        print("play",i,ch,flush=True); c.settle(); c.capture(f"play{i}"); 
        if i<2:
            c.click(1005,61); c.move(400,700)
    t0=time.monotonic(); c.start("editor2", str(c.options.editor), str(c.project)); r=[]
    while time.monotonic()-t0<6:
        raw=c.grim("-t","ppm","-g","660,10 600x680","-").split(b"\n",3)[3]
        n=len({raw[i:i+3] for i in range(0,len(raw),3*97)})
        kind="flat "+raw[:3].hex() if n==1 else "editor"
        r.append((round((time.monotonic()-t0)*1000),kind))
    print("start",[r[0]]+[b for a,b in zip(r,r[1:]) if a[1]!=b[1]],flush=True); c.capture("two")
