#!/usr/bin/env python3
"""One note at a time, from both engines, compared.

    cd panel && uv run --frozen python ../scripts/dev-voices.py CASES OUTDIR [--sr RATE] [--only WORD]

CASES is a list of notes (scripts/dev-voices.scd says what a line is).
Each is rendered by SuperCollider with no audio device (`sclang`, offline)
and by the browser engine (`spacedub-cli voices`: build it first, `cd web
&& cargo build --release -p spacedub-cli`), into OUTDIR as NAME_sc.wav and
NAME_rs.wav: keep it out of the repo. For each it prints the peak, the
level, the level of what is on one side only, the level in six bands and
under 160 Hz, for both engines and the difference. A line of CASES that
ends `| like OTHER` is also compared with the case OTHER (in the browser
engine): a newer voice against the one it stands in for.

It plays nothing. It needs numpy, which the panel's environment has.
"""
import os, subprocess, sys, wave
import numpy as np
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if len(sys.argv) < 3:
    sys.exit(__doc__)
cases_path, out = sys.argv[1], sys.argv[2]
sr = sys.argv[sys.argv.index("--sr") + 1] if "--sr" in sys.argv else "48000"
only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
os.makedirs(out, exist_ok=True)
lines = [l for l in open(cases_path).read().splitlines() if "|" in l and not l.startswith("#") and only in l.split("|")[0]]
like = {}
use = out + "/cases.txt"
with open(use, "w") as f:
    for l in lines:
        parts = [x.strip() for x in l.split("|")]
        if parts[-1].startswith("like "):
            like[parts[0]] = parts[-1][5:].strip(); parts = parts[:-1]
        f.write(" | ".join(parts) + "\n")
names = [l.split("|")[0].strip() for l in lines]
subprocess.run([ROOT + "/web/target/release/spacedub-cli", "voices", use, "--out", out, "--sr", sr], check=True)
if "--no-sc" not in sys.argv:
    r = subprocess.run(["sclang", ROOT + "/scripts/dev-voices.scd", use, out, sr], env=dict(os.environ, QT_QPA_PLATFORM="offscreen"),
                       capture_output=True, text=True, timeout=1800)
    if "VOICES done" not in r.stdout:
        sys.exit("sclang did not finish:\n" + r.stdout[-3000:])
    bad = [l for l in r.stdout.splitlines() if "ERROR" in l or "FAILURE" in l or "exception" in l.lower()]
    if bad:
        print("sclang said:\n  " + "\n  ".join(bad[:12]))

def read(path):
    w = wave.open(path); n = w.getnframes(); ch = w.getnchannels(); sw = w.getsampwidth(); raw = w.readframes(n)
    if sw == 3:
        a = np.frombuffer(raw, dtype=np.uint8).reshape(-1, 3)
        x = (a[:, 0].astype(np.int32) | (a[:, 1].astype(np.int32) << 8) | (a[:, 2].astype(np.int8).astype(np.int32) << 16)) / 8388608.0
    else:
        x = np.frombuffer(raw, dtype=np.int16) / 32768.0
    return x.reshape(-1, ch)[:, :2], w.getframerate()
BANDS = [(160, 400), (400, 1000), (1000, 2500), (2500, 6000), (6000, 12000), (12000, 24000), (20, 160)]
def db(p): return 10 * np.log10(p + 1e-20)
def measure(path):
    x, rate = read(path)
    # The note alone: from its first sound to where it is 60 dB under its peak.
    env = np.abs(x).max(axis=1); pk = env.max()
    if pk < 1e-7:
        return None
    on = np.nonzero(env > pk * 0.001)[0]
    x = x[on[0]:on[-1] + 1]
    m = x.mean(axis=1); sd = (x[:, 0] - x[:, 1]) / 2
    f = np.fft.rfft(m); fr = np.fft.rfftfreq(len(m), 1 / rate)
    out = [20 * np.log10(pk), db((x ** 2).mean()), db((sd ** 2).mean()), len(x) / rate]
    for lo, hi in BANDS:
        out.append(db((np.abs(f[(fr >= lo) & (fr < hi)]) ** 2).sum() * 2 / len(m) ** 2))
    return out
LAB = ["peak", "rms", "side", "secs"] + [f"{lo}-{hi}" for lo, hi in BANDS]
res = {}
for n in names:
    res[n] = (measure(f"{out}/{n}_sc.wav") if "--no-sc" not in sys.argv else None, measure(f"{out}/{n}_rs.wav"))
worst = []
for n in names:
    a, b = res[n]
    print(n)
    if b is None or ("--no-sc" not in sys.argv and a is None):
        print("  SILENT:", "sc" if a is None else "", "rust" if b is None else ""); worst.append((99, n, "silent")); continue
    for i, lab in enumerate(LAB):
        if a is None:
            print(f"  {lab:>12}  rust {b[i]:7.1f}")
            continue
        quiet = i >= 4 and max(a[i], b[i]) < max(a[1], b[1]) - 45
        print(f"  {lab:>12}  sc {a[i]:7.2f}  rust {b[i]:7.2f}  {b[i] - a[i]:+6.2f}" + ("  (under the floor)" if quiet else ""))
        if i != 3 and i != 2 and not quiet:
            worst.append((abs(b[i] - a[i]), n, lab))
    if n in like and res.get(like[n], (None, None))[1] is not None:
        o = res[like[n]][1]
        print(f"  against {like[n]} (rust): peak {b[0] - o[0]:+.2f} dB, rms {b[1] - o[1]:+.2f} dB, under 160 Hz {b[10]:.1f} dB (it has {o[10]:.1f})")
worst.sort(reverse=True)
if worst:
    print("the widest between the engines:", ", ".join(f"{n} {lab} {d:.1f}" for d, n, lab in worst[:8]))
