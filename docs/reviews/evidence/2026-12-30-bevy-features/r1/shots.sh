#!/bin/bash
# shots.sh EDITOR OUT : captures with settings the author did not use, on private Sway
set -u; ed=$1; out=$2; mkdir -p $out; O=~/.cache/bdrpg/review-402
export XDG_RUNTIME_DIR=$(mktemp -d /tmp/cap.XXXXXX) WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman HOME=$out; unset DISPLAY
printf 'xwayland disable\noutput HEADLESS-1 mode 3000x2000 scale 1\ndefault_border none\nfor_window [app_id=".*"] floating enable\n' > $out/sway.conf
sway -c $out/sway.conf > $out/sway.log 2>&1 & s=$!
until w=$(cd $XDG_RUNTIME_DIR; ls wayland-? 2>/dev/null); do sleep .1; done; export WAYLAND_DISPLAY=$w
cd $O/P
c() { n=$1; p=$2; shift 2; $ed $p --capture $out/$n.png "$@" > $out/$n.log 2>&1 || echo "$n failed: $(tail -1 $out/$n.log)"; }
c hidpi strata --map 2 --size 2560x1440 --scale 2 --theme light
c frac bridge --map 1 --size 1500x940 --scale 1.25 --theme dark --color-elevations on --elevation 0.5
c view-close abbey --map 1 --view 6.25,9.5,71 --size 1024x640 --theme light
c view-far dense --map 1 --view 30,-12,7 --size 1700x1000 --theme dark --grid off
c compare-band strata --map 2 --compare 1 --compare-offset 3,-2,0.5 --compare-opacity 65 --theme light
c compare-outline strata --map 3 --compare 2 --compare-outline on --view 4,4,33
c select-only two --map 2 --select 1,1,5,4 --theme light --scale 1.5 --size 1366x768
c paste-turn two --map 2 --select 0,0,4,3 --paste 9,5,3,0 --generated-walls off
kill $s; wait $s 2>/dev/null; rm -rf $XDG_RUNTIME_DIR
