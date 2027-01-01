#!/bin/sh
# Three.js for the visualizer, pinned, into panel/static/vendor: the two
# modules of the build (three.module.min.js imports ./three.core.min.js)
# and the licence. They are kept in the repository, so the panel and the
# browser version need no network and no CDN; this is how they got there
# and how a new version is taken. It does nothing where they are.
#
#   scripts/fetch-three.sh          fetch if missing
#   scripts/fetch-three.sh --force  fetch again
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
dest="$root/panel/static/vendor"
ver=0.172.0
# npm's own record of the package (npm view three@0.172.0 dist.integrity).
want="sha512-6HMgMlzU97MsV7D/tY8Va38b83kz8YJX+BefKjspMNAv0Vx6dxMogHOrnRl/sbMIs3BPUKijPqDqJ/+UwJbIow=="
if [ "$1" != "--force" ] && [ -s "$dest/three.module.min.js" ] && [ -s "$dest/three.core.min.js" ]; then exit 0; fi
command -v npm >/dev/null 2>&1 || { echo "fetch-three: npm is needed"; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && npm pack --silent "three@$ver" >/dev/null)
got="sha512-$(openssl dgst -sha512 -binary "$tmp/three-$ver.tgz" | openssl base64 -A)"
[ "$got" = "$want" ] || { echo "fetch-three: the package is not the one pinned ($got)"; exit 1; }
(cd "$tmp" && tar xzf "three-$ver.tgz")
mkdir -p "$dest"
cp "$tmp/package/build/three.module.min.js" "$tmp/package/build/three.core.min.js" "$dest/"
cp "$tmp/package/LICENSE" "$dest/three.LICENSE"
echo "fetched three@$ver into $dest"
