#!/usr/bin/env python3
"""scripts/set-preset.py NAME "a line for the header" key=value...

Change dials in a preset file that is there (a retrofit, or a technique
turned on in a preset of an earlier batch): the named dials are set or
added, the lines stay sorted, and the line is added to the end of the
header. Nothing else in the file moves.
"""
import sys
from pathlib import Path

D = Path(__file__).resolve().parent.parent / "config/presets"
name, what = sys.argv[1:3]
sets = dict(kv.split("=") for kv in sys.argv[3:])


def check(sets):
    """Every key a dial and every value inside its range, by the engine's
    own table. (A misspelt dial was written, added to the header and
    reported as done.)"""
    import subprocess
    r = subprocess.run([str(D.parent.parent / "scripts/cli.sh"), "dials"], capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit("spacedub-cli did not build, so the dials could not be checked:\n" + r.stderr[-1500:])
    table = {f[0]: (float(f[1]), float(f[2])) for f in (line.split("\t") for line in r.stdout.splitlines()) if len(f) >= 3}
    for k, v in sets.items():
        if k not in table:
            sys.exit(f"{k} is not a dial (config/dials.tsv; scripts/cli.sh dials lists them all)")
        lo, hi = table[k]
        if not lo <= float(v) <= hi:
            sys.exit(f"{k} goes from {lo:g} to {hi:g}, not to {v}")


check(sets)
# (`plain`, `bare`, `biokinetics` and `dubstep` were on this list until
# 2026-12-29, when Eli took them off it: "no reason to keep that sacrosanct".)
if name in ("e1",):
    sys.exit(f"{name} is not to be touched: it is Eli's and the tests' (docs/NEW_GROUND_PLAN.md, section 2)")


def num(x):
    s = f"{round(float(x), 4):.4f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


path = D / f"{name}.yaml"
head, vals = [], {}
for line in path.read_text().splitlines():
    if line.startswith("#"):
        head.append(line)
    elif ":" in line:
        k, v = line.rsplit(":", 1)
        vals[k.strip()] = v.strip()
for k, v in sets.items():
    vals[k] = num(v)
out = head + [f"# {what}"] + [f"{k}: {v}" for k, v in sorted(vals.items())]
path.write_text("\n".join(out) + "\n")
print(name, "now has", ", ".join(f"{k} {vals[k]}" for k in sets))
