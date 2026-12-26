#!/bin/sh
# Compile the Faust sources in dsp/ into SuperCollider plugins and install
# them, with their class files, where sclang and scsynth look by default:
# ~/.local/share/SuperCollider/Extensions/spacedub/. No sudo. Restart the
# engine afterwards. Takes about half a minute.
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
dest="$HOME/.local/share/SuperCollider/Extensions/spacedub"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$dest"
for src in "$root"/dsp/*.dsp; do
  name=$(basename "$src" .dsp)
  cp "$src" "$work/"
  (cd "$work" && faust2supercollider -noprefix "$name.dsp" >/dev/null)
  [ -s "$work/$name.so" ] || { echo "build failed: $name" >&2; exit 1; }
  cp "$work/$name.so" "$dest/"
  cp "$root/dsp/$name.sc" "$dest/"
  echo "installed $name"
done
