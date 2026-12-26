#!/bin/sh
# Put HTTPS in front of the panel, on the machine's Tailscale name. Run once;
# Tailscale remembers it across reboots. No sudo (the user is the Tailscale
# operator). Tailnet only: this is `tailscale serve`, never `funnel`.
#
# Why: a phone browser only gives a page the microphone over HTTPS, and a
# stable name can go on the home screen. The plain address,
# http://<tailscale address>:8460/, keeps working and is the fallback when
# the phone's DNS is not Tailscale's.
#
#   scripts/serve-https.sh          turn it on, print the address
#   scripts/serve-https.sh off      turn it off
port=${SPACEDUB_HTTPS_PORT:-8448}
if [ "$1" = "off" ]; then
  exec tailscale serve --https="$port" off
fi
tailscale serve --bg --https="$port" http://127.0.0.1:8460 >/dev/null || exit 1
name=$(tailscale status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["Self"]["DNSName"].rstrip("."))')
echo "https://$name:$port/"
