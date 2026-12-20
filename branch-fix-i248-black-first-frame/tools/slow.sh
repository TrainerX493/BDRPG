#!/bin/sh
exec /usr/bin/taskset -c 0 "$@"
