import time
DOCK=b"\x1b"*3
def run(c):
    c.click(1190,37)
    def blank():
        raw=c.grim("-t","ppm","-g","935,80 330x270","-").split(b"\n",3)[3]
        return raw.count(DOCK)*3/len(raw)>.9
    c.seat.move((1100,220)); time.sleep(.2); c.seat.button("middle",True); time.sleep(.1); r=[]
    for i in range(1,31):
        c.seat.move((1100+i*2,220+i)); r.append(blank())
    c.seat.button("middle",False); c.settle(); c.capture("panned")
    w=[]
    for i in range(15):
        c.seat.wheel(-2); w.append(blank())
    c.settle(); c.capture("zoomed")
    print("geometry pan",sum(r),"of",len(r),"wheel",sum(w),"of",len(w),flush=True)
