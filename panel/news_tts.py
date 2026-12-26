"""Speak a few lines to WAV files with Kokoro, and exit.

Run by the panel (outside.py) with a JSON job on standard input:

    {"dir": ..., "tag": ..., "lines": [...], "kokoro_dir": ..., "voice": ..., "speed": ...}

It prints the list of files it wrote. Nothing leaves the machine, and the
text is neither logged nor kept: the only trace of a line is its audio, in
the runtime directory, until the panel replaces it.
"""

import json
import sys
import wave
from pathlib import Path

import numpy as np
from kokoro_onnx import Kokoro

job = json.load(sys.stdin)
model = Path(job["kokoro_dir"])
kokoro = Kokoro(str(model / "kokoro-v1.0.onnx"), str(model / "voices-v1.0.bin"))
lang = "en-gb" if job["voice"].startswith("b") else "en-us"
written = []
for i, line in enumerate(job["lines"]):
    try:
        audio, rate = kokoro.create(line, voice=job["voice"], speed=job["speed"], lang=lang)
    except Exception:
        continue
    audio = np.asarray(audio, dtype=np.float32)
    loud = np.flatnonzero(np.abs(audio) > 0.01)
    if loud.size < rate // 2:
        continue
    audio = audio[max(0, loud[0] - 240):loud[-1] + 2400][:rate * 9]
    audio = audio / max(1e-6, float(np.abs(audio).max())) * 0.7
    path = Path(job["dir"]) / f"news-{job['tag']}-{i}.wav"
    with wave.open(str(path), "w") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(int(rate))
        w.writeframes((audio * 32767).astype("<i2").tobytes())
    written.append(str(path))
json.dump(written, sys.stdout)
