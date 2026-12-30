#!/usr/bin/env python3
"""Do the two engines have the same dials?

    scripts/dev-engine.sh start
    scripts/check-dials.py

Asks the dev engine for its table (`/sd/dev/dials`), takes the browser
engine's from `spacedub-cli dials` (built by `scripts/test.sh`), and
names every dial that one has and the other has not, or whose range,
resting value or kind differ. Both read `config/dials.tsv`, so a
difference is a dial added to one engine and not the other, or one of
the strips' own. `scripts/test.sh dials` checks the same without an
engine, by reading the files.
"""
import os
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LOG = os.environ.get("SPACEDUB_DEV_LOG") or os.path.join(ROOT, "state", "dev.log")
POST = os.path.join(ROOT, "scripts", "dev-post.py")


def main():
    cli = next((p for p in (os.path.join(ROOT, "web/target", d, "spacedub-cli") for d in ("quick", "release")) if os.path.exists(p)), None)
    if cli is None:
        sys.exit("no spacedub-cli: scripts/test.sh dials builds one")
    if subprocess.run(["pgrep", "-f", "main.scd dev"], capture_output=True).returncode != 0:
        sys.exit("the dev engine is not running: scripts/dev-engine.sh start")
    pos = os.path.getsize(LOG)
    data = ""
    for _ in range(20):
        # (Asked again each time: sclang's output comes in blocks, and
        # the next listing pushes the last one out.)
        subprocess.run([POST, "send", "/sd/dev/dials"], check=True)
        time.sleep(0.5)
        with open(LOG, errors="replace") as f:
            data = f.read()[pos:]
        if "DIALS END" in data:
            break
    else:
        sys.exit("the dev engine posted no table; the end of its log:\n" + data[-800:])
    data = data[: data.index("DIALS END")]
    sc = {}
    for line in data.splitlines():
        f = line.split("\t")
        if f[0] == "DIAL" and len(f) == 6:
            sc[f[1]] = f[2:]
    rs = {}
    for line in subprocess.run([cli, "dials"], capture_output=True, text=True, check=True).stdout.splitlines():
        f = line.split("\t")
        rs[f[0]] = f[1:]
    bad = [line for line in data.splitlines() if line.startswith("DIALS:")]
    # Which tape strips there are depends on the files in reference/tape.
    tape = ("tape.", "tdrums.", "tbass.", "tvocals.", "tother.")
    for k in sorted(set(sc) | set(rs)):
        if k.startswith(tape):
            continue
        a, b = sc.get(k), rs.get(k)
        if a is None or b is None:
            bad.append("%s is only in %s" % (k, "SuperCollider" if b is None else "the browser engine"))
        elif any(abs(float(a[i]) - float(b[i])) > 1e-9 for i in range(3)) or a[3] != b[3]:
            bad.append("%s: SuperCollider %s, the browser engine %s" % (k, " ".join(a), " ".join(b)))
    print("\n".join(bad) if bad else "the same %d dials in both engines" % len([k for k in rs if not k.startswith(tape)]))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
