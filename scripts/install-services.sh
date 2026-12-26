#!/bin/sh
# Install the three systemd user services and start them. No sudo.
# The units expect the repo at ~/Projects/spacedub.
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
dest="$HOME/.config/systemd/user"
mkdir -p "$dest"
for n in engine stream panel; do
  ln -sf "$root/scripts/systemd/spacedub-$n.service" "$dest/spacedub-$n.service"
done
systemctl --user daemon-reload
systemctl --user enable --now spacedub-engine spacedub-stream spacedub-panel
systemctl --user --no-pager status spacedub-engine spacedub-stream spacedub-panel | grep -E '●|Active:'
