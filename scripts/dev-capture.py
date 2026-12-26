"""Record the engine's four outputs to a WAV file, for looking at levels and
spectra without ears. Channels 1-2 are the speaker path, 3-4 the phone path.

    cd panel && SPACEDUB_INSTANCE=dev uv run python ../scripts/dev-capture.py SECONDS OUT.wav

It only listens. Use it with the private development engine
(SPACEDUB_INSTANCE=dev scripts/run-engine.sh), which cannot reach the
speakers. Keep OUT.wav out of
the repo.
"""

import signal
import subprocess
import sys
import time
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "panel"))
from common import load_config  # noqa: E402

system = load_config("system.yaml")
ENGINE, CAP = system["engine_client"], "spacedub_capture"

seconds, out = float(sys.argv[1]), sys.argv[2]
rec = subprocess.Popen(
    ["pw-jack", "ffmpeg", "-hide_banner", "-loglevel", "error", "-nostdin", "-y",
     "-f", "jack", "-channels", "4", "-i", CAP, "-c:a", "pcm_s24le", out],
)
time.sleep(1.5)
for n in range(1, 5):
    subprocess.run(["pw-link", f"{ENGINE}:out_{n}", f"{CAP}:input_{n}"], check=True)
print("recording", flush=True)
time.sleep(seconds)
rec.send_signal(signal.SIGINT)
rec.wait(timeout=10)
