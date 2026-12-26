#!/bin/sh
# Build web/dist on Cloudflare's build machine (Workers Builds), which has
# python3 and npm but no Rust. On this computer use web/build-web.sh.
set -e
here=$(cd "$(dirname "$0")" && pwd)
# Pinned, so that a new Rust cannot break a deploy. Raise it by hand.
rust=1.101.0
PATH="$HOME/.cargo/bin:$PATH"; export PATH
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
fi
rustup toolchain install "$rust" --profile minimal --target wasm32-unknown-unknown
RUSTUP_TOOLCHAIN=$rust; export RUSTUP_TOOLCHAIN

"$here/build-web.sh"

# build-web.sh carries on without the speech synthesizer. A deploy must
# not: the site would lose the headlines' voice and nobody would notice.
for f in index.html sw.js bundle.json spacedub.wasm vendor/mespeak/mespeak.js; do
  [ -s "$here/dist/$f" ] || { echo "missing from the build: $f"; exit 1; }
done
# The engine runs, makes sound, and stays under the limiter (no audio
# device is involved).
node "$here/test/smoke.mjs" 20
