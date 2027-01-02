#!/usr/bin/env python3
"""Post one dump or passage from the private development engine.

The dev engine posts what it would play to its log; this asks it and cuts
the lines out. Start the engine with `scripts/dev-engine.sh start` (its
log is state/dev.log; SPACEDUB_DEV_LOG names another).

    scripts/dev-post.py perf OUT.txt PRESET UNIX BAR BARS [key=value ...]
    scripts/dev-post.py dump OUT.txt PRESET UNIX [key=value ...]
    scripts/dev-post.py send /address [argument ...]

`band_hold=1` among the dials presses Hold once they are set. `perf` is a passage as played (`/sd/dev/perf`), `dump` the day and
everything decided ahead for the riddim at that moment (`/sd/dev/day`
and `/sd/dev/dump`). The preset is loaded, the clock set and the dials
set; the engine deals the day for the dials as they stand when it is
asked, and this waits for its last line, not for a count of seconds.

The parity fixtures (tests/fixtures/sc_dump_N, sc_perf_N) are posted by
`scripts/post-fixtures.py`, which reads the cases out of the test and
uses what is here.

It only talks to the dev engine (port 57151), which has no route to the
speakers. Python's standard library is all it needs.
"""
import os
import socket
import struct
import sys
import time

LOG = os.environ.get("SPACEDUB_DEV_LOG") or os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "state", "dev.log")
PORT = 57151
sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)


def osc(addr, *args):
    def s(x):
        b = x.encode() + b"\0"
        return b + b"\0" * ((4 - len(b) % 4) % 4)

    tags, body = ",", b""
    for a in args:
        if isinstance(a, str):
            tags += "s"
            body += s(a)
        elif isinstance(a, int):
            tags += "i"
            body += struct.pack(">i", a)
        else:
            tags += "d"
            body += struct.pack(">d", a)
    return s(addr) + s(tags) + body


def send(addr, *args):
    sock.sendto(osc(addr, *args), ("127.0.0.1", PORT))


def num(x):
    for f in (int, float):
        try:
            return f(x)
        except ValueError:
            pass
    return x


def log_size():
    return os.path.getsize(LOG)


def log_from(pos):
    with open(LOG, errors="replace") as f:
        f.seek(pos)
        return f.read()


def wait_for(pos, marks, what, secs=45):
    """The log from `pos`, once a line of it is one of `marks`."""
    end = time.time() + secs
    while True:
        data = log_from(pos)
        lines = data.splitlines()
        if any(m in lines for m in marks):
            return data
        if time.time() > end:
            raise RuntimeError("the engine did not answer (%s); the end of its log:\n%s" % (what, data[-1200:]))
        time.sleep(0.03)


def clean_name(n):
    return "".join(c for c in n.lower() if c.isalnum() or c in "-_ ")[:24].strip()


def setup(preset, unix, sets, station=None):
    """The band stopped, the preset loaded, the clock at `unix`, the dials
    of `sets` (pairs, or "key=value") set, and the station on between two
    presets where `station` names them. Nothing is waited for but the
    engine's word that the preset is loaded."""
    pos = log_size()
    name = clean_name(preset)
    send("/sd/band", "stop")
    send("/sd/band", "unhold")
    send("/sd/preset/load", preset)
    data = wait_for(pos, ["DESK preset %s loaded" % name, "DESK no preset %s" % name], "loading " + preset)
    if "DESK no preset %s" % name in data.splitlines():
        raise RuntimeError("the engine has no preset called " + preset)
    send("/sd/dev/clock", float(unix) - time.time())
    # (A dev panel gives the dev engine today's lean on the keys.)
    pairs = [("lean_warm", -1.0), ("lean_light", -1.0)] + [kv.split("=") if isinstance(kv, str) else kv for kv in sets]
    # (`band_hold=1` is no dial: Hold is pressed once the dials are set.)
    hold = any(k == "band_hold" and float(v) > 0.5 for k, v in pairs)
    # (Nor is `catalog`: which catalog of classic basslines the engine
    # draws from. 1, the repository's, unless the caller says: 0 none,
    # 2 the tests' own. The last one named counts.)
    send("/sd/dev/catalog", int(float(([v for k, v in pairs if k == "catalog"] or [1])[-1])))
    pairs = [(k, v) for k, v in pairs if k not in ("band_hold", "catalog")]
    for k, v in pairs:
        send("/sd/p", k, float(v))
    if station:
        # The clock goes before the station, or it mixes for the wrong
        # hour. The station takes the dials of the notes for itself, so
        # what the hand set of those is set again after it.
        send("/sd/station/set", 1, station[0], station[1])
        for k, v in pairs:
            send("/sd/p", k, float(v))
        # The mix is taken at the start of the riddim in play, and where
        # that riddim starts depends on the dials the mix has just set
        # (the tempo, the gaps). So what one switching-on leaves depends
        # on the dials of before it: on an engine that came up with the
        # station on, on the hour of the wall clock. Asked for three times
        # more it has settled, whatever was there before. (The test does
        # the same: `dump` in parity.rs.)
        for _ in range(3):
            time.sleep(0.6)
            send("/sd/station/set", 1, station[0], station[1])
            for k, v in pairs:
                send("/sd/p", k, float(v))
        time.sleep(0.6)
    if hold:
        # (Hold keeps the riddim of the day as it is dealt, and the day
        # is dealt again only once the clock has been asked and the dials
        # have then rested a quarter of a second: the first press asks.)
        send("/sd/band", "hold")
        time.sleep(0.4)
        send("/sd/band", "hold")
        time.sleep(0.1)


def errors(data):
    return [line for line in data.splitlines() if "ERROR" in line or "not understood" in line]


def take_dump():
    pos = log_size()
    send("/sd/dev/day")
    send("/sd/dev/dump")
    data = wait_for(pos, ["DUMP end"], "a dump")
    return [line for line in data.splitlines() if line.startswith("DAY") or line.startswith("DUMP")], errors(data)


def take_perf(bar, bars):
    pos = log_size()
    send("/sd/dev/perf", int(bar), int(bars))
    data = wait_for(pos, ["PERF end"], "a passage")
    return [line for line in data.splitlines() if line.startswith("PERF") and line != "PERF end"], errors(data)


def write(out, lines):
    with open(out, "w") as f:
        f.write("\n".join(lines) + "\n")


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    try:
        if mode == "send":
            send(sys.argv[2], *[num(x) for x in sys.argv[3:]])
        elif mode == "perf":
            out, preset, unix, bar, bars = sys.argv[2:7]
            setup(preset, unix, sys.argv[7:])
            lines, errs = take_perf(bar, bars)
            write(out, lines)
            print(out, len(lines), "lines", errs[:3])
        elif mode == "dump":
            out, preset, unix = sys.argv[2:5]
            setup(preset, unix, sys.argv[5:])
            lines, errs = take_dump()
            write(out, lines)
            print(out, len(lines), "lines", errs[:3])
        else:
            sys.exit(__doc__)
    except RuntimeError as e:
        sys.exit(str(e))


if __name__ == "__main__":
    main()
