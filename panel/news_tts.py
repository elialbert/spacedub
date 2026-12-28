"""Speak a few lines to WAV files with Kokoro, and exit.

Run by the panel (outside.py) with a JSON job on standard input:

    {"dir": ..., "tag": ..., "lines": [...], "kokoro_dir": ..., "voice": ..., "speed": ...,
     "others": [...]}

It prints the files it wrote, as {"files": [...], "alt": [...]}: `alt` is
the same lines in the same order, each said by one of the `others` in turn
(the "Other speakers" dial plays those). A line no other voice could say
is its own file again, so the two lists always match. Nothing leaves the machine, and the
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
have = set(kokoro.get_voices())
others = [v for v in job.get("others") or [] if v in have and v != job["voice"]]


def say(line: str, voice: str, path: Path) -> bool:
    """One line by one voice, to a file. False if it came to nothing."""
    try:
        audio, rate = kokoro.create(line, voice=voice, speed=job["speed"],
                                    lang="en-gb" if voice.startswith("b") else "en-us")
    except Exception:
        return False
    audio = np.asarray(audio, dtype=np.float32)
    loud = np.flatnonzero(np.abs(audio) > 0.01)
    if loud.size < rate // 2:
        return False
    audio = audio[max(0, loud[0] - 240):loud[-1] + 2400][:rate * 9]
    audio = audio / max(1e-6, float(np.abs(audio).max())) * 0.7
    with wave.open(str(path), "w") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(int(rate))
        w.writeframes((audio * 32767).astype("<i2").tobytes())
    return True


written, alt = [], []
for i, line in enumerate(job["lines"]):
    path = Path(job["dir"]) / f"news-{job['tag']}-{i}.wav"
    if not say(line, job["voice"], path):
        continue
    other = Path(job["dir"]) / f"news-{job['tag']}-{i}-alt.wav"
    written.append(str(path))
    alt.append(str(other) if others and say(line, others[len(alt) % len(others)], other) else str(path))
json.dump({"files": written, "alt": alt}, sys.stdout)
