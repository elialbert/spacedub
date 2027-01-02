#!/usr/bin/env python3
"""The visualizer's score from the two engines, compared field by field.

    scripts/dev-engine.sh restart        (and no dev panel: this listens on its port)
    scripts/check-viz-score.py           every case below
    scripts/check-viz-score.py 2 3       those cases, counted from 0

Each case (a preset, a moment, dials) is set up on the dev engine as a
parity fixture is (`setup` in scripts/dev-post.py; most with `feel_gap` 1
and `x_between` 0 as scripts/post-fixtures.py has them), the engine is asked
for its score over OSC (`/sd/dev/viz`: `/sd/viz/get`, VISUALIZER_SPEC.md
section 11, with the track's lean on the desk as it is with the band
playing, which a stopped engine has not), and `scripts/cli.sh viz-score` is run for the same case. Everything but
`s` and `rev` is compared: whole numbers and words exactly, other numbers
within 0.002, the seconds of `warp` within 0.0001. Only the places that
differ are printed, never a score. It ends 1 if any case differs.

It only talks to the dev engine, which has no route to the speakers.
"""
import importlib.util
import json
import os
import socket
import struct
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
spec = importlib.util.spec_from_file_location("dev_post", os.path.join(ROOT, "scripts", "dev-post.py"))
dp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(dp)

TZ = -21600
FIX = ["feel_gap=1", "x_between=0"]
BUSY = ["x_lift=1", "x_rit=1", "x_key=1", "x_half_drop=1", "x_plot_twist=1", "x_drop_gap=0.9"]
CASES = [
    ("e1", 1798315200, FIX),
    ("techno", 1798315200, FIX),
    # (The preset's own gaps: five builds, four changes of key, the map of
    # time, holds, and a fakeout.)
    ("techno", 1798315200, ["x_between=0"] + BUSY),
    ("techno", 1798315200, FIX + BUSY),
    # (A flip.)
    ("deep house", 1798322400, FIX + ["x_plot_twist=1", "x_drop_gap=0.9", "x_breakdown=1"]),
    # (Another fakeout, and a key.)
    ("psydub", 1798322400, FIX + ["x_plot_twist=1", "x_drop_gap=0.9", "x_breakdown=1", "x_half_drop=1"]),
    # (The drums as played, `drums`: a break in place of the written
    # drums, at double time and chopped, the boom bap's kick on the bass's
    # notes and its switch-up, the second set's clap, a break in a
    # half-time peak, and a kick by version with beatless lines.)
    ("dubstep", 1798315200, FIX),
    ("ragga jungle", 1798315200, FIX),
    ("hip hop", 1798315200, FIX + ["x_switch=1"]),
    ("grime", 1798315200, FIX),
    ("footwork", 1798322400, FIX + ["x_half_drop=1", "x_break_chop=0.8"]),
    ("dub plate", 1798315200, FIX + ["x_kick_ver=1", "x_beatless=0.4", "x_half_drop=1"]),
    # (A line of the catalog of classic basslines, config/riddims.tsv:
    # Stalag 17, as the score has its key, its chords and its bass. A line
    # added or taken out moves the day: find another moment then.)
    ("dub plate", 1798288206, FIX),
    # (A plot twist that no hand asked for: the track's own lean, the
    # wildcard's, which a stopped engine has not. Three acts, and a flip.)
    ("dub plate", 1798284834, FIX),
    ("dub plate", 1798282260, FIX),
]
PANEL_OSC = 57152  # the dev panel's (config/system.yaml's, and ten)


def osc_read(data):
    """An OSC message's address and arguments, or None for a bundle."""
    def text(at):
        end = data.index(b"\0", at)
        return data[at:end].decode("ascii", "replace"), (end + 4) & ~3
    if data[:1] != b"/":
        return None
    addr, at = text(0)
    tags, at = text(at)
    args = []
    for t in tags[1:]:
        if t == "i":
            args.append(struct.unpack(">i", data[at:at + 4])[0]); at += 4
        elif t == "f":
            args.append(struct.unpack(">f", data[at:at + 4])[0]); at += 4
        elif t == "d":
            args.append(struct.unpack(">d", data[at:at + 8])[0]); at += 8
        elif t == "s":
            s, at = text(at); args.append(s)
        else:
            break
    return addr, args


def sc_score(sock, secs=3.0):
    """Ask the dev engine for its score and put the parts together."""
    sock.settimeout(0.05)
    try:
        while True:
            sock.recv(65536)
    except OSError:
        pass
    dp.send("/sd/dev/viz")
    end, parts, n = time.time() + secs, {}, None
    while time.time() < end:
        try:
            m = osc_read(sock.recv(65536))
        except OSError:
            continue
        if not m:
            continue
        addr, a = m
        if addr == "/sd/viz/start":
            parts, n = {}, a[2]
        elif addr == "/sd/viz/part" and n is not None:
            parts[a[2]] = a[3]
        elif addr == "/sd/viz/end" and n is not None and len(parts) == n:
            return json.loads("".join(parts[i] for i in range(n)))
    raise RuntimeError("the dev engine sent no whole score")


def differ(a, b, path, out):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            if k not in a or k not in b:
                out.append("%s.%s: sc %s, rust %s" % (path, k, json.dumps(a.get(k, "(none)")), json.dumps(b.get(k, "(none)"))))
            else:
                differ(a[k], b[k], path + "." + k, out)
    elif isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            out.append("%s: sc has %d, rust %d" % (path, len(a), len(b)))
            # (What one has and the other has not, where they are short.)
            sa, sb = [json.dumps(x, sort_keys=True) for x in a], [json.dumps(x, sort_keys=True) for x in b]
            for who, mine, other in (("sc", sa, sb), ("rust", sb, sa)):
                for x in mine:
                    if x not in other and len(x) < 160:
                        out.append("%s: only %s has %s" % (path, who, x))
        else:
            for i, (x, y) in enumerate(zip(a, b)):
                differ(x, y, "%s[%d]" % (path, i), out)
    elif isinstance(a, bool) or isinstance(b, bool) or a is None or b is None or isinstance(a, str) or isinstance(b, str):
        if a != b or type(a) is not type(b):
            out.append("%s: sc %s, rust %s" % (path, json.dumps(a), json.dumps(b)))
    else:
        tol = 0 if isinstance(a, int) and isinstance(b, int) else (1e-4 if path.startswith(".warp") else 0.002)
        if abs(a - b) > tol:
            out.append("%s: sc %s, rust %s" % (path, a, b))


def main():
    want = [CASES[int(x)] for x in sys.argv[1:]] or CASES
    if subprocess.run(["pgrep", "-f", "sclang .*engine/main.scd dev$"], capture_output=True).returncode != 0:
        sys.exit("the dev engine is not running: scripts/dev-engine.sh start")
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        sock.bind(("127.0.0.1", PANEL_OSC))
    except OSError:
        sys.exit("port %d is taken: stop the dev panel first" % PANEL_OSC)
    bad = 0
    for preset, unix, sets in want:
        name = "%s at %d %s" % (preset, unix, " ".join(sets))
        dp.setup(preset, unix, sets)
        # (A dump deals the day for the dials as they stand; the score is
        # then asked for until it is that riddim's and has stopped moving.)
        dump, errs = dp.take_dump()
        seed = next(int(line.split()[3]) for line in dump if line.startswith("DUMP riddim seed"))
        sc, was, end = None, None, time.time() + 10
        while time.time() < end:
            sc = sc_score(sock)
            now = {k: v for k, v in sc.items() if k not in ("s", "rev")}
            if sc["seed"] == seed and now == was:
                break
            was = now
            time.sleep(0.6)
        else:
            print("%s: the dev engine's score did not settle on seed %d" % (name, seed))
            bad += 1
            continue
        cmd = [os.path.join(ROOT, "scripts", "cli.sh"), "viz-score", "--preset", preset, "--unix", str(unix), "--tz", str(TZ)]
        for kv in sets:
            cmd += ["--set", kv]
        rust = json.loads(subprocess.run(cmd, capture_output=True, text=True, check=True).stdout)
        out = []
        differ({k: v for k, v in sc.items() if k not in ("s", "rev")}, {k: v for k, v in rust.items() if k not in ("s", "rev", "frame")}, "", out)
        from collections import Counter
        kinds = Counter(g["t"] for g in sc["gestures"])
        drums = sc.get("drums") or {"at": [], "bars": []}
        print("%s: %s (seed %d, %d gestures, %d builds, %d keys, %d warp points, fake %s, flip %d, hold %d, %d kinds of bar, %d with no drums)" % (
            name, "the same" if not out else "%d places differ" % len(out), sc["seed"], len(sc["gestures"]), len(sc["builds"]),
            len(sc["keys"]), len(sc["warp"]), [b["fake"] for b in sc["builds"] if b["fake"]], kinds["flip"], kinds["hold"],
            len(drums["bars"]), sum(1 for i in drums["at"] if not any(drums["bars"][i]))))
        for line in out[:30]:
            print("   " + line)
        if len(out) > 30:
            print("   ... and %d more" % (len(out) - 30))
        bad += 1 if out else 0
    dp.send("/sd/band", "stop")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
