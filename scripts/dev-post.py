#!/usr/bin/env python3
"""Post a parity fixture from the private development engine.

The dev engine posts what it would play to its log; this asks it and cuts
the lines out. Start the engine with its output in a file:

    SPACEDUB_INSTANCE=dev scripts/run-engine.sh > /tmp/dev.log 2>&1 &
    export SPACEDUB_DEV_LOG=/tmp/dev.log

    scripts/dev-post.py perf OUT.txt PRESET UNIX BAR BARS [key=value ...]
    scripts/dev-post.py dump OUT.txt PRESET UNIX [key=value ...]
    scripts/dev-post.py send /address [argument ...]

`perf` is a passage as played (`/sd/dev/perf`, tests/fixtures/sc_perf_N),
`dump` the day and everything decided ahead for the riddim at that moment
(`/sd/dev/day` and `/sd/dev/dump`, sc_dump_N). The preset is loaded, the
clock set, the dials set, and seven seconds given for the day to be dealt
again. A fixture with the station on is not covered: do that one by hand
(`STATE.md`, "How to post fixtures again").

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


def setup(preset, unix, sets):
    send("/sd/band", "stop")
    send("/sd/preset/load", preset)
    time.sleep(0.5)
    send("/sd/dev/clock", float(unix) - time.time())
    for kv in sets:
        k, v = kv.split("=")
        send("/sd/p", k, float(v))
    time.sleep(7)


def log_from(pos):
    with open(LOG, errors="replace") as f:
        return f.read()[pos:]


def errors(data):
    return [line for line in data.splitlines() if "ERROR" in line or "not understood" in line]


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode == "send":
        send(sys.argv[2], *[num(x) for x in sys.argv[3:]])
    elif mode == "perf":
        out, preset, unix, bar, bars = sys.argv[2:7]
        setup(preset, unix, sys.argv[7:])
        pos = os.path.getsize(LOG)
        send("/sd/dev/perf", int(bar), int(bars))
        data = ""
        for _ in range(100):
            data = log_from(pos)
            if "PERF end" in data:
                break
            time.sleep(0.3)
        else:
            sys.exit("the engine posted no passage; the end of its log:\n" + data[-1500:])
        lines = [line for line in data.splitlines() if line.startswith("PERF") and line != "PERF end"]
        with open(out, "w") as f:
            f.write("\n".join(lines) + "\n")
        print(out, len(lines), "lines", errors(data)[:3])
    elif mode == "dump":
        out, preset, unix = sys.argv[2:5]
        setup(preset, unix, sys.argv[5:])
        pos = os.path.getsize(LOG)
        send("/sd/dev/day")
        time.sleep(1.5)
        send("/sd/dev/dump")
        time.sleep(3)
        # (sclang's output comes in blocks: a second listing pushes the
        # dump's last lines out, and is cut off below.)
        send("/sd/dev/day")
        time.sleep(1.5)
        data = log_from(pos)
        lines = [line for line in data.splitlines() if line.startswith("DAY") or line.startswith("DUMP")]
        heads = [i for i, line in enumerate(lines) if line.startswith("DAY ") and line.endswith("riddims")]
        if len(heads) > 1:
            lines = lines[: heads[1]]
        with open(out, "w") as f:
            f.write("\n".join(lines) + "\n")
        print(out, len(lines), "lines", errors(data)[:3])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
