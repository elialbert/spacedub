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
# SPACEDUB_INSTANCE=dev starts a second, private engine beside the real one:
# its own JACK client (spacedub_dev) and ports (+10), never linked to the
# speakers or the stream. The name is on the command line so that scripts
# can tell the two apart.
exec pw-jack sclang "$root/engine/main.scd" "${SPACEDUB_INSTANCE:-live}"
