#!/bin/sh
# Use the usual host compiler and separate allocation counters from timed runs.
set -eu
exec "${HOST_CC:-cc}" "$@" "$(dirname "$0")/allocations.c" \
    -Wl,--wrap=malloc,--wrap=calloc,--wrap=realloc
