#!/bin/sh
# A picture of the visualizer's harness (panel/static/viz/dev.html: a
# fixture score, no engine, no sound), from a muted headless Chrome with
# WebGL drawn in software.
#
#   scripts/viz-shot.sh OUT.png "bar=31.8&preset=techno" [WIDTH,HEIGHT]
#
# The query is the harness's: bar, preset, world, tier, play, versions,
# reduced. The harness's own bar is hidden.
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
out=$1; query=$2; size=${3:-1280,720}
port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
(cd "$root/panel/static" && exec python3 -m http.server "$port" --bind 127.0.0.1 >/dev/null 2>&1) &
srv=$!
prof=$(mktemp -d)
trap 'kill $srv 2>/dev/null; rm -rf "$prof"' EXIT
sleep 0.6
google-chrome --headless=new --disable-audio-output --mute-audio --no-first-run --no-default-browser-check \
  --enable-logging=stderr --use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist --hide-scrollbars \
  --user-data-dir="$prof" --window-size="$size" --virtual-time-budget="${VT:-6000}" \
  --screenshot="$out" "http://127.0.0.1:$port/viz/dev.html?ui=0&$query" 2>&1 | grep -iE "CONSOLE.*(error|warn)|Uncaught|THREE\." | head -20 || true
