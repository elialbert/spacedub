#!/bin/sh
# A picture of the visualizer's harness (panel/static/viz/dev.html: a
# fixture score, no engine, no sound), from a muted headless Chrome with
# WebGL drawn in software.
#
#   scripts/viz-shot.sh OUT.png "bar=31.8&preset=techno" [WIDTH,HEIGHT]
#
# The query is the harness's (the first lines of dev.html list it all):
# bar, preset, world, tier, look, soft, motion, detail, gray, off, reduced.
# The picture is played into the bar over 90 frames and then held, so two
# worlds shot at one bar have the same past. The harness's own bar is
# hidden.
#
# It waits for the frames themselves (web/test/viz-harness.mjs, through
# the DevTools protocol). It used to give Chrome a budget of virtual time
# and take what was on the glass when that ran out, which in software was
# often a picture a few frames old, darker and emptier than the real one.
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
out=$1; query=$2; size=${3:-1280,720}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
STILLS="shot|$query" SHOTS="$dir" SIZE=$(echo "$size" | tr ',' 'x') node "$root/web/test/viz-harness.mjs"
mv "$dir/shot.png" "$out"
