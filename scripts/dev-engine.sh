#!/bin/sh
# The private development engine by one command. It runs beside the real
# one under its own names and ports and has no route to the speakers.
#
#   scripts/dev-engine.sh start     start it and wait until it is ready
#   scripts/dev-engine.sh stop      stop it
#   scripts/dev-engine.sh restart
#   scripts/dev-engine.sh status
#   scripts/dev-engine.sh log       where its log is
#
# The log is state/dev.log (SPACEDUB_DEV_LOG names another), which is
# where scripts/dev-post.py looks. `start` ends by printing what the
# engine complained of while it loaded: errors, and "DIALS:" lines
# (a dial that disagrees with config/dials.tsv).
root=$(cd "$(dirname "$0")/.." && pwd)
log=${SPACEDUB_DEV_LOG:-$root/state/dev.log}
# (The whole command line, as check-safety.py has it: "main.scd dev"
# alone is also in the command line of a shell that was asked to look
# for it, which `stop` then killed and `running` took for the engine.)
pat='sclang .*engine/main.scd dev$'
running() { pgrep -f "$pat" >/dev/null; }
stop() {
  pkill -f "$pat"
  pkill -f "H spacedub_dev"
  i=0
  while running && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
}
complaints() { grep -E "^ERROR|not understood|^DIALS:|^WARNING" "$log" | sort | uniq -c | head -40; }
start() {
  if running; then echo "the dev engine is running already (log: $log)"; return 0; fi
  mkdir -p "$(dirname "$log")"
  # (A line at a time: left alone, sclang's output to a file comes in
  # blocks, and the last lines of a listing wait for the next.)
  buf=""; command -v stdbuf >/dev/null && buf="stdbuf -oL -eL"
  SPACEDUB_INSTANCE=dev setsid nohup $buf "$root/scripts/run-engine.sh" > "$log" 2>&1 < /dev/null &
  i=0
  while ! grep -q "ENGINE READY" "$log" 2>/dev/null; do
    sleep 0.5; i=$((i + 1))
    if ! running; then echo "the dev engine stopped while loading; the end of $log:"; tail -30 "$log"; return 1; fi
    if [ $i -gt 180 ]; then echo "not ready after 90 seconds; the end of $log:"; tail -30 "$log"; return 1; fi
  done
  echo "ready after $((i / 2)) s (log: $log)"
  # The sequencer and the conductor add their dials just after.
  sleep 2
  complaints
}
case "$1" in
  start) start ;;
  stop) stop ;;
  restart) stop; if running; then echo "the dev engine did not stop: the old code is still loaded"; exit 1; fi; start ;;
  status) if running; then echo "running (log: $log)"; else echo "not running"; fi ;;
  log) echo "$log" ;;
  *) sed -n '2,15p' "$0"; exit 2 ;;
esac
