#!/bin/sh
# Put the browser version on the machine's Tailscale name, over HTTPS.
# Run once; Tailscale remembers it across reboots and serves the folder
# itself, so nothing of ours has to be running. No sudo. Tailnet only:
# this is `tailscale serve`, never `funnel`.
#
# Why HTTPS: a browser only runs the sound engine (an AudioWorklet), the
# microphone and the offline copy on a secure address. On this machine
# itself, http://127.0.0.1:8480/ from `web/build-web.sh --serve` will do.
#
#   web/serve-https.sh          turn it on, print the address
#   web/serve-https.sh off      turn it off
#
# It serves web/dist as it stands: run web/build-web.sh after a change.
here=$(cd "$(dirname "$0")" && pwd)
port=${SPACEDUB_WEB_PORT:-8449}
if [ "$1" = "off" ]; then
  exec tailscale serve --https="$port" off
fi
[ -f "$here/dist/spacedub.wasm" ] || { echo "nothing built yet: run web/build-web.sh"; exit 1; }
tailscale serve --bg --https="$port" "$here/dist" >/dev/null || exit 1
name=$(tailscale status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["Self"]["DNSName"].rstrip("."))')
echo "https://$name:$port/"
