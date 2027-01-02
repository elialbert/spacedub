#!/usr/bin/env python3
"""The A/B queue: questions for Eli's ear, each with two to four short
clips of the same moment that differ in what is being asked about.

    scripts/ab.py add FILE.json     render and queue the questions in FILE
                                    ("-" reads them from standard input)
    scripts/ab.py try FILE.json     render them and print what was measured,
                                    without queueing: is there a difference
                                    to hear in this passage at all?
    scripts/ab.py list [--all]      the queue (with --all, the answered too)
    scripts/ab.py answers [N]       the last N answers, each with its question
    scripts/ab.py wait              block until he has answered, print what
                                    is new and mark it seen
    scripts/ab.py reply ID TEXT     a line back to him under his answer
    scripts/ab.py retire ID...      take questions out of the queue
    scripts/ab.py render ID...      make a question's clips again

The page is the panel's `/ab` (panel/ab.py, panel/static/ab.html), so it
is on the tailnet and nowhere else, and a question added here shows on
it within a few seconds: nothing is pushed or published. The clips are
rendered offline by the Rust engine (`spacedub-cli render`: no audio
device, seven times real time) into renders/ab/, which git ignores. The
questions (ab/questions.jsonl) and his answers (ab/answers.jsonl) are
kept in the repo; what they add up to is written in ab/THESES.md.

A question, in FILE.json (one object or a list of them):

    {"genre": "Dancehall",              a heading of the page's filter
     "axis": "gated room",              what is being varied, in a word or two
     "prompt": "Which snare ...?",      the question
     "note": "Listen to ...",           optional: what to listen for
     "thesis": "T3",                    optional: the thesis in ab/THESES.md
     "preset": "dancehall",             the preset every clip starts from
     "unix": 1798315200, "tz": -21600,  the moment (which riddim is dealt)
     "bar": 16, "bars": 4,              where in the riddim, and how long
     "lead": 2,                         bars played before the clip starts,
                                        so the echo and the rooms are full
     "conductor": false,                the dubbing hands and the story
     "visit": ["horn"],                 visitors asked in
     "visit_bars": 12,                  optional: how many bars they stay
     "mic": true,                       optional: play the recordings
     "set": {"x_saved": 0},             dials moved in every clip
     "match": true,                     clips brought to the same loudness
                                        (false where level is the question)
     "choices": "pick",                 "pick", "dial", or a list of answers
     "variants": [{"label": "Gated room 18%", "set": {"x_gated": 0.18}},
                  {"label": "Gated room 40%", "set": {"x_gated": 0.4}}]}

How one track leaves and the next comes in: "track": 3 in place of a
moment inside "unix"'s day is the day's fourth track wherever the dials
put its start (the mix between tracks and the gap move every start, so
two variants at one "unix" are not of one track), and "end_bar": 10 in
place of "bar" starts the clip ten bars before the track's last bar
line. "bars" are then bars at that track's tempo.

A variant's "ramp": {"x_squelch": [0.35, 1]} moves a dial through the
clip, from the first value to the second and back, to ask what a dial
moving inside a track would be like. A variant may also give "preset", "unix", "bar", "conductor" or "visit"
of its own. "seconds" in place of "bars" is a length in seconds.
"""

import concurrent.futures
import contextlib
import datetime
import fcntl
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
QUESTIONS = ROOT / "ab" / "questions.jsonl"
ANSWERS = ROOT / "ab" / "answers.jsonl"
CLIPS = ROOT / "renders" / "ab"
SEEN = ROOT / "state" / "ab-seen"
CLI = ROOT / "web" / "target" / "quick" / "spacedub-cli"
LETTERS = "abcd"
# A clip this far under the first one's level away from it is the same clip.
SAME_DB = -45.0
CHOICES = {
    "pick": ["{letters}", "No difference I can hear", "Neither is right"],
    "dial": ["{letters}", "Between them", "Further than A", "Further than {last}",
             "No difference I can hear", "Neither is right"],
}
FF = ["ffmpeg", "-hide_banner", "-nostdin", "-y", "-loglevel", "error"]


def read_lines(path: Path) -> list[dict]:
    try:
        return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    except OSError:
        return []


@contextlib.contextmanager
def locked():
    """One writer of the queue at a time. `add`, `retire`, `reply` and
    `render` each read the whole file and write it back: two of them at
    once (an `add` of twenty questions takes minutes) lost whichever
    wrote first, and two `add`s gave two questions one id."""
    QUESTIONS.parent.mkdir(exist_ok=True)
    with open(QUESTIONS.parent / ".lock", "w") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        yield


def write_questions(qs: list[dict]) -> None:
    QUESTIONS.parent.mkdir(exist_ok=True)
    tmp = QUESTIONS.with_suffix(f".{os.getpid()}.tmp")
    tmp.write_text("".join(json.dumps(q, sort_keys=True) + "\n" for q in qs))
    os.replace(tmp, QUESTIONS)


def build() -> None:
    """The renderer, built if anything it is made of has changed."""
    r = subprocess.run([str(ROOT / "scripts" / "cli.sh"), "dials"], capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit("spacedub-cli did not build:\n" + r.stderr[-2000:])


def moment(q: dict, v: dict) -> list[str]:
    """The arguments that say which music a variant is: shared by `dump`
    (for the tempo) and `render`."""
    get = lambda k, d=None: v.get(k, q.get(k, d))
    args = ["--unix", str(get("unix", 1798315200)), "--tz", str(get("tz", -21600)),
            "--preset", str(get("preset", "e1"))]
    for k, val in {**q.get("set", {}), **v.get("set", {})}.items():
        args += ["--set", f"{k}={val}"]
    # "track": K is the K-th track of the day of "unix", whenever the
    # dials have it start: see "end_bar".
    if get("track") is not None:
        args += ["--track", str(int(get("track")))]
    return args


def render_variant(q: dict, i: int) -> dict:
    v = q["variants"][i]
    get = lambda k, d=None: v.get(k, q.get(k, d))
    args = moment(q, v)
    dump = subprocess.run([str(CLI), "dump", *args], capture_output=True, text=True)
    m = re.search(r"^DUMP riddim .*? bpm ([\d.]+) bars (\d+)", dump.stdout, re.M)
    if dump.returncode != 0 or not m:
        raise RuntimeError(f"{q['id']} {LETTERS[i]}: {dump.stderr.strip() or 'no riddim in the dump'}")
    bpm, riddim_bars = float(m.group(1)), int(m.group(2))
    bar_s = 240.0 / bpm
    end_bar = get("end_bar")
    lead_bars = float(get("lead", 2)) if end_bar is not None else min(float(get("lead", 2)), float(get("bar", 16)))
    lead = lead_bars * bar_s
    # (By the bars where the question has them: `render` below writes the
    # first clip's seconds into every question, and a question made again
    # took those for its length, whatever the tempo had become and
    # whichever variant it was.)
    if get("bars") is not None:
        seconds = float(get("bars")) * bar_s
    else:
        seconds = float(get("seconds", 0)) or 4 * bar_s
    raw = CLIPS / f"{q['id']}-{LETTERS[i]}.raw.wav"
    cmd = [str(CLI), "render", "--out", str(raw), "--seconds", f"{lead + seconds:.4f}", *args]
    cmd += (["--bar-end", str(float(end_bar) + lead_bars)] if end_bar is not None
            else ["--bar", str(float(get("bar", 16)) - lead_bars)])
    # A dial that moves through the clip, there and back: {"x_squelch": [0.35, 1]}.
    for k, (lo, hi) in (v.get("ramp") or {}).items():
        cmd += ["--ramp", f"{k}={lo}:{hi}"]
    if v.get("ramp"):
        cmd += ["--ramp-after", f"{lead:.4f}"]
    if not get("conductor", False):
        cmd.append("--no-conductor")
    for name in get("visit", []) or []:
        cmd += ["--visit", name]
    # "visit_bars": N keeps them that many bars (their own four otherwise).
    if get("visit_bars", 0):
        cmd += ["--visit-bars", str(int(get("visit_bars", 0)))]
    # "mic": true plays the microphone recordings (recordings/, never in the
    # repo; the clips are not either): for the voice as an instrument.
    if get("mic", False):
        cmd += ["--mic", str(ROOT / "recordings")]
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0 or not raw.exists():
        raise RuntimeError(f"{q['id']} {LETTERS[i]}: {r.stderr.strip()[-400:]}")
    # The levels of the clip itself, without the bars played before it.
    bands = subprocess.run([str(CLI), "bands", str(raw), "--skip", f"{lead:.4f}"],
                           capture_output=True, text=True).stdout
    levels = {k.strip(): float(x) for k, x in re.findall(r"^\s+([\d.k-]+ k?Hz)\s+(-?[\d.]+|-inf) dB", bands, re.M)
              if x != "-inf"}
    pk = re.search(r"peak (-?[\d.]+) dBFS", bands)
    loud = subprocess.run(["ffmpeg", "-hide_banner", "-nostdin", "-ss", f"{lead:.4f}", "-i", str(raw),
                           "-af", "ebur128", "-f", "null", "-"], capture_output=True, text=True).stderr
    lufs = re.findall(r"I:\s+(-?[\d.]+) LUFS", loud)
    return {"raw": raw, "lead": lead, "seconds": seconds, "bpm": bpm, "riddim_bars": riddim_bars,
            "levels": levels, "peak": float(pk.group(1)) if pk else None,
            "lufs": float(lufs[-1]) if lufs else None}


def render(q: dict) -> None:
    """A question's clips, into renders/ab/, and what was measured of
    them into the question."""
    CLIPS.mkdir(parents=True, exist_ok=True)
    n = len(q["variants"])
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        out = list(pool.map(lambda i: render_variant(q, i), range(n)))
    # How far each clip is from the first, sample by sample (dB under the
    # first clip's own level): a dial that does nothing in this passage
    # gives two clips that are the same, and a question about nothing.
    for v, o in zip(q["variants"][1:], out[1:]):
        d = subprocess.run([str(CLI), "diff", str(out[0]["raw"]), str(o["raw"])], capture_output=True, text=True).stdout
        a = re.search(r"the first file: rms (-?[\d.]+)", d)
        b = re.search(r"rms L (-?[\d.]+) R (-?[\d.]+)", d)
        v["differs_db"] = round(max(float(b.group(1)), float(b.group(2))) - float(a.group(1)), 1) if a and b else None
    # (And each of the others from each other: two places of a dial that
    # has nothing more to give are one clip under two letters.)
    for v in q["variants"]:
        v.pop("same_as", None)
    for j in range(2, n):
        for i in range(1, j):
            d = subprocess.run([str(CLI), "diff", str(out[i]["raw"]), str(out[j]["raw"])], capture_output=True, text=True).stdout
            a = re.search(r"the first file: rms (-?[\d.]+)", d)
            b = re.search(r"rms L (-?[\d.]+) R (-?[\d.]+)", d)
            if a and b and max(float(b.group(1)), float(b.group(2))) - float(a.group(1)) < SAME_DB:
                q["variants"][j]["same_as"] = LETTERS[i].upper()
    louds = [o["lufs"] for o in out if o["lufs"] is not None and o["lufs"] > -60]
    floor = min(louds) if q.get("match", True) and len(louds) == n else None
    for i, (v, o) in enumerate(zip(q["variants"], out)):
        # Matched downwards only: a clip is never made louder than it was
        # rendered, so the engine's limiter is the ceiling of every clip.
        gain = min(0.0, floor - o["lufs"]) if floor is not None else 0.0
        name = f"{q['id']}-{LETTERS[i]}.flac"
        end = max(0.0, o["seconds"] - 0.012)
        subprocess.run(FF + ["-ss", f"{o['lead']:.4f}", "-i", str(o["raw"]), "-af",
                             f"volume={gain:.2f}dB,afade=t=in:d=0.008,afade=t=out:st={end:.4f}:d=0.012",
                             "-c:a", "flac", "-sample_fmt", "s16", str(CLIPS / name)], check=True)
        o["raw"].unlink()
        v.update(clip=name, lufs=o["lufs"], gain_db=round(gain, 2), peak=o["peak"], levels=o["levels"])
    q.update(bpm=out[0]["bpm"], seconds=round(out[0]["seconds"], 3), rendered=int(time.time()))


def choices_of(q: dict) -> list[str]:
    spec = q.get("choices", "pick")
    if isinstance(spec, list):
        return spec
    letters = [LETTERS[i].upper() for i in range(len(q["variants"]))]
    out = []
    for c in CHOICES[spec]:
        if c == "{letters}":
            out += letters
        else:
            out.append(c.replace("{last}", letters[-1]))
    return out


def describe(q: dict) -> str:
    lines = [f"{q['id']}  [{q.get('genre', '')} / {q.get('axis', '')}]  {q['prompt']}"]
    base = q["variants"][0]
    for i, v in enumerate(q["variants"]):
        diff = ""
        if i and v.get("levels") and base.get("levels"):
            diff = "   vs A: " + ", ".join(
                f"{k} {v['levels'][k] - base['levels'][k]:+.1f}" for k in v["levels"] if k in base["levels"])
        same = ""
        if i and v.get("differs_db") is not None:
            same = f"   differs by {v['differs_db']} dB" + ("  <-- THE SAME AS A" if v["differs_db"] < SAME_DB else "")
        if v.get("same_as"):
            same += f"  <-- THE SAME AS {v['same_as']}"
        lines.append(f"    {LETTERS[i].upper()}  {v['label']}   {v.get('lufs')} LUFS, "
                     f"gain {v.get('gain_db')} dB, peak {v.get('peak')}{same}{diff}")
    return "\n".join(lines)


def cmd_add(path: str, keep: bool = True) -> None:
    text = sys.stdin.read() if path == "-" else Path(path).read_text()
    new = json.loads(text)
    new = new if isinstance(new, list) else [new]
    # Everything that can be seen to be wrong is, before anything is
    # rendered: a file that stopped at its sixth question had queued five,
    # and run again queued them twice.
    for q in new:
        if not isinstance(q, dict) or not q.get("prompt") or not 2 <= len(q.get("variants", [])) <= 4:
            sys.exit(f"a question needs a prompt and two to four variants: {json.dumps(q)[:200]}")
        if any(not isinstance(v, dict) or not v.get("label") for v in q["variants"]):
            sys.exit(f"every variant needs a label: {q['prompt']}")
        spec = q.get("choices", "pick")
        if not isinstance(spec, list) and spec not in CHOICES:
            sys.exit(f"choices is a list, or one of {', '.join(CHOICES)}: {q['prompt']}")
        for v in q["variants"]:
            for k, r in (v.get("ramp") or {}).items():
                if not (isinstance(r, list) and len(r) == 2):
                    sys.exit(f"a ramp is a pair, {{\"{k}\": [from, to]}}: {q['prompt']}")
            # (A question copied out of the queue brings what was measured
            # of it, and whether it was retired.)
            for k in ("clip", "differs_db", "same_as", "lufs", "gain_db", "peak", "levels"):
                v.pop(k, None)
        for k in ("retired", "reply", "rendered", "answer", "id", "added"):
            q.pop(k, None)
    build()
    missed = 0
    with locked() if keep else contextlib.nullcontext():
        qs = read_lines(QUESTIONS)
        n = max([int(q["id"][1:]) for q in qs] or [0])
        for q in new:
            n += 1
            q["id"] = f"q{n:03d}"
            q["added"] = datetime.datetime.now().astimezone().isoformat(timespec="seconds")
            q["choices"] = choices_of(q)
            q.setdefault("match", True)
            if not keep:
                # (Its own name: two tries at once rendered into one file.)
                q["id"] = f"try{os.getpid()}"
            try:
                render(q)
            except Exception as e:
                n -= 1
                missed += 1
                print(f"NOT ADDED: {q['prompt']}\n    {type(e).__name__}: {e}", file=sys.stderr)
                continue
            # (A clip that could not be compared is not known to differ.)
            same = [v["label"] for v in q["variants"][1:]
                    if v.get("differs_db") is None or v["differs_db"] < SAME_DB or v.get("same_as")]
            if not keep or (same and not q.get("allow_same")):
                n -= 1
                for v in q["variants"]:
                    (CLIPS / v["clip"]).unlink(missing_ok=True)
                if keep:
                    missed += 1
                print(describe(q) + ("" if not keep else f"\n    NOT ADDED: the same as another, or not compared: {', '.join(same)}"), flush=True)
                continue
            # Written question by question: each shows on the page as it is made.
            qs.append(q)
            write_questions(qs)
            print(describe(q), flush=True)
    if missed:
        sys.exit(f"{missed} of {len(new)} not added")


def last_answers() -> dict[str, dict]:
    out: dict[str, dict] = {}
    for a in read_lines(ANSWERS):
        out[a.get("id", "")] = a
    return out


def cmd_list(everything: bool) -> None:
    done = last_answers()
    for q in read_lines(QUESTIONS):
        a = done.get(q["id"])
        state = "retired" if q.get("retired") else "later" if a and a.get("later") else "answered" if a else "waiting"
        if everything or state in ("waiting", "later"):
            print(f"{q['id']}  {state:8}  [{q.get('genre', '')} / {q.get('axis', '')}]  {q['prompt']}")


def show_answer(a: dict, qs: dict[str, dict]) -> str:
    q = qs.get(a.get("id", ""))
    head = f"{a.get('time', '')}  on {a.get('listening', '?')}"
    if not q:
        return f"NOTE  {head}\n    {a.get('text', '')}"
    lines = [f"{q['id']}  {head}  [{q.get('genre', '')} / {q.get('axis', '')}] preset {q.get('preset', 'e1')}",
             f"    Q: {q['prompt']}"]
    for i, v in enumerate(q["variants"]):
        heard = (a.get("heard") or {}).get(LETTERS[i])
        lines.append(f"    {LETTERS[i].upper()}: {v['label']}  {json.dumps({**q.get('set', {}), **v.get('set', {})})}"
                     + (f"  (heard {heard:.0f} s)" if heard is not None else ""))
    lines.append("    -> LATER" if a.get("later") else f"    -> {a.get('choice') or '(no choice)'}")
    if a.get("text"):
        lines.append(f"    \"{a['text']}\"")
    return "\n".join(lines)


def cmd_answers(n: int) -> None:
    qs = {q["id"]: q for q in read_lines(QUESTIONS)}
    for a in read_lines(ANSWERS)[-n:]:
        print(show_answer(a, qs))


def cmd_wait(quiet: float, most: int, longest: float) -> None:
    """Until there are answers not yet seen: then, so that a run of quick
    answers comes back as one, until he has been quiet for `quiet` seconds,
    or `most` have come, or `longest` seconds have gone since the first."""
    try:
        seen = int(SEEN.read_text())
    except (OSError, ValueError):
        seen = 0
    first = None
    while True:
        answers = read_lines(ANSWERS)
        fresh = [a for a in answers[seen:] if not a.get("later")]
        if fresh:
            first = first or time.time()
            try:
                idle = time.time() - ANSWERS.stat().st_mtime
            except OSError:
                idle = 0
            if idle >= quiet or len(fresh) >= most or time.time() - first >= longest:
                break
        time.sleep(1)
    qs = {q["id"]: q for q in read_lines(QUESTIONS)}
    for a in fresh:
        print(show_answer(a, qs))
    SEEN.parent.mkdir(exist_ok=True)
    SEEN.write_text(str(len(answers)))
    done = last_answers()
    left = sum(1 for q in qs.values() if not q.get("retired") and (q["id"] not in done or done[q["id"]].get("later")))
    print(f"\n{left} waiting in the queue")


def edit(ids: list[str], change) -> None:
    with locked():
        qs = read_lines(QUESTIONS)
        known = {q["id"] for q in qs}
        for i in ids:
            if i not in known:
                sys.exit(f"no question {i}")
        for q in qs:
            if q["id"] in ids:
                change(q)
        write_questions(qs)


def main() -> None:
    a = sys.argv[1:]
    if not a:
        sys.exit(__doc__)
    if a[0] in ("add", "try") and len(a) == 2:
        cmd_add(a[1], a[0] == "add")
    elif a[0] == "list":
        cmd_list("--all" in a)
    elif a[0] == "answers":
        cmd_answers(int(a[1]) if len(a) > 1 else 10)
    elif a[0] == "wait":
        opt = lambda k, d: float(a[a.index(k) + 1]) if k in a else d
        cmd_wait(opt("--quiet", 40), int(opt("--most", 6)), opt("--longest", 240))
    elif a[0] == "reply" and len(a) >= 3:
        edit([a[1]], lambda q: q.update(reply=" ".join(a[2:])))
    elif a[0] == "retire" and len(a) >= 2:
        edit(a[1:], lambda q: q.update(retired=True))
    elif a[0] == "render" and len(a) >= 2:
        build()

        def again(q: dict) -> None:
            render(q)
            print(describe(q))
        edit(a[1:], again)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
