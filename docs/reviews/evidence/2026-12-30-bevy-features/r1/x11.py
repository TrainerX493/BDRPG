"""x11.py EDITOR PROJECT OUT DISPLAYNUM: real XTEST pointer, key and clipboard input on Xvfb."""
import ctypes as C, os, shutil, subprocess, sys, time, hashlib
ed, proj, out, n = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
os.makedirs(out); shutil.copytree(proj, out + "/project"); os.makedirs(out + "/home")
d = ":" + n
xv = subprocess.Popen(["Xvfb", d, "-screen", "0", "1280x720x24", "-nolisten", "tcp"], stderr=subprocess.DEVNULL)
time.sleep(1.5)
env = {"PATH": os.environ["PATH"], "HOME": out + "/home", "DISPLAY": d, "LANG": "C.UTF-8", "RUST_LOG": "info"}
p = subprocess.Popen([ed, out + "/project"], env=env, stdout=open(out + "/editor.log", "w"), stderr=subprocess.STDOUT)
X = C.CDLL("libX11.so.6"); T = C.CDLL("libXtst.so.6")
X.XOpenDisplay.restype = C.c_void_p; X.XOpenDisplay.argtypes = [C.c_char_p]
for f in (X.XSync, X.XDefaultRootWindow, X.XKeysymToKeycode, X.XSetInputFocus, X.XQueryTree, T.XTestFakeMotionEvent, T.XTestFakeButtonEvent, T.XTestFakeKeyEvent): f.argtypes = None
X.XDefaultRootWindow.restype = C.c_ulong; X.XStringToKeysym.restype = C.c_ulong
dp = C.c_void_p(X.XOpenDisplay(d.encode())); root = C.c_ulong(X.XDefaultRootWindow(dp))
sync = lambda: X.XSync(dp, 0)
def shot(name=None):
    raw = subprocess.run(["import", "-display", d, "-window", "root", "ppm:-"], capture_output=True, env=env).stdout
    if name: open(f"{out}/{name}.ppm", "wb").write(raw); print(name, hashlib.sha256(raw).hexdigest()[:16], flush=True)
    return raw
def settle():
    last, same = None, 0
    for _ in range(80):
        r = shot(); same = same + 1 if r == last else 0; last = r
        if same >= 2 and len(set(r[60::301])) > 12: return
    print("never settled")
def move(x, y): T.XTestFakeMotionEvent(dp, 0, x, y, C.c_ulong(0)); sync(); time.sleep(.1)
def click(x, y, b=1):
    move(x, y); T.XTestFakeButtonEvent(dp, b, 1, C.c_ulong(0)); sync(); time.sleep(.07); T.XTestFakeButtonEvent(dp, b, 0, C.c_ulong(0)); sync(); settle()
def key(ch):
    codes = [X.XKeysymToKeycode(dp, C.c_ulong(X.XStringToKeysym(k.encode()))) for k in ch.split("+")]
    for c in codes: T.XTestFakeKeyEvent(dp, c, 1, C.c_ulong(0)); sync(); time.sleep(.04)
    for c in reversed(codes): T.XTestFakeKeyEvent(dp, c, 0, C.c_ulong(0)); sync(); time.sleep(.04)
    time.sleep(.1)
def typ(t):
    for c in t: key({".": "period"}.get(c, c))
def rest(name): move(512, 717); settle(); shot(name)
try:
    time.sleep(3); settle()
    r, par, kids, cnt = C.c_ulong(), C.c_ulong(), C.POINTER(C.c_ulong)(), C.c_uint()
    X.XQueryTree(dp, root, C.byref(r), C.byref(par), C.byref(kids), C.byref(cnt))
    for i in range(cnt.value): X.XSetInputFocus(dp, C.c_ulong(kids[i]), 1, C.c_ulong(0)); sync()
    time.sleep(.5); rest("0-start")
    click(384, 34); key("Control_L+a"); typ("0.5"); key("Control_L+a"); key("Control_L+c"); key("Return"); rest("1-typed")
    click(384, 34); key("Control_L+a"); typ("0.25"); key("Return"); rest("2-second")
    click(384, 34); key("Control_L+a"); key("Control_L+v"); key("Return"); rest("3-pasted")
    click(384, 34); key("Control_L+a"); typ("0"); key("Return")
    key("Control_L+f"); click(700, 640); rest("4-painted")
    key("Control_L+s"); time.sleep(1); rest("5-saved")
    move(700, 640); T.XTestFakeKeyEvent(dp, X.XKeysymToKeycode(dp, C.c_ulong(X.XStringToKeysym(b"Control_L"))), 1, C.c_ulong(0)); sync()
    for _ in range(4): T.XTestFakeButtonEvent(dp, 4, 1, C.c_ulong(0)); T.XTestFakeButtonEvent(dp, 4, 0, C.c_ulong(0)); sync(); time.sleep(.2)
    T.XTestFakeKeyEvent(dp, X.XKeysymToKeycode(dp, C.c_ulong(X.XStringToKeysym(b"Control_L"))), 0, C.c_ulong(0)); rest("6-wheel")
    print("alive", p.poll() is None, "project", hashlib.sha256(open(out + "/project/project.json", "rb").read()).hexdigest()[:16])
finally:
    p.terminate(); p.wait(); xv.terminate(); xv.wait()
