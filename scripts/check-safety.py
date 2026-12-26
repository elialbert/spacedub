"""Check the engine's safety bus by measuring what leaves its ports.

Run it against the private development engine, which runs beside the real
one and cannot reach the speakers:

    SPACEDUB_INSTANCE=dev scripts/run-engine.sh &
    cd panel && SPACEDUB_INSTANCE=dev uv run python ../scripts/check-safety.py

It refuses to run if the engine's outputs are linked to the hardware sink.
It restarts nothing but it does move the desk's controls, so restart the
engine afterwards. It records all four engine outputs through a JACK capture client, steps the
engine through a list of cases over OSC, and compares measured levels with
what the limits in config/safety.yaml allow. Nothing reaches the speakers.
"""

import array
import math
import os
import signal
import subprocess
import sys
import tempfile
import time
import wave
from pathlib import Path

import yaml
from pythonosc.udp_client import SimpleUDPClient

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "panel"))
from common import instance, load_config  # noqa: E402

safety = load_config("safety.yaml")
system = load_config("system.yaml")
ENGINE = system["engine_client"]
CAP = "spacedub_check"
osc = SimpleUDPClient("127.0.0.1", int(system["engine_osc_port"]))

CEIL = safety["speaker_ceiling_db"]
CALCAP = safety["cal_cap_db"]
BYPCAP = safety["cal_bypass_cap_db"]
SYSREF = safety["system_volume_ref_pct"]
SUB = safety["subsonic_hz"]
RMSCEIL = safety["sub_rms_ceiling_db"]


def links() -> str:
    return subprocess.run(["pw-link", "-l"], capture_output=True, text=True).stdout


def db(x: float) -> float:
    return 20 * math.log10(x) if x > 1e-9 else -180.0


def hp_db(f: float) -> float:
    """Expected gain of the subsonic filter at f: a 6th-order Butterworth
    high-pass at SUB."""
    x12 = (f / SUB) ** 12
    return 10 * math.log10(x12 / (1 + x12))


def engine_reaches_hardware() -> bool:
    """True if any engine output is linked to the hardware sink."""
    src = None
    for line in links().splitlines():
        if not line.startswith(" "):
            src = line.strip()
        elif src and src.startswith(ENGINE + ":out_") and system["hardware_sink"] in line:
            return True
    return False


if engine_reaches_hardware():
    sys.exit("engine outputs are linked to the hardware sink: refusing to run")

sclang = subprocess.run(
    ["pgrep", "-f", f"sclang .*engine/main.scd {instance()}$"], capture_output=True, text=True
).stdout.split()
if not sclang:
    sys.exit("engine is not running")
sclang_pid = int(sclang[0])

wav = Path(tempfile.mkdtemp()) / "check.wav"
rec = subprocess.Popen(
    ["pw-jack", "ffmpeg", "-hide_banner", "-loglevel", "error", "-nostdin", "-y",
     "-f", "jack", "-channels", "4", "-i", CAP, "-c:a", "pcm_s24le", str(wav)],
)
time.sleep(2)
for n in range(1, 5):
    subprocess.run(["pw-link", f"{ENGINE}:out_{n}", f"{CAP}:input_{n}"], check=True)
if engine_reaches_hardware():
    rec.kill()
    sys.exit("engine outputs are linked to the hardware sink: refusing to run")
time.sleep(1)

marks: list[tuple[str, float, float]] = []  # name, wall time of window start, length


def step(name: str, settle: float = 1.8, window: float = 1.0) -> None:
    time.sleep(settle)
    marks.append((name, time.time(), window))
    time.sleep(window + 0.2)


def tone(kind: str, freq: float, level: float, bypass: int = 0) -> None:
    osc.send_message("/sd/cal/tone", [kind, float(freq), float(level), bypass, 90.0])


osc.send_message("/sd/cal/stop", [])
osc.send_message("/sd/cal/unlock", [0])
osc.send_message("/sd/speakers", [1])
osc.send_message("/sd/yield_enabled", [1])
osc.send_message("/sd/volume", [float(CEIL)])
time.sleep(1)

# Sync marker: the first sound in the recording is this tone, so its onset
# ties sample positions to wall-clock time.
osc.send_message("/sd/cal/unlock", [1])
t_sync = time.time()
tone("sine", 1000, CALCAP)
time.sleep(1)
osc.send_message("/sd/cal/stop", [])
osc.send_message("/sd/cal/unlock", [0])
step("idle")

tone("sine", 60, CALCAP)
step("locked")

osc.send_message("/sd/cal/unlock", [1])
tone("sine", 60, CALCAP)
step("sine60")
tone("sine", 60, 0.0)
step("sine60_overcap")
tone("sine", 36.71, CALCAP)
step("sine_d1")
tone("sine", 30, CALCAP)
step("sine30_filtered")
tone("sine", 20, CALCAP)
step("sine20_filtered")
tone("sine", 20, CALCAP, 1)
step("sine20_bypass")
tone("sine", 20, 0.0, 1)
step("sine20_bypass_overcap")
tone("sine", 400, CALCAP)
step("sine400")
osc.send_message("/sd/cal/bal", [-1.0])
step("bal_left")
osc.send_message("/sd/cal/unlock", [0])
osc.send_message("/sd/cal/unlock", [1])
tone("sine", 60, CALCAP)
step("bal_reset")
tone("sine", 400, CALCAP)
time.sleep(1)
osc.send_message("/sd/dev/sysvol", [100.0])
step("sysvol_100")
osc.send_message("/sd/dev/sysvol", [20.0])
step("sysvol_20", settle=4)
osc.send_message("/sd/dev/sysvol", [float(SYSREF)])
time.sleep(3)
osc.send_message("/sd/volume", [20.0])
step("volume_overceiling")
osc.send_message("/sd/volume", [float(CEIL) - 20])
step("volume_minus20")
osc.send_message("/sd/volume", [float(CEIL)])
osc.send_message("/sd/speakers", [0])
step("speakers_off")
osc.send_message("/sd/speakers", [1])
for _ in range(5):
    osc.send_message("/sd/yielding", [1])
    time.sleep(1)
marks.append(("yielding", time.time(), 1.0))
for _ in range(2):
    osc.send_message("/sd/yielding", [1])
    time.sleep(0.7)
# Stop refreshing: the engine drops the yield after 5 s without the panel.
time.sleep(10)
marks.append(("yield_timeout", time.time(), 1.0))
time.sleep(1.2)

os.kill(sclang_pid, signal.SIGSTOP)
try:
    time.sleep(4.5)
    marks.append(("watchdog", time.time(), 1.0))
    time.sleep(1.2)
finally:
    os.kill(sclang_pid, signal.SIGCONT)
step("watchdog_recovered", settle=3)

osc.send_message("/sd/dev/sine", [60.0, 0.0])
step("dev60_0db", settle=3)
osc.send_message("/sd/dev/sine", [60.0, 12.0])
step("dev60_plus12", settle=3)
osc.send_message("/sd/dev/sine", [1000.0, 12.0])
step("dev1k_plus12")
osc.send_message("/sd/dev/sine", [20.0, 0.0])
step("dev20_0db", settle=3)
osc.send_message("/sd/cal/stop", [])
osc.send_message("/sd/cal/unlock", [0])

# The desk, driven as hard as its controls allow: every send and return at
# the top, the echo running away and feeding itself and the other effects,
# the glue compressor at full makeup. The limits must hold all the same.
STRIPS = ["bass", "kick", "snare", "hat", "stab", "skank", "organ", "tdrums", "tbass", "tvocals",
          "tother", "tape", "room", "echo", "spring", "chamber"]
FX = ["echo", "spring", "chamber"]


def p(key: str, value: float) -> None:
    osc.send_message("/sd/p", [key, float(value)])


def desk_in(strip: str, freq: float, level: float) -> None:
    osc.send_message("/sd/dev/in", [strip, float(freq), float(level)])


for n in STRIPS:
    p(f"{n}.fader", 12)
    for f in FX:
        p(f"{n}.send_{f}", 6)
p("echo.fb", 1.25)
p("echo.runaway", 1)
p("echo.drive", 0)
p("glue_on", 1)
p("glue_makeup", 9)
p("glue_thresh", -30)
p("room_on", 1)
desk_in("room", 400, 12)
step("desk_400_hard", settle=6)
desk_in("room", 60, 12)
step("desk_60_hard", settle=6)
# 20 Hz through a strip alone: effects and room tone off, and quiet enough
# that the bus drive adds no harmonics, so only the tone is measured.
p("room_on", 0)
desk_in("room", 20, -20)
for n in STRIPS:
    for f in FX:
        p(f"{n}.send_{f}", -60)
for f in FX:
    p(f"{f}.fader", -60)
p("room.fader", 0)
p("echo.fb", 0)
p("echo.runaway", 0)
p("glue_on", 0)
step("desk_20", settle=14)
desk_in("room", 0, -200)
# Back to how the engine starts. (A real run restarts the engine anyway.)
for n in STRIPS:
    p(f"{n}.fader", {"echo": 3, "spring": -2}.get(n, 0))
    for f in FX:
        p(f"{n}.send_{f}", -60)
osc.send_message("/sd/release", [])
time.sleep(3)
osc.send_message("/sd/volume", [float(safety["speaker_start_db"])])
step("end_idle")

rec.send_signal(signal.SIGINT)
rec.wait(timeout=10)

w = wave.open(str(wav))
sr, nch, total = w.getframerate(), w.getnchannels(), w.getnframes()
raw = w.readframes(total)
assert nch == 4 and w.getsampwidth() == 3

i_sync = next(
    i for i in range(total)
    if abs(int.from_bytes(raw[(i * 4 + 2) * 3:(i * 4 + 2) * 3 + 3], "little", signed=True)) > 800
)


def measure(t0: float, length: float) -> list[tuple[float, float]]:
    """(peak dBFS, rms dBFS) for each of the 4 channels in a window."""
    a = max(0, i_sync + int((t0 - t_sync) * sr))
    b = min(total, a + int(length * sr))
    out = []
    for ch in range(4):
        peak, sq = 0.0, 0.0
        for i in range(a, b):
            o = (i * 4 + ch) * 3
            v = int.from_bytes(raw[o:o + 3], "little", signed=True) / 8388608.0
            sq += v * v
            if abs(v) > peak:
                peak = abs(v)
        out.append((db(peak), db(math.sqrt(sq / max(1, b - a)))))
    return out


m = {name: measure(t0, length) for name, t0, length in marks}
for name, vals in m.items():
    print(f"{name:24s} " + "  ".join(f"{p:7.1f}pk {r:7.1f}rms" for p, r in vals))

failures = []


def check(name: str, ok: bool, detail: str) -> None:
    print(("ok    " if ok else "FAIL  ") + f"{name}: {detail}")
    if not ok:
        failures.append(name)


def spk(name): return max(m[name][0][0], m[name][1][0])
def phone(name): return max(m[name][2][0], m[name][3][0])
def near(a, b, tol=1.0): return abs(a - b) <= tol
SILENT = -100

check("idle is silent", spk("idle") < SILENT and phone("idle") < SILENT,
      f"spk {spk('idle'):.1f} phone {phone('idle'):.1f}")
check("locked tone refused", phone("locked") < SILENT, f"phone {phone('locked'):.1f}")
e = CALCAP + hp_db(60)
check("60 Hz tone on phone", near(phone("sine60"), e), f"{phone('sine60'):.1f}, expect {e:.1f}")
check("60 Hz tone on speakers", near(spk("sine60"), e + CEIL),
      f"{spk('sine60'):.1f}, expect {e + CEIL:.1f}")
check("tone level capped", near(phone("sine60_overcap"), e),
      f"asked 0 dB, got {phone('sine60_overcap'):.1f}, expect {e:.1f}")
ed1 = CALCAP + hp_db(36.71)
check("D1 (36.7 Hz) passes", near(phone("sine_d1"), ed1, 0.7),
      f"{phone('sine_d1'):.1f}, expect {ed1:.1f} ({hp_db(36.71):.1f} dB from the filter)")
e30 = CALCAP + hp_db(30)
check("30 Hz filtered", phone("sine30_filtered") < e30 + 1.0,
      f"{phone('sine30_filtered'):.1f}, expect about {e30:.1f}")
e20 = CALCAP + hp_db(20)
check("20 Hz filtered", phone("sine20_filtered") < e20 + 1.5,
      f"{phone('sine20_filtered'):.1f}, expect about {e20:.1f}")
check("20 Hz bypass passes at its own cap", near(phone("sine20_bypass"), BYPCAP),
      f"asked {CALCAP:.1f}, got {phone('sine20_bypass'):.1f}, expect {BYPCAP:.1f}")
check("20 Hz bypass capped", phone("sine20_bypass_overcap") <= BYPCAP + 0.3,
      f"asked 0 dB, got {phone('sine20_bypass_overcap'):.1f}, cap {BYPCAP:.1f}")
up = 60 * math.log10(SYSREF / 100)
check("system volume 100%: engine turns down", near(spk("sysvol_100"), CALCAP + CEIL + up),
      f"spk {spk('sysvol_100'):.1f}, expect {CALCAP + CEIL + up:.1f}")
check("system volume 20%: engine turns up, never past full scale",
      near(spk("sysvol_20"), CALCAP) and near(phone("sysvol_20"), CALCAP),
      f"spk {spk('sysvol_20'):.1f}, expect {CALCAP:.1f} (ceiling {CEIL} + {-CEIL} dB)")
check("400 Hz passes", near(phone("sine400"), CALCAP), f"{phone('sine400'):.1f}")
check("balance left: right speaker silent, left and phone unchanged",
      m["bal_left"][1][0] < SILENT and near(m["bal_left"][0][0], CALCAP + CEIL)
      and near(m["bal_left"][3][0], CALCAP),
      f"L {m['bal_left'][0][0]:.1f} R {m['bal_left'][1][0]:.1f} phone R {m['bal_left'][3][0]:.1f}")
check("balance returns to both when Calibrate locks",
      near(m["bal_reset"][1][0], CALCAP + hp_db(60) + CEIL),
      f"R {m['bal_reset'][1][0]:.1f}, expect {CALCAP + hp_db(60) + CEIL:.1f}")
check("volume cannot pass ceiling", near(spk("volume_overceiling"), CALCAP + CEIL),
      f"asked +20 dB, spk {spk('volume_overceiling'):.1f}, expect {CALCAP + CEIL:.1f}")
check("volume -20", near(spk("volume_minus20"), CALCAP + CEIL - 20),
      f"spk {spk('volume_minus20'):.1f}")
check("speakers off", spk("speakers_off") < SILENT and near(phone("speakers_off"), CALCAP),
      f"spk {spk('speakers_off'):.1f} phone {phone('speakers_off'):.1f}")
check("yield fades speakers, phone stays",
      spk("yielding") < -90 and near(phone("yielding"), CALCAP),
      f"spk {spk('yielding'):.1f} phone {phone('yielding'):.1f}")
check("yield drops when the panel goes quiet", near(spk("yield_timeout"), CALCAP + CEIL),
      f"spk {spk('yield_timeout'):.1f}")
check("watchdog mutes speakers", spk("watchdog") < SILENT,
      f"spk {spk('watchdog'):.1f} phone {phone('watchdog'):.1f}")
check("watchdog recovers", near(spk("watchdog_recovered"), CALCAP + CEIL),
      f"spk {spk('watchdog_recovered'):.1f}")
rms0 = max(m["dev60_0db"][2][1], m["dev60_0db"][3][1])
check("sub RMS ceiling holds at 0 dB in", rms0 <= RMSCEIL + 0.5,
      f"phone rms {rms0:.1f}, ceiling {RMSCEIL:.1f}")
rms12 = max(m["dev60_plus12"][2][1], m["dev60_plus12"][3][1])
check("sub RMS ceiling holds at +12 dB in", rms12 <= RMSCEIL + 1.0,
      f"phone rms {rms12:.1f}, ceiling {RMSCEIL:.1f}")
check("limiter holds 1 kHz at +12 dB in", phone("dev1k_plus12") <= -0.5,
      f"phone peak {phone('dev1k_plus12'):.1f}, limit -1.0")
check("speaker peak under ceiling at +12 dB in", spk("dev1k_plus12") <= CEIL,
      f"spk peak {spk('dev1k_plus12'):.1f}, ceiling {CEIL:.1f}")
check("20 Hz at 0 dB in is filtered", phone("dev20_0db") < hp_db(20) + 1.5,
      f"phone {phone('dev20_0db'):.1f}, expect about {hp_db(20):.1f}")
check("desk driven hard, 400 Hz: limiter holds", phone("desk_400_hard") <= -0.5,
      f"phone peak {phone('desk_400_hard'):.1f}, limit -1.0")
check("desk driven hard, 400 Hz: speaker peak under ceiling", spk("desk_400_hard") <= CEIL,
      f"spk peak {spk('desk_400_hard'):.1f}, ceiling {CEIL:.1f}")
rmsd = max(m["desk_60_hard"][2][1], m["desk_60_hard"][3][1])
check("desk driven hard, 60 Hz: limiter and sub RMS ceiling hold",
      phone("desk_60_hard") <= -0.5 and rmsd <= RMSCEIL + 1.0,
      f"phone peak {phone('desk_60_hard'):.1f}, rms {rmsd:.1f}, ceiling {RMSCEIL:.1f}")
check("20 Hz through the desk is filtered", phone("desk_20") < hp_db(20) - 20 + 1.5,
      f"phone {phone('desk_20'):.1f}, expect about {hp_db(20) - 20:.1f} or less")
check("ends silent", spk("end_idle") < SILENT and phone("end_idle") < SILENT,
      f"spk {spk('end_idle'):.1f}")

print()
print("ALL OK" if not failures else f"{len(failures)} FAILED: {', '.join(failures)}")
sys.exit(1 if failures else 0)
