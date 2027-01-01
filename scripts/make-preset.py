#!/usr/bin/env python3
"""scripts/make-preset.py PARENT NAME "what it is" key=value...

A new preset file: the parent's dials with the named ones changed, sorted,
to four places, with a header in the form the others have.
"""
import sys
from pathlib import Path

D = Path(__file__).resolve().parent.parent / "config/presets"
parent, name, what = sys.argv[1:4]
sets = dict(kv.split("=") for kv in sys.argv[4:])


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
if (D / f"{name}.yaml").exists():
    sys.exit(f"{name} is there already: scripts/set-preset.py changes a preset")
if name != name.lower() or len(name) > 24:
    sys.exit("a preset's name is lower case and at most 24 characters")
vals, keep = {}, []
for line in (D / f"{parent}.yaml").read_text().splitlines():
    if line.startswith("#"):
        if line.startswith("# Story"):
            keep.append(line)
        continue
    if ":" in line:
        k, v = line.rsplit(":", 1)
        vals[k.strip()] = float(v)
for k, v in sets.items():
    vals[k] = float(v)


def num(x):
    s = f"{round(x, 4):.4f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


out = ["# A spacedub preset: every dial.", f"# {what}", *keep]
out += [f"{k}: {num(v)}" for k, v in sorted(vals.items())]
(D / f"{name}.yaml").write_text("\n".join(out) + "\n")
print(name, len(out), "lines;", len(sets), "dials changed from", parent)
