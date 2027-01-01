#!/usr/bin/env python3
"""One strip, the same bars, from both engines, band by band.

    cd panel
    SPACEDUB_INSTANCE=dev uv run --frozen python ../scripts/dev-compare.py OUTDIR NAME PRESET STRIP [key=value ...]

For a new voice or an effect on a strip (`STATE.md`, "Levels between the
engines"): the preset is loaded on the dev SuperCollider engine with the
conductor and the lean off, every fader at -60 but the strip's, its sends
shut and the dials given; the band is started at bar 12 and 26 seconds
are captured. `spacedub-cli render` is asked for the same (by way of
`scripts/cli.sh`, which builds it if it has to). The two are
lined up on the first sound and eighteen seconds of each are compared.
OUTDIR gets NAME_sc.wav and NAME_rs.wav: keep it out of the repo.

It only talks to the dev engine, which has no route to the speakers, and
plays nothing. It needs numpy, which the panel's environment has.
"""
import os, subprocess, sys, time, wave
import importlib.util
import numpy as np
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
spec = importlib.util.spec_from_file_location("devpost", ROOT + "/scripts/dev-post.py")
dp = importlib.util.module_from_spec(spec); spec.loader.exec_module(dp)
if len(sys.argv) < 5:
    sys.exit(__doc__)
S, name, preset, strip = sys.argv[1:5]
sets = dict(kv.split("=") for kv in sys.argv[5:])
STRIPS = "bass growl mid kick snare hat stab skank organ melodica perc sigh siren horn drone room echo spring chamber".split()
base = {"cond_auto": 0, "lean_on": 0, "feel_gap": 1}
for s in STRIPS:
    base[s + ".fader"] = 0 if s == strip else -60
for k in ("send_echo", "send_spring", "send_chamber"):
    base[strip + "." + k] = -60
base.update({k: float(v) for k, v in sets.items()})
SECS = 26
dp.send("/sd/band", "stop")
dp.send("/sd/preset/load", preset)
time.sleep(0.5)
for k, v in base.items():
    dp.send("/sd/p", k, float(v))
time.sleep(7)
sc = f"{S}/{name}_sc.wav"
cap = subprocess.Popen(["uv", "run", "--frozen", "python", "../scripts/dev-capture.py", str(SECS), sc], cwd=ROOT + "/panel", env=dict(os.environ, SPACEDUB_INSTANCE="dev"))
time.sleep(4)
unix = time.time()
dp.send("/sd/dev/goto", 11.99)
dp.send("/sd/band", "play")
cap.wait()
dp.send("/sd/band", "stop")
rs = f"{S}/{name}_rs.wav"
args = [ROOT + "/scripts/cli.sh", "render", "--out", rs, "--seconds", str(SECS - 5), "--unix", str(unix), "--tz", "-21600", "--preset", preset, "--bar", "11.99", "--root", ROOT]
# (The conductor is off unless `cond_auto=1` is among the dials given: then
# both play the script of that moment.)
if float(base["cond_auto"]) < 0.5:
    args.append("--no-conductor")
for k, v in base.items():
    args += ["--set", f"{k}={v}"]
subprocess.run(args, check=True, stdout=subprocess.DEVNULL)

def read(path):
    w = wave.open(path); n = w.getnframes(); ch = w.getnchannels(); sw = w.getsampwidth()
    raw = w.readframes(n)
    if sw == 3:
        a = np.frombuffer(raw, dtype=np.uint8).reshape(-1, 3)
        x = (a[:, 0].astype(np.int32) | (a[:, 1].astype(np.int32) << 8) | (a[:, 2].astype(np.int8).astype(np.int32) << 16)) / 8388608.0
    elif sw == 2:
        x = np.frombuffer(raw, dtype=np.int16) / 32768.0
    else:
        x = np.frombuffer(raw, dtype=np.float32).astype(np.float64)
    return x.reshape(-1, ch)[:, :2]
def cut(x):
    env = np.abs(x).max(axis=1)
    i = int(np.argmax(env > 10 ** (-70 / 20)))
    return x[i:i + 48000 * 18]
BANDS = [(160, 400), (400, 1000), (1000, 2500), (2500, 6000), (6000, 16000), (20, 160)]
def bands(x):
    out = []
    m = x.mean(axis=1); sd = (x[:, 0] - x[:, 1]) / 2
    f = np.fft.rfft(m); fr = np.fft.rfftfreq(len(m), 1 / 48000)
    for lo, hi in BANDS:
        p = (np.abs(f[(fr >= lo) & (fr < hi)]) ** 2).sum() * 2 / len(m) ** 2
        out.append(10 * np.log10(p + 1e-20))
    out.append(20 * np.log10(np.sqrt((m ** 2).mean()) + 1e-10))
    out.append(20 * np.log10(np.sqrt((sd ** 2).mean()) + 1e-10))
    out.append(20 * np.log10(np.abs(x).max() + 1e-10))
    return out
a, b = bands(cut(read(sc))), bands(cut(read(rs)))
labels = [f"{lo}-{hi}" for lo, hi in BANDS] + ["mid rms", "side rms", "peak"]
print(name, preset, strip, sets)
for l, x, y in zip(labels, a, b):
    print(f"  {l:>12}  sc {x:7.1f}  rust {y:7.1f}  {y - x:+.1f}")
