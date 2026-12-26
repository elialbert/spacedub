#!/bin/sh
# Start the engine: headless sclang, which boots scsynth under pw-jack.
#
# SPACEDUB_SPEAKERS=0 keeps outputs 1-2 unlinked from the hardware, for
# development. The stream still works.
root=$(cd "$(dirname "$0")/.." && pwd)
export SPACEDUB_ROOT="$root"
export QT_QPA_PLATFORM=offscreen
# scsynth must not connect itself to anything. scripts/link.sh does it.
export SC_JACK_DEFAULT_OUTPUTS=""
export SC_JACK_DEFAULT_INPUTS=""
exec pw-jack sclang "$root/engine/main.scd"
