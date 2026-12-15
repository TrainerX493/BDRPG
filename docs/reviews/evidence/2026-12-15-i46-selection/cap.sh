#!/usr/bin/env bash
# Usage: cap.sh BIN FIXTURE OUTDIR NAME [extra args...]; captures three display variants.
set -u
bin=$1 fx=$2 out=$3 name=$4; shift 4
for variant in s1-dark s15-dark s1-light; do
  case $variant in
    s1-dark) opts=(--scale 1 --view 13,9,24 --theme dark);;
    s15-dark) opts=(--scale 1.5 --view 13,9,16 --theme dark);;
    s1-light) opts=(--scale 1 --view 13,9,24 --theme light);;
  esac
  DISPLAY=:99 timeout 300 "$bin" "$fx" --capture "$out/$name-$variant.png" --size 1366x768 \
    --map 1 --elevation 0 "${opts[@]}" "$@" >/dev/null 2>"$out/$name-$variant.log" \
    && rm "$out/$name-$variant.log" || echo "FAILED $name $variant"
done
