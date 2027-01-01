#!/bin/sh
# The tests of the browser engine, in tiers. All of it is offline: no
# engine, no audio device, nothing reaches the speakers.
#
#   scripts/test.sh safety     the limits, on every preset (under a minute)
#   scripts/test.sh            everything that is not marked extended
#                              (under five minutes, the safety tier in it)
#   scripts/test.sh extended   only the tests marked extended: the long
#                              sweeps, for when there is a bug to hunt
#   scripts/test.sh NAME       the tests whose name has NAME in it,
#                              extended or not (`parity::`, `the_pad`)
#
# Anything after the first word goes to the test binary (`--nocapture`).
# A test is marked extended with `#[ignore = "extended"]`.
set -e
PATH="$HOME/.cargo/bin:$PATH"; export PATH
cd "$(dirname "$0")/../web"
run() { cargo test --profile quick -p spacedub-core "$@"; }
# Every tier but safety plays the tests' own copy of the presets.
kept=crates/spacedub-core/tests/fixtures/presets
stale=$(for f in ../config/presets/*.yaml; do n=$(basename "$f"); [ "$n" = random.yaml ] || cmp -s "$f" "$kept/$n" || printf ' %s' "${n%.yaml}"; done)
[ -z "$stale" ] || echo "presets saved since the tests' copy was made (only the safety tier plays them as they are; scripts/post-fixtures.py stale brings them over):$stale"
tier=${1:-quick}
[ $# -gt 0 ] && shift
case "$tier" in -*) echo "the first word is a tier or a test's name, not $tier (scripts/test.sh NAME $tier)"; exit 2 ;; esac
case "$tier" in
  quick)    run -- "$@" ;;
  safety)   run --test suite -- safety:: "$@" ;;
  extended) run --test suite -- --ignored "$@" ;;
  *)        # (A name that matches no test is a mistake, not a pass.)
            out=$(mktemp); trap 'rm -f "$out"' EXIT
            set +e; run --test suite -- --include-ignored "$tier" "$@" 2>&1 | tee "$out"; set -e
            grep -q "^test result: ok" "$out" || exit 1
            if grep -q "^running 0 tests" "$out"; then echo "no test has \"$tier\" in its name"; exit 1; fi ;;
esac
