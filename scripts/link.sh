#!/bin/sh
# Make the engine's PipeWire links by name. The engine runs this every few
# seconds, so links come back after any of the three processes restarts.
#
#   link.sh ENGINE_CLIENT HARDWARE_SINK STREAM_CLIENT SPEAKERS(1|0)
#
# Outputs 1-2 go straight to the hardware sink, bypassing Easy Effects and
# the bass boost. Outputs 3-4 go to the stream encoder. With SPEAKERS=0 the
# hardware links are removed instead, so nothing can reach the speakers.
engine=$1; sink=$2; stream=$3; speakers=$4

if [ "$speakers" = "1" ]; then
  pw-link "$engine:out_1" "$sink:playback_FL" 2>/dev/null
  pw-link "$engine:out_2" "$sink:playback_FR" 2>/dev/null
else
  pw-link -d "$engine:out_1" "$sink:playback_FL" 2>/dev/null
  pw-link -d "$engine:out_2" "$sink:playback_FR" 2>/dev/null
fi
pw-link "$engine:out_3" "$stream:input_1" 2>/dev/null
pw-link "$engine:out_4" "$stream:input_2" 2>/dev/null
exit 0
