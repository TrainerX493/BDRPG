#!/usr/bin/env bash
# x11.sh EDITOR PROJECT OUT: on a private Xvfb, hold Up, switch to another X11 window and come back with
# Up still down, then let a key go while away, then press Up away, pass through and let it go away.
# Focus is set directly: there is no window manager.
set -eu
editor=$1 out=$3; rm -rf "$out"; mkdir -p "$out/home"; cp -r "$2" "$out/project"
n=$((90 + RANDOM % 400))
Xvfb :$n -screen 0 1366x768x24 >"$out/xvfb.log" 2>&1 & x=$!
trap 'kill $e $o $x 2>/dev/null || true' EXIT
sleep 1; export DISPLAY=:$n HOME=$out/home XDG_RUNTIME_DIR=$out/home; unset WAYLAND_DISPLAY
"$editor" "$out/project" --map 1 --scale 1 --size 1366x768 --view 1,0,48 >"$out/editor.log" 2>&1 & e=$!
for i in $(seq 60); do w=$(xdotool search --name 'BDRPG Editor' | tail -1 || true); [ -n "$w" ] && break; sleep 0.5; done
python3 - <<'P' & o=$!
import ctypes, time
x = ctypes.CDLL("libX11.so.6")
x.XOpenDisplay.restype = ctypes.c_void_p
d = x.XOpenDisplay(None)
d = ctypes.c_void_p(d)
x.XDefaultRootWindow.restype = ctypes.c_ulong
r = x.XDefaultRootWindow(d)
x.XCreateSimpleWindow.restype = ctypes.c_ulong
w = x.XCreateSimpleWindow(d, ctypes.c_ulong(r), 300, 600, 200, 90, 0, 0, 0x203040)
x.XStoreName(d, ctypes.c_ulong(w), b"other window")
x.XMapWindow(d, ctypes.c_ulong(w)); x.XFlush(d)
time.sleep(120)
P
sleep 1; other=$(xdotool search --name 'other window' | tail -1)
shot() { import -window root "$out/$1.png" 2>/dev/null || ffmpeg -loglevel error -y -f x11grab -video_size 1366x768 -i :$n -frames:v 1 "$out/$1.png"; }
xdotool windowfocus --sync "$w"; sleep 4
xdotool mousemove 1030 61 sleep 0.2 click 1; sleep 1; xdotool key Right; sleep 1.2; shot 0-ready
xdotool keydown Up; sleep 0.1; xdotool windowfocus --sync "$other"; sleep 1; shot 1-away
xdotool windowfocus --sync "$w"; sleep 1.5; shot 2-back-up-still-held
xdotool keyup Up; sleep 0.3; xdotool key Up; sleep 1; shot 3-fresh-press
xdotool keydown Down; sleep 0.1; xdotool windowfocus --sync "$other"; sleep 0.8; xdotool keyup Down
xdotool windowfocus --sync "$w"; sleep 1; shot 4-back-down-let-go-while-away
xdotool key Down; sleep 1; shot 5-fresh-press
# A was pressed last, so X11 repeats A and Up stays marked as already down until focus leaves again.
xdotool windowfocus --sync "$other"; xdotool keydown Up keydown a; sleep 0.1
xdotool windowfocus --sync "$w"; sleep 0.6; xdotool windowfocus --sync "$other"; sleep 0.3
xdotool keyup Up keyup a; sleep 0.2; xdotool windowfocus --sync "$w"; sleep 0.6; shot 6-passed-through-with-up
xdotool key Up; sleep 1; shot 7-fresh-press
python3 - "$out" "$(cd "$(dirname "$0")" && pwd)" <<'P'
import sys
from pathlib import Path
sys.path.insert(0, sys.argv[2])
import read
from PIL import Image
for path in sorted(Path(sys.argv[1]).glob("[0-9]*.png")):
    s = read.state(Image.open(path).convert("RGB").crop((960, 24, 1366, 380)))
    print(f"{path.stem:32} {s['playback']} #{s['tile']} {s['facing']}")
P
