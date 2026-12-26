"""Render a stretch of the broadcast to a file, with a spectrogram and
loudness figures, without touching the speakers.

    SPACEDUB_INSTANCE=dev scripts/run-engine.sh &          # if not running
    cd panel && SPACEDUB_INSTANCE=dev uv run python ../scripts/render.py \\
        OUT.wav SECONDS [WHEN]

WHEN is the moment to render: "now" (the default), "+3600" or "-600" for
seconds from now, or a local time like "2026-12-27T03:00". The private
engine's clock is moved there, the band plays with the conductor for
SECONDS, and the phone path is recorded. OUT.png and OUT.txt are written
beside OUT.wav. Keep them out of the repo (renders/ is ignored).

It runs in real time: thirty minutes take thirty minutes. Echo tails and
noise differ from run to run; the notes and the desk moves do not.
"""

import datetime
import os
import subprocess
import sys
import time
from pathlib import Path

from pythonosc.udp_client import SimpleUDPClient

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "panel"))
from common import instance, load_config  # noqa: E402

if instance() == "live":
    sys.exit("set SPACEDUB_INSTANCE=dev: this must not run against the real engine")
system = load_config("system.yaml")
osc = SimpleUDPClient("127.0.0.1", int(system["engine_osc_port"]))

out = Path(sys.argv[1]).resolve()
seconds = float(sys.argv[2])
when = sys.argv[3] if len(sys.argv) > 3 else "now"
if when == "now":
    offset = 0.0
elif when[0] in "+-":
    offset = float(when)
else:
    offset = datetime.datetime.fromisoformat(when).astimezone().timestamp() - time.time()

raw = out.with_suffix(".4ch.wav")
osc.send_message("/sd/band", ["stop"])
# The broadcast as it is heard: the conductor on, the generated riddims,
# nothing held. The dev engine may have been left otherwise.
osc.send_message("/sd/band", ["unhold"])
osc.send_message("/sd/p", ["cond_auto", 1.0])
osc.send_message("/sd/p", ["band_hand", 0.0])
osc.send_message("/sd/dev/clock", [offset])
time.sleep(0.5)
try:
    rec = subprocess.Popen(
        [sys.executable, str(ROOT / "scripts/dev-capture.py"), str(seconds + 1), str(raw)],
        stdout=subprocess.PIPE, text=True, env=os.environ)
    rec.stdout.readline()
    osc.send_message("/sd/band", ["play"])
    rec.wait()
finally:
    # Whatever went wrong, the engine is left stopped and on its own clock.
    osc.send_message("/sd/band", ["stop"])
    osc.send_message("/sd/dev/clock", [0.0])

ff = ["ffmpeg", "-hide_banner", "-nostdin", "-y", "-loglevel", "error"]
# Channels 3-4 are the phone path: the mix before the main volume.
subprocess.run(ff + ["-i", str(raw), "-af", "pan=stereo|c0=c2|c1=c3,atrim=start=1.5",
                     "-c:a", "pcm_s24le", str(out)], check=True)
raw.unlink()
subprocess.run(ff + ["-i", str(out), "-lavfi",
                     "showspectrumpic=s=1600x800:legend=1:scale=log:fscale=log:start=20:stop=16000",
                     str(out.with_suffix(".png"))], check=True)
stats = subprocess.run(
    ["ffmpeg", "-hide_banner", "-nostdin", "-i", str(out), "-af", "ebur128=peak=true", "-f", "null", "-"],
    capture_output=True, text=True).stderr
summary = stats[stats.rfind("Summary:"):] if "Summary:" in stats else stats[-600:]
out.with_suffix(".txt").write_text(f"{out.name}: {seconds:.0f} s at {when}\n{summary}")
print(summary)
