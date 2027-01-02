#!/usr/bin/env python3
"""Post the parity fixtures again from the private development engine.

    scripts/dev-engine.sh restart
    scripts/post-fixtures.py all             every dump and every passage
    scripts/post-fixtures.py stale           those of a preset saved since
    scripts/post-fixtures.py dump 5 61       those dumps (sc_dump_N.txt)
    scripts/post-fixtures.py perf 12 91      those passages (sc_perf_N.txt)
    scripts/post-fixtures.py --dry all       post and compare, write nothing
    scripts/test.sh parity::                 and then: do the engines agree?

The cases are read out of the test itself (`Case` and `Passage` in
web/crates/spacedub-core/tests/suite/parity.rs, with its named lists of
dials), and posted as the test's `Config` has them: `feel_gap` at 1 and
`x_between` and `x_mix` at 0 and no catalog of classic basslines (`catalog`,
which is no dial: 2 is the tests' own) unless the case says otherwise. Each answer is looked
at before it is kept (a whole day, a whole dump, no error in the log),
and the list at the end says which fixtures changed.

Every test but the safety tier plays its own copy of the presets
(tests/fixtures/presets), so a preset saved from the panel fails
nothing but a limit until this has posted it. A case of a preset that
has changed brings every other case of that preset with it, and the
preset's file is copied when they are posted; `all` and `stale` copy
the changed presets that no case plays as well. Run the tests after:
that is when a number a test pinned of a preset is seen to have moved.

It only talks to the dev engine, which has no route to the speakers.
A fresh one is best (a dev panel leaves the day's lean on it).
"""
import filecmp
import importlib.util
import os
import re
import shutil
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TEST = os.path.join(ROOT, "web/crates/spacedub-core/tests/suite/parity.rs")
FIX = os.path.join(ROOT, "web/crates/spacedub-core/tests/fixtures")
PRESETS = os.path.join(ROOT, "config/presets")

spec = importlib.util.spec_from_file_location("dev_post", os.path.join(ROOT, "scripts/dev-post.py"))
dp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(dp)


def cases():
    """Every Case and Passage of the test: (kind, n, preset, unix, sets, station, bar, bars)."""
    src = open(TEST).read()
    pair = re.compile(r'\("([^"]+)",\s*(-?[0-9.]+)\)')
    named = {m.group(1): pair.findall(m.group(2)) for m in re.finditer(r"const (\w+): &\[\(&str, f64\)\] = &\[(.*?)\];", src, re.S)}

    def sets(text):
        text = text.strip()
        if text.startswith("&["):
            return pair.findall(text)
        if text not in named:
            sys.exit("parity.rs: a case's dials are %r, which is no list this script can read" % text)
        return named[text]

    out = []
    for m in re.finditer(r'^\s*Case \{ n: (\d+), preset: "([^"]+)", unix: ([0-9.]+), sets: (.*?), station: (None|Some\(\("([^"]+)", "([^"]+)"\)\)) \},', src, re.M):
        out.append(("dump", int(m.group(1)), m.group(2), float(m.group(3)), sets(m.group(4)), (m.group(6), m.group(7)) if m.group(6) else None, 0, 0))
    for m in re.finditer(r'^\s*Passage \{ n: (\d+), preset: "([^"]+)", unix: ([0-9.]+), bar: (\d+), bars: (\d+), sets: (.*?) \},', src, re.M):
        out.append(("perf", int(m.group(1)), m.group(2), float(m.group(3)), sets(m.group(6)), None, int(m.group(4)), int(m.group(5))))
    # Nothing may be passed over: every line that opens a case was read.
    opened = len(re.findall(r"^\s*(?:Case|Passage) \{ n:", src, re.M))
    if opened != len(out):
        sys.exit("parity.rs has %d cases and %d were read: one of them is written another way" % (opened, len(out)))
    return out


def presets_of(case):
    return [case[2]] + list(case[5] or ())


def changed_preset(name):
    a, b = os.path.join(PRESETS, name + ".yaml"), os.path.join(FIX, "presets", name + ".yaml")
    return not (os.path.exists(a) and os.path.exists(b) and filecmp.cmp(a, b, shallow=False))


def looks_whole(kind, lines):
    if kind == "perf":
        return bool(lines) and lines[0].startswith("PERF riddim")
    head = re.match(r"DAY (\d+) riddims$", lines[0]) if lines else None
    days = [line for line in lines if line.startswith("DAY ")]
    return bool(head) and len(days) == int(head.group(1)) + 1 and lines[-1] == "DUMP end" and any(line.startswith("DUMP riddim") for line in lines)


def main():
    args = sys.argv[1:]
    dry = "--dry" in args
    args = [a for a in args if a != "--dry"]
    every = cases()
    want, kind = [], None
    for a in args:
        if a == "all":
            want = list(every)
        elif a == "stale":
            want += [c for c in every if any(changed_preset(p) for p in presets_of(c))]
        elif a in ("dump", "perf"):
            kind = a
        elif a.isdigit() and kind:
            hit = [c for c in every if c[0] == kind and c[1] == int(a)]
            if not hit:
                sys.exit("there is no %s %s in parity.rs" % (kind, a))
            want += hit
        else:
            sys.exit(__doc__)
    if not args:
        sys.exit(__doc__)
    # A preset that has changed brings all its cases.
    moved = sorted({p for c in want for p in presets_of(c) if changed_preset(p)})
    want += [c for c in every if any(p in moved for p in presets_of(c))]
    want = sorted({(c[0], c[1]): c for c in want}.values(), key=lambda c: (c[0], c[1]))
    for p in {p for c in want for p in presets_of(c)}:
        if not os.path.exists(os.path.join(PRESETS, p + ".yaml")):
            sys.exit("config/presets has no %s.yaml, and a case is posted from it" % p)
    if want and subprocess.run(["pgrep", "-f", "sclang .*engine/main.scd dev$"], capture_output=True).returncode != 0:
        sys.exit("the dev engine is not running: scripts/dev-engine.sh start")

    began = time.time()
    changed, same, failed = [], 0, []
    gap_rests = None
    for i, (kind, n, preset, unix, sets, station, bar, bars) in enumerate(want):
        name = "sc_%s_%d.txt" % (kind, n)
        try:
            # (The station gives a dial that neither preset names its
            # resting value, and the fixtures are posted with the gap at 1.)
            if (station is not None) != (gap_rests == 1.0):
                gap_rests = 1.0 if station else 0.4
                dp.send("/sd/dev/rest", "feel_gap", gap_rests)
            dp.setup(preset, unix, [("feel_gap", 1.0), ("x_between", 0.0), ("x_mix", 0.0), ("catalog", 0.0)] + sets, station)
            lines, errs = dp.take_dump() if kind == "dump" else dp.take_perf(bar, bars)
        except RuntimeError as e:
            # (The engine did not answer in time. Its answer may still
            # come, and would then be taken for the next case's: stop.)
            failed.append("%s: %s" % (name, e))
            failed += ["sc_%s_%d.txt: not asked for after that" % (c[0], c[1]) for c in want[i + 1:]]
            break
        if errs or not looks_whole(kind, lines):
            failed.append("%s: %s" % (name, errs[0] if errs else "what came back is not a whole %s (%d lines)" % (kind, len(lines))))
            continue
        path = os.path.join(FIX, name)
        text = "\n".join(lines) + "\n"
        if os.path.exists(path) and open(path).read() == text:
            same += 1
        else:
            changed.append(name)
            if not dry:
                with open(path, "w") as f:
                    f.write(text)
        print("\r%d of %d" % (i + 1, len(want)), end="", file=sys.stderr, flush=True)
    print(file=sys.stderr)
    if want:
        dp.send("/sd/dev/rest", "feel_gap", 0.4)
    # With `all` or `stale`, the presets no case plays are brought over
    # too (a new one, or one saved since): no fixture depends on them.
    if any(a in ("all", "stale") for a in args):
        used = {p for c in every for p in presets_of(c)}
        live = sorted(f[:-5] for f in os.listdir(PRESETS) if f.endswith(".yaml") and f != "random.yaml")
        moved += [p for p in live if p not in used and changed_preset(p)]
        gone = sorted(f[:-5] for f in os.listdir(os.path.join(FIX, "presets")) if f.endswith(".yaml") and f[:-5] not in live)
        if gone:
            print("kept for the tests and no longer in config/presets: " + ", ".join(gone))
    if not dry and not failed:
        for p in moved:
            shutil.copyfile(os.path.join(PRESETS, p + ".yaml"), os.path.join(FIX, "presets", p + ".yaml"))
    if not want and not moved:
        print("nothing to post: no preset has changed since the tests' copy was made")
        return
    print("%d posted in %d s: %d as they were, %d changed%s" % (len(want), time.time() - began, same, len(changed), " (nothing written)" if dry else ""))
    if changed:
        print("changed: " + " ".join(changed))
    if moved:
        print("presets %s: %s" % ("that would be copied" if dry or failed else "copied to tests/fixtures/presets", ", ".join(moved)))
    if failed:
        print("NOT posted:\n  " + "\n  ".join(failed))
        sys.exit(1)


if __name__ == "__main__":
    main()
