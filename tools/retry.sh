#!/bin/sh
# retry.sh N SLEEP CMD [ARG...]
#
# Runs CMD up to N times, SLEEP seconds apart, and stops at the first
# attempt that exits 0. After the Nth failure it exits with that attempt's
# status, so the caller sees the command's own failure. The arguments
# reach CMD as given (spaces intact); a pipeline or `&&` list goes through
# `sh -c '...'`. For the network fetches of ci.yml's required jobs: a feed
# or a download that hiccups once must not cost a required job
# (docs/stability.md §5). POSIX sh: Linux, macOS and git-bash runners.
case $1 in ''|*[!0-9]*|0) set -- ;; esac
case $2 in ''|*[!0-9]*) set -- ;; esac
[ $# -ge 3 ] || { echo "usage: retry.sh N SLEEP CMD [ARG...]" >&2; exit 2; }
n=$1 pause=$2
shift 2
i=1
while :; do
    "$@" && exit 0
    rc=$?
    [ "$i" -lt "$n" ] || { echo "retry.sh: attempt $i of $n failed (exit $rc), giving up: $*" >&2; exit "$rc"; }
    echo "retry.sh: attempt $i of $n failed (exit $rc), retrying in $pause s: $*" >&2
    sleep "$pause"
    i=$((i + 1))
done
