#!/bin/sh
# Usage: do.sh RUN_DIR COMMAND...  (waits until the driver reports it ran)
run=$1; shift
rm -f "$run/DONE"
echo "$*" > /tmp/i125.fifo
for i in $(seq 1 100); do [ -f "$run/DONE" ] && exit 0; sleep 0.2; done
echo "timeout"; exit 1
