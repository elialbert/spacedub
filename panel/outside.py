"""Everything that comes into the machine from outside the clock: the lean
from Eli's website data, the phone's microphone recordings, and the spoken
headlines. See "Outside inputs" and "Outside sound" in spec.md.

Three rules hold for all of it:

- The machine plays the same with the network down. Every failure here ends
  in "no lean", "no recordings" or "no headlines", never in an error the
  engine can hear.
- Nothing private goes into the repo. Where to fetch from is in
  config/local.yaml, which is ignored; recordings are in an ignored folder;
  spoken lines are files in the runtime directory, which is memory.
- The text of a headline is never logged, and is handed to nothing but the
  speech synthesizer. It was written by strangers.
"""

import asyncio
import colorsys
import datetime
import json
import logging
import math
import os
import random
import re
import sys
import time
from pathlib import Path

import aiohttp

from common import ROOT, instance, load_local

log = logging.getLogger("outside")
local = load_local()
SUFFIX = "" if instance() == "live" else "-" + instance()

REC_DIR = ROOT / ("recordings" + SUFFIX)
REC_PLAY = 16            # (as `setClips` in engine/desk.scd keeps: it said 24, and the play key of the 5th of 20 played the 4th) the newest of them that the engine holds; none is ever deleted for its age
REC_MAX_BYTES = 4_000_000
REC_SECONDS = 12

STATE = ROOT / "state" / f"lean{SUFFIX}.json"
RUNTIME = Path(os.environ.get("XDG_RUNTIME_DIR") or "/tmp") / ("spacedub" + SUFFIX)
NEWS_LINES = 8           # spoken lines held at once
NEWS_EVERY_S = 3600

lean: dict = {}          # what the page shows: numbers only
news_files: list[str] = []
# The same lines in the same order by other speakers ("Other speakers").
news_alt_files: list[str] = []
# Kokoro voices that take turns as the other speaker, unless config/local.yaml
# names its own (`news_voices`).
NEWS_OTHERS = ["af_bella", "am_michael", "bf_emma", "am_fenrir", "af_nicole", "bm_lewis", "af_heart", "am_puck"]


def clamp(x: float, lo: float, hi: float) -> float:
    return max(lo, min(hi, x))


# ---- the lean ---------------------------------------------------------------

def day_number(t: float | None = None) -> int:
    """The engine's day: local, turning over at 4:00."""
    d = datetime.datetime.fromtimestamp(t or time.time()) - datetime.timedelta(hours=4)
    return d.date().toordinal()


def colour_lean(main: str, comp: str) -> tuple[float, float] | None:
    """Two hex colours as (warm, light), each 0 to 1. Orange is warmest and
    its opposite coldest; a grey is neither."""
    out = []
    for hexs in (main, comp):
        if not re.fullmatch(r"[0-9a-fA-F]{6}", str(hexs or "")):
            return None
        r, g, b = (int(hexs[i:i + 2], 16) / 255 for i in (0, 2, 4))
        h, s, v = colorsys.rgb_to_hsv(r, g, b)
        warm = 0.5 + 0.5 * math.cos((h - 30 / 360) * 2 * math.pi) * s
        out.append((warm, 0.299 * r + 0.587 * g + 0.114 * b))
    warm = 0.7 * out[0][0] + 0.3 * out[1][0]
    light = 0.7 * out[0][1] + 0.3 * out[1][1]
    return round(clamp(warm, 0, 1) * 20) / 20, round(clamp(light, 0, 1) * 20) / 20


def series_place(values) -> float | None:
    """Where the latest reading sits in its own last hundred days, 0 to 1.
    A blank is no reading, never a zero."""
    if not isinstance(values, list):
        return None
    nums = [float(v) for v in values if isinstance(v, (int, float)) and not isinstance(v, bool)]
    recent = [v for v in values[-3:] if isinstance(v, (int, float)) and not isinstance(v, bool)]
    if not recent or len(nums) < 10 or max(nums) <= min(nums):
        return None
    return clamp((float(recent[-1]) - min(nums)) / (max(nums) - min(nums)), 0, 1)


def load_state() -> dict:
    try:
        return json.loads(STATE.read_text())
    except (OSError, ValueError):
        return {}


def save_state(st: dict) -> None:
    STATE.parent.mkdir(exist_ok=True)
    STATE.write_text(json.dumps(st))


async def fetch_json(session: aiohttp.ClientSession, url: str):
    try:
        async with session.get(url) as r:
            if r.status != 200:
                return None
            return json.loads(await r.read())
    except Exception:
        return None


def work_out(st: dict, home) -> dict:
    """The lean from today's latched daily data and the hourly object.
    Every part is optional."""
    d = w = t = 0.0
    out: dict = {}
    day = st.get("daily") or {}
    if day.get("day") == day_number():
        if day.get("warm") is not None:
            out["warm"], out["light"] = day["warm"], day["light"]
        # Moved more: more tension. Practised more: wetter. Better rested:
        # more of the band. All three are guesses for Eli's ears to correct.
        for key, name in (("ex", "t"), ("med", "w"), ("f", "d")):
            z = day.get(key)
            if z is not None:
                push = (z - 0.5) * 0.12
                d, w, t = d + push * (name == "d"), w + push * (name == "w"), t + push * (name == "t")
    if isinstance(home, dict):
        try:
            age = time.time() - datetime.datetime.fromisoformat(
                str(home.get("generated_at")).replace("Z", "+00:00")).timestamp()
        except ValueError:
            age = 1e9
        if age < 3 * 3600:
            hours = [h for h in ((home.get("solar") or {}).get("hours") or [])
                     if isinstance(h, (int, float)) and not isinstance(h, bool)]
            if len(hours) >= 2:
                made = max(0.0, hours[-1] - hours[-2])  # the counter is cumulative
                ref = max(0.2, float(st.get("solar_ref") or 0) * 0.98, made)
                st["solar_ref"] = ref
                sun = clamp(made / ref, 0, 1)
                out["sun"] = round(sun, 2)
                # Sun out: more of the band, and drier.
                d += (sun - 0.25) * 0.12
                w -= (sun - 0.25) * 0.10
            quotas = [q for q in (home.get("ai") or {}).values()
                      if isinstance(q, (int, float)) and not isinstance(q, bool)]
            if quotas:
                used = clamp(sum(quotas) / len(quotas) / 100, 0, 1)
                out["used"] = round(used, 2)
                t += (used - 0.3) * 0.10
    q = lambda x: round(clamp(x, -0.2, 0.2) / 0.02) * 0.02
    out.update(density=q(d), wetness=q(w), tension=q(t))
    return out


def send_lean(send) -> None:
    """Tell the engine the lean as it stands."""
    send("lean_density", lean.get("density", 0.0))
    send("lean_wetness", lean.get("wetness", 0.0))
    send("lean_tension", lean.get("tension", 0.0))
    send("lean_warm", lean.get("warm", -1.0) if lean.get("warm") is not None else -1.0)
    send("lean_light", lean.get("light", -1.0) if lean.get("light") is not None else -1.0)


async def lean_loop(send) -> None:
    """Fetch at most hourly; tell the engine every half minute, so that an
    engine that restarts gets the lean back."""
    data_url, home_url = local.get("lean_data_url"), local.get("lean_home_url")
    if not data_url and not home_url:
        log.info("lean: not configured (config/local.yaml)")
        return
    st, home, last = load_state(), None, 0.0
    timeout = aiohttp.ClientTimeout(total=20)
    while True:
        try:
            # Hourly, and soon after 4:00, when yesterday's daily numbers
            # stop counting. A fetch that failed is tried again in five
            # minutes and not in an hour.
            stale = (st.get("daily") or {}).get("day") != day_number()
            if time.time() - last >= (300 if (stale and data_url) else 3600):
                last = time.time()
                async with aiohttp.ClientSession(timeout=timeout) as session:
                    # The daily object changes late in the evening. Take it
                    # once per engine day, so that a day keeps its keys.
                    if data_url and (st.get("daily") or {}).get("day") != day_number():
                        data = await fetch_json(session, data_url)
                        if isinstance(data, dict):
                            col = colour_lean(data.get("main"), data.get("comp1"))
                            series = data.get("data") if isinstance(data.get("data"), dict) else {}
                            st["daily"] = {
                                "day": day_number(),
                                "warm": col[0] if col else None, "light": col[1] if col else None,
                                **{k: series_place(series.get(k)) for k in ("ex", "med", "f")},
                            }
                    home = await fetch_json(session, home_url) if home_url else None
                    if home_url and home is None:
                        last = time.time() - 3300
                new = work_out(st, home)
                save_state(st)
                if new != lean:
                    lean.clear()
                    lean.update(new)
                    log.info("lean: %s", json.dumps(lean, sort_keys=True))
            elif (st.get("daily") or {}).get("day") != day_number() and lean.get("warm") is not None:
                # Past 4:00 with yesterday's keys: let go until the next fetch.
                lean.pop("warm", None)
                lean.pop("light", None)
            send_lean(send)
        except Exception as e:
            log.warning("lean: %s", type(e).__name__)
        await asyncio.sleep(30)


async def finish(proc, coro, timeout: float):
    """Wait for a child process, and kill it if it runs out of time: a
    cancelled wait leaves the child running."""
    try:
        return await asyncio.wait_for(coro, timeout=timeout)
    except BaseException:
        if proc.returncode is None:
            proc.kill()
            await proc.wait()
        raise


# ---- recordings -------------------------------------------------------------

REC_NAME = re.compile(r"rec-\d{8}-\d{6}-[0-9a-f]{4}")


def _rec_files() -> list[Path]:
    """Every recording kept, newest first."""
    if not REC_DIR.is_dir():
        return []
    return sorted((f for f in REC_DIR.glob("rec-*.wav") if REC_NAME.fullmatch(f.stem)), reverse=True)


def recordings() -> list[str]:
    """The recordings in play, newest first. They are kept until Eli
    deletes them (2026-12-29: they used to go after a day); the engine
    holds the newest `REC_PLAY`."""
    return [str(f) for f in _rec_files()[:REC_PLAY]]


def recording_list() -> list[dict]:
    """Every recording kept, newest first, for the page's list: a name to
    delete it by, when it was taken, how long it is, and whether the engine
    holds it."""
    out = []
    for i, f in enumerate(_rec_files()):
        try:
            when = datetime.datetime.strptime(f.stem[4:19], "%Y%m%d-%H%M%S").timestamp()
            secs = max(0.0, (f.stat().st_size - 44) / 96000)
        except (OSError, ValueError):
            continue
        out.append({"id": f.stem, "at": int(when), "secs": round(secs, 1), "play": i < REC_PLAY})
    return out


def forget_recording(name: str) -> bool:
    """Delete one recording, by the name the list gave it."""
    if not REC_NAME.fullmatch(name or ""):
        return False
    f = REC_DIR / f"{name}.wav"
    if not f.is_file():
        return False
    f.unlink(missing_ok=True)
    return True


def forget_recordings() -> int:
    n = 0
    if REC_DIR.is_dir():
        for f in REC_DIR.glob("rec-*.wav"):
            f.unlink(missing_ok=True)
            n += 1
        # An upload left by a panel that was stopped while converting it.
        for f in REC_DIR.glob(".in-*"):
            f.unlink(missing_ok=True)
    return n


async def take_recording(body: bytes) -> str | None:
    """Whatever the phone's recorder made, as a mono 48 kHz file at an even
    level. Returns the new file's path, or None if there was nothing in it."""
    REC_DIR.mkdir(exist_ok=True)
    # Two in the same second must not share a name.
    stamp = datetime.datetime.now().strftime("%Y%m%d-%H%M%S") + "-" + os.urandom(2).hex()
    # (Converted under another name and then given its own: a panel
    # stopped while converting left half a recording on the list.)
    raw, part, out = REC_DIR / f".in-{stamp}", REC_DIR / f".in-{stamp}.wav", REC_DIR / f"rec-{stamp}.wav"
    raw.write_bytes(body)
    try:
        proc = await asyncio.create_subprocess_exec(
            "ffmpeg", "-hide_banner", "-nostdin", "-y", "-loglevel", "error",
            # A playlist for an upload must not make ffmpeg fetch anything.
            "-protocol_whitelist", "file",
            "-i", str(raw), "-t", str(REC_SECONDS), "-vn",
            "-af", "highpass=f=120,loudnorm=I=-18:TP=-3:LRA=11",
            "-ac", "1", "-ar", "48000", "-c:a", "pcm_s16le", "-f", "wav", str(part),
            stdout=asyncio.subprocess.DEVNULL, stderr=asyncio.subprocess.DEVNULL)
        await finish(proc, proc.wait(), 40)
    except asyncio.TimeoutError:
        part.unlink(missing_ok=True)
        return None
    finally:
        raw.unlink(missing_ok=True)
    # Under about half a second is a slip of the thumb.
    if proc.returncode != 0 or not part.exists() or part.stat().st_size < 48000:
        part.unlink(missing_ok=True)
        return None
    os.replace(part, out)
    return str(out)


# ---- spoken headlines -------------------------------------------------------

def headlines(text: str) -> list[str]:
    """Titles of the day's podcast episodes and articles from the library
    tool's listing. A title is the line above a line that begins with an id.
    Books are left out on purpose."""
    out, lines = [], text.splitlines()
    for prev, line in zip(lines, lines[1:]):
        if not re.match(r"\s+(podcast|article):\S+\s*$", line):
            continue
        t = re.sub(r"^\s*(\[[^\]]*\]|\d+(\.\d+)?%)\s*", "", prev)
        t = re.sub(r"\s*[\(\[][^\)\]]*[\)\]]\s*", " ", t)      # asides and dates
        t = re.sub(r"[^\w\s'’,.:;!?&-]", " ", t)
        t = " ".join(t.split()[:16]).strip(" -:;,")
        if len(t) >= 8:
            out.append(t)
    return out


async def speak(lines: list[str]) -> tuple[list[str], list[str]]:
    """Synthesize the lines in a child process, which goes away afterwards
    and takes the model's memory with it. The files, and the same lines by
    other speakers."""
    RUNTIME.mkdir(mode=0o700, exist_ok=True)
    job = {
        "dir": str(RUNTIME), "tag": str(int(time.time())), "lines": lines,
        "kokoro_dir": str(Path(str(local["kokoro_dir"])).expanduser()),
        "voice": str(local.get("news_voice") or "bm_george"),
        "speed": float(local.get("news_speed") or 0.9),
        "others": [str(v) for v in (local.get("news_voices") or NEWS_OTHERS)],
    }
    proc = await asyncio.create_subprocess_exec(
        "nice", "-n", "10", sys.executable, str(Path(__file__).with_name("news_tts.py")),
        stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.DEVNULL)
    out, _ = await finish(proc, proc.communicate(json.dumps(job).encode()), 300)
    if proc.returncode != 0:
        # No model, say. The caller keeps the lines it has.
        raise RuntimeError("the voice failed")
    said = json.loads(out or b"{}") or {}
    files = [str(p) for p in said.get("files", [])]
    alt = [str(p) for p in said.get("alt", [])]
    return files, alt if len(alt) == len(files) else []


async def news_loop(send_files, paused=lambda: False) -> None:
    cmd = local.get("library_cmd")
    if not cmd or not local.get("kokoro_dir"):
        log.info("news: not configured (config/local.yaml)")
        return
    await asyncio.sleep(15)
    while True:
        while paused():  # the engine is off: the voice model is large, leave it be
            await asyncio.sleep(10)
        try:
            proc = await asyncio.create_subprocess_exec(
                *[str(c) for c in cmd], stdout=asyncio.subprocess.PIPE,
                stderr=asyncio.subprocess.DEVNULL)
            out, _ = await finish(proc, proc.communicate(), 90)
            if proc.returncode != 0:
                # The tool failed: keep the lines there are, and try again.
                raise RuntimeError("library tool failed")
            titles = headlines(out.decode(errors="replace"))
            random.shuffle(titles)
            new, alt = await speak(titles[:NEWS_LINES]) if titles else ([], [])
            old = [f for f in RUNTIME.glob("news-*.wav") if str(f) not in new and str(f) not in alt] if RUNTIME.is_dir() else []
            news_files[:] = new
            news_alt_files[:] = alt
            send_files()
            log.info("news: %d lines spoken from %d titles", len(new), len(titles))
            await asyncio.sleep(30)  # the engine has let go of the old ones
            for f in old:
                f.unlink(missing_ok=True)
        except Exception as e:
            log.warning("news: %s", type(e).__name__)
        await asyncio.sleep(NEWS_EVERY_S)
