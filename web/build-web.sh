#!/bin/sh
# Build the browser version into web/dist: a static site, the whole machine
# in a page. Serve that folder from anywhere that speaks HTTPS (or from
# localhost): see web/README.md.
#
#   web/build-web.sh           build
#   web/build-web.sh --serve   build, then serve on http://127.0.0.1:8480/
#
# Needs Rust with the wasm32-unknown-unknown target (rustup target add
# wasm32-unknown-unknown) and python3. Faust is not needed: the Rust made
# from the .dsp files is in the repository (web/build-faust.sh makes it).
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
dist="$here/dist"
PATH="$HOME/.cargo/bin:$PATH"; export PATH

# SIMD is in every browser that has AudioWorklet, and the spring tank
# leans on it.
(cd "$here" && RUSTFLAGS="-C target-feature=+simd128" cargo build --release -p spacedub-wasm --target wasm32-unknown-unknown)

rm -rf "$dist"
mkdir -p "$dist"
cp "$here"/app/*.html "$here"/app/*.js "$here"/app/manifest.json "$dist/"
cp "$here/target/wasm32-unknown-unknown/release/spacedub_wasm.wasm" "$dist/spacedub.wasm"
# The board (the desk on one desktop screen) and the dials are one file
# each for both pages, and /board is the page with the board up.
cp "$root/panel/static/board.js" "$root/panel/static/dials.js" "$root/panel/static/viz.js" "$dist/"
# The visualizer: its modules, and Three.js as it is kept in the repository
# (scripts/fetch-three.sh says how it got there).
mkdir -p "$dist/viz/worlds" "$dist/vendor"
# (dev.html is the harness: a fixture score and a scrub bar, no engine.)
cp "$root"/panel/static/viz/*.js "$root"/panel/static/viz/dev.html "$dist/viz/"
cp "$root"/panel/static/viz/worlds/*.js "$dist/viz/worlds/"
cp "$root"/panel/static/vendor/three.* "$dist/vendor/"
cp "$here/app/index.html" "$dist/board.html"
cp "$root"/panel/static/icon-192.png "$root"/panel/static/icon-512.png "$root"/panel/static/apple-touch-icon.png "$dist/"

# The speech synthesizer for the headlines: meSpeak (eSpeak in JavaScript,
# GPL), fetched once from npm and kept out of the repository. Without it
# everything else works and the headlines say so.
vendor="$here/app/vendor/mespeak"
if [ ! -f "$vendor/mespeak.js" ] && [ "${SPACEDUB_NO_SPEECH:-0}" != "1" ] && command -v npm >/dev/null 2>&1; then
  tmp=$(mktemp -d)
  if (cd "$tmp" && npm pack --silent mespeak@2.0.2 >/dev/null 2>&1 && tar xzf mespeak-2.0.2.tgz) && [ -f "$tmp/package/src/ESpeak.js" ]; then
    mkdir -p "$vendor/voices/en"
    # The package is two CommonJS modules for Node. Wrapped, they are one
    # script for the page that leaves `meSpeak` behind.
    {
      echo "// meSpeak 2.0.2 (eSpeak in JavaScript, GNU GPL), wrapped for the page by web/build-web.sh."
      echo "(function () {"
      echo "var m1 = { exports: {} };"
      echo "(function (module, exports) {"
      cat "$tmp/package/src/ESpeak.js"
      echo "})(m1, m1.exports);"
      echo "var m2 = { exports: {} };"
      echo "(function (module, exports, require) {"
      cat "$tmp/package/src/index.js"
      echo "})(m2, m2.exports, function () { return m1.exports; });"
      echo "window.meSpeak = m2.exports;"
      echo "})();"
    } > "$vendor/mespeak.js"
    cp "$tmp/package/src/mespeak_config.json" "$vendor/"
    cp "$tmp/package/voices/en/en.json" "$vendor/voices/en/"
    echo "fetched meSpeak 2.0.2 for the headlines"
  else
    echo "no speech synthesizer: could not fetch meSpeak (the headlines will say so)"
  fi
  rm -rf "$tmp"
fi
if [ -f "$vendor/mespeak.js" ]; then
  mkdir -p "$dist/vendor"
  cp -r "$vendor" "$dist/vendor/"
fi

# The presets and the saved tuning, as the page's own.
commit=$(git -C "$root" rev-parse --short HEAD 2>/dev/null || echo unknown)
[ -z "$(git -C "$root" status --porcelain --untracked-files=no 2>/dev/null)" ] || commit="$commit+changes"
stamp=$(date +%Y%m%d-%H%M%S)
python3 - "$root" "$dist" "$commit" "$stamp" <<'PY'
import json, pathlib, sys
root, dist, commit, stamp = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3], sys.argv[4]
bundle = {
    "commit": commit,
    "built": stamp,
    "desk_yaml": (root / "config/desk.yaml").read_text(),
    "presets": {p.stem: p.read_text() for p in sorted((root / "config/presets").glob("*.yaml")) if p.stem != "random"},
}
(dist / "bundle.json").write_text(json.dumps(bundle))
sw = (dist / "sw.js").read_text().replace("spacedub-BUILD", "spacedub-" + stamp)
# Every module of the visualizer is kept for the page with the network down.
viz = sorted(str(p.relative_to(dist)) for p in (dist / "viz").rglob("*.js"))
sw = sw.replace("'VIZ_FILES'", ", ".join(repr(f) for f in viz))
if (dist / "vendor/mespeak/mespeak.js").exists():
    sw = sw.replace("'apple-touch-icon.png']", "'apple-touch-icon.png',\n  'vendor/mespeak/mespeak.js', 'vendor/mespeak/mespeak_config.json', 'vendor/mespeak/voices/en/en.json']")
# SPACEDUB_NO_OFFLINE=1: a build for trying things on a phone. Its service
# worker throws the copy away and steps aside, so a reload is the new build.
import os
if os.environ.get("SPACEDUB_NO_OFFLINE") == "1":
    sw = "// " + stamp + """: no offline copy in this build.
self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', e => e.waitUntil(caches.keys().then(ks => Promise.all(ks.map(k => caches.delete(k)))).then(() => self.registration.unregister()).then(() => self.clients.matchAll()).then(cs => cs.forEach(c => c.navigate(c.url)))));
"""
(dist / "sw.js").write_text(sw)
print(f"bundle: {len(bundle['presets'])} presets, commit {commit}")
PY
echo "built $dist ($(du -sh "$dist" | cut -f1))"

if [ "$1" = "--serve" ]; then
  echo "serving http://127.0.0.1:8480/  (this machine only)"
  cd "$dist" && exec python3 -m http.server 8480 --bind 127.0.0.1
fi
