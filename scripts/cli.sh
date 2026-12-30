#!/bin/sh
# spacedub-cli, built if anything it is made of has changed, then run:
#
#   scripts/cli.sh perf --unix 1798315200 --tz -21600 --preset techno --count
#   scripts/cli.sh render --out renders/x.wav --seconds 30 --unix ... --preset ...
#   scripts/cli.sh              the commands it has
#
# It is the build the tests use (the `quick` profile: a rebuild is a
# quarter of a minute where the release build's is most of one), and it
# cannot be a stale one, which a comparison of two renders once passed on.
root=$(cd "$(dirname "$0")/.." && pwd)
PATH="$HOME/.cargo/bin:$PATH"; export PATH
(cd "$root/web" && cargo build --quiet --profile quick -p spacedub-cli) || exit 1
exec "$root/web/target/quick/spacedub-cli" "$@"
