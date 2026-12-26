#!/bin/sh
# Print the hardware sink's system volume as wpctl shows it, for example
# "Volume: 0.76" or "Volume: 0.76 [MUTED]". Prints nothing on failure, which
# the engine treats as 100%.
#   sysvol.sh HARDWARE_SINK
id=$(pw-cli ls Node 2>/dev/null | awk -v want="\"$1\"" '
  /^[ \t]*id [0-9]+,/ { sub(",", "", $2); id = $2 }
  $1 == "node.name" && $3 == want { print id; exit }')
[ -n "$id" ] && wpctl get-volume "$id" 2>/dev/null
exit 0
