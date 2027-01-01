"""Panel: the web page, the WebSocket-to-OSC bridge, and the Yield watcher.

Binds to the Tailscale address, and to localhost so that `tailscale serve`
can put HTTPS in front of it (scripts/serve-https.sh). Nothing listens on
the LAN. Talks to the engine over OSC on
localhost. Safety limits live in the engine; this process cannot raise them.
"""

import asyncio
import datetime
import json
import logging
import os
import re
import subprocess
import time
import wave
from pathlib import Path
from urllib.parse import urlsplit

import aiohttp
import yaml
from aiohttp import WSMsgType, web
from pythonosc.dispatcher import Dispatcher
from pythonosc.osc_server import AsyncIOOSCUDPServer
from pythonosc.udp_client import SimpleUDPClient

import ab
import outside
from common import ROOT, instance, load_config, load_local, tailscale_ip

log = logging.getLogger("panel")
STATIC = Path(__file__).resolve().parent / "static"
CAL_PATH = ROOT / "config" / "calibration.yaml"
CAL_KEYS = [
    "calibrated_on", "lowest_usable_hz", "port_tuning_hz", "subsonic_hz_chosen",
    "problem_hz", "mid_bleed", "system_volume_pct", "preamp_gain", "preamp_bass",
    "preamp_treble", "sub_dial", "amp_filter", "baseline", "film_check", "notes",
]
CAL_HEADER = """\
# Calibration results. Written by the panel's Calibrate tab; commit it after
# a calibration session. Empty values mean "not measured yet".
#
# The engine reads lowest_usable_hz when it starts: no bass note goes below
# it. Nothing reads port_tuning_hz. The subsonic filter is set by hand in
# config/safety.yaml.
"""

system = load_config("system.yaml")
engine = SimpleUDPClient("127.0.0.1", int(system["engine_osc_port"]))
sockets: set[web.WebSocketResponse] = set()

engine_state: dict = {}
desk: dict = {}    # parameter name -> value
spec: dict = {}    # parameter name -> [lo, hi]
kinds: dict = {}   # parameter name -> 1 (writes the riddim) or 2 (moves the timetable)
strips: list = []  # strip names, in desk order
tape = {"files": 0, "playing": 0, "pos": 0.0, "dur": 0.0}
band: dict = {}    # what the band is playing: see on_band
cond: dict = {}    # what the conductor is doing: see on_cond
now_doing: dict = {}    # what the bar in play is doing, in the engine's words: see on_now
riddim: dict = {}  # the full record of the riddim in play
# The visualizer (VISUALIZER_SPEC.md, section 11): the engine's clock as it
# last came, the score last put together whole, the scores on their way in
# parts, and the one question to the engine that everybody asking waits on.
viz_clock: dict = {}
viz_seen = 0.0
viz_score: dict = {}
viz_parts: dict = {}
viz_came = asyncio.Event()
viz_asking: asyncio.Future | None = None
VIZ_MAX_PARTS, VIZ_MAX_BYTES, VIZ_WAIT = 64, 192 * 1024, 1.5
MARKS = ROOT / "marks" / "marks.jsonl"
engine_seen = 0.0
watch = {"others": [], "yielding": False, "system_volume": None, "system_muted": None}


# ---- engine -> page --------------------------------------------------------

PRESET_DIR = ROOT / "config" / "presets"
preset = {"name": "", "dirty": False}


def preset_name(raw: object) -> str:
    """A preset's name as the engine will have it: it becomes a file name."""
    return re.sub(r"[^a-z0-9 _-]", "", str(raw or "").lower())[:24].strip()


def preset_list() -> list[str]:
    return sorted(p.stem for p in PRESET_DIR.glob("*.yaml"))


def on_preset(_addr: str, *args) -> None:
    new = {"name": str(args[0]), "dirty": bool(args[1])} if len(args) >= 2 else dict(preset)
    if new != preset or preset_list() != on_preset.listed:
        preset.update(new)
        on_preset.listed = preset_list()
        if sockets:
            asyncio.ensure_future(broadcast({"t": "preset", "preset": preset, "presets": on_preset.listed}))


on_preset.listed = []


def on_changes(_addr: str, *args) -> None:
    """What a save would change in the loaded preset: name, how many, then
    (dial, now, saved) for each. Asked for by a page with the list open."""
    if len(args) < 2:
        return
    rest = args[2:]
    rows = [[str(rest[i]), float(rest[i + 1]), float(rest[i + 2])] for i in range(0, len(rest) - 2, 3)]
    asyncio.ensure_future(broadcast({"t": "changes", "preset": str(args[0]), "total": int(args[1]), "changes": rows}))

# The station: two presets mixed by the clock (engine/desk.scd).
station = {"on": False, "day": "", "night": "", "mix": 0.0, "period": 86400}


def station_period(v) -> int:
    """How long one turn of the station takes, in seconds: a day unless it
    is one of the shorter ones the panel offers."""
    try:
        p = int(float(v))
    except (TypeError, ValueError):
        return 86400
    return p if p in (1200, 3600, 7200, 14400, 28800) else 86400


def on_station(_addr: str, *args) -> None:
    if len(args) < 4:
        return
    new = {"on": bool(args[0]), "day": str(args[1]), "night": str(args[2]), "mix": round(float(args[3]), 3),
           "period": int(args[4]) if len(args) > 4 else 86400}
    if new != station:
        station.update(new)
        if sockets:
            asyncio.ensure_future(broadcast({"t": "station", "station": station}))


# ---- power -----------------------------------------------------------------
# The engine works as hard idle as playing, so the page can stop it and the
# stream for real. This process stays: it is what serves the button. While
# OFF_FLAG exists the two units refuse to start (ConditionPathExists in
# scripts/systemd), so off is still off after a reboot.

OFF_FLAG = ROOT / "state" / "off"
POWER_UNITS = ["spacedub-engine.service", "spacedub-stream.service"]
CAN_POWER = instance() == "live"  # a dev panel must not touch the real units
power = {"busy": "", "error": ""}
power_task: asyncio.Task | None = None
peak = 0.0  # the louder of the speakers and the stream, from the last meter


def is_off() -> bool:
    return CAN_POWER and OFF_FLAG.exists()


async def systemctl(*args: str) -> None:
    proc = await asyncio.create_subprocess_exec(
        "systemctl", "--user", *args,
        stdout=asyncio.subprocess.DEVNULL, stderr=asyncio.subprocess.PIPE)
    _, err = await outside.finish(proc, proc.communicate(), 100)
    if proc.returncode != 0:
        raise RuntimeError(err.decode(errors="replace").strip()[:200] or "systemctl failed")


async def quiet_down() -> None:
    """Take the sound down first: a server killed in mid-note is a click
    into the sub. Waits for the tails, and for the engine to write down the
    dials, which it does within three seconds of a move."""
    engine.send_message("/sd/release", [])
    engine.send_message("/sd/cal/stop", [])
    engine.send_message("/sd/show", ["stop"])
    start = time.monotonic()
    await asyncio.sleep(3.5)
    while peak > 0.001 and time.monotonic() - start < 12:
        await asyncio.sleep(0.2)


async def set_power(on: bool) -> None:
    global peak
    power.update(busy="starting" if on else "stopping", error="")
    await broadcast(snapshot())
    try:
        if on:
            OFF_FLAG.unlink(missing_ok=True)
            await systemctl("reset-failed", *POWER_UNITS)
            await systemctl("start", *POWER_UNITS)
            for _ in range(120):  # until the engine is heard from
                if time.monotonic() - engine_seen < 2:
                    break
                await asyncio.sleep(0.5)
            else:
                raise RuntimeError("the engine started but has not answered in a minute")
        else:
            if time.monotonic() - engine_seen < 3:
                await quiet_down()
            ask_kitchen(on=False)  # or it would wait for the engine for ever
            OFF_FLAG.parent.mkdir(exist_ok=True)
            OFF_FLAG.touch()
            await systemctl("stop", *POWER_UNITS)
            # What it was playing is no longer so.
            band.clear()
            cond.clear()
            tape.update(files=0, playing=0, pos=0.0, dur=0.0)
            peak = 0.0
        log.info("power %s", "on" if on else "off")
    except Exception as e:
        power["error"] = str(e) or type(e).__name__
        log.warning("power: %s", power["error"])
    finally:
        power["busy"] = ""
        await broadcast(snapshot())


def ask_power(on: bool) -> None:
    global power_task
    if CAN_POWER and not power["busy"]:
        power["busy"] = "starting" if on else "stopping"  # one press at a time
        power_task = asyncio.ensure_future(set_power(on))


async def show_with_power(start: bool) -> None:
    """Start and Stop are the power button too (Eli, 2026-12-30): Start
    turns the engine on if it is off and plays once the sequencer has
    said what it has; Stop takes the show down and then the engine."""
    if not start:
        await set_power(False)  # quiet_down() stops the show and waits for the tails
        return
    # (Start pressed while the engine was up but had not yet named its
    # band came here without set_power, which is what clears `busy`: the
    # page said STARTING for good and Stop and the power button did
    # nothing until the panel was restarted.)
    try:
        if time.monotonic() - engine_seen >= 3:
            await set_power(True)
            if power["error"]:
                return
            power["busy"] = "starting"  # still: the band has not been named
        for _ in range(120):  # the band's name comes when the sequencer is up
            if band:
                break
            await asyncio.sleep(0.25)
        engine.send_message("/sd/show", ["start"])
    finally:
        power["busy"] = ""
        await broadcast(snapshot())


def ask_show(op: str) -> None:
    global power_task
    alive = time.monotonic() - engine_seen < 3
    if not CAN_POWER:
        engine.send_message("/sd/show", [op])
    elif power["busy"]:
        return
    elif op == "start" and alive and band:
        engine.send_message("/sd/show", [op])
    else:
        if alive and op == "stop":
            engine.send_message("/sd/show", [op])  # heard at once; the engine goes off after the tails
        power["busy"] = "starting" if op == "start" else "stopping"
        power_task = asyncio.ensure_future(show_with_power(op == "start"))


# ---- the kitchen -----------------------------------------------------------
# Another computer plays the phone stream through its own speakers. The
# command that switches it is kitchen_cmd in config/local.yaml; it takes
# on, off, status or "vol N" and answers "<on|waiting|off> <volume>".
# Waiting is switched on with no sound arriving.

KITCHEN_CMD = [str(a) for a in load_local().get("kitchen_cmd") or []] if instance() == "live" else []
kitchen = {"state": "", "vol": 60, "busy": "", "error": ""}  # state "": not known
kitchen_todo: dict = {}  # the newest wish of each kind: "on" (a bool), "vol"
kitchen_wake = asyncio.Event()


def ask_kitchen(**wish) -> None:
    if KITCHEN_CMD:
        kitchen_todo.update(wish)
        if "on" in wish:
            kitchen["busy"] = "starting" if wish["on"] else "stopping"
        kitchen_wake.set()


async def kitchen_run(*args: str) -> None:
    proc = await asyncio.create_subprocess_exec(
        *KITCHEN_CMD, *args, stdin=asyncio.subprocess.DEVNULL,
        stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
    out, err = await outside.finish(proc, proc.communicate(), 20)
    words = out.decode(errors="replace").split()
    if proc.returncode != 0 or len(words) != 2 or words[0] not in ("on", "waiting", "off"):
        # What it said may hold an address: the log is no place for it.
        log.warning("kitchen %s: failed (%s)", args[0], proc.returncode)
        raise RuntimeError("the kitchen computer did not answer" if proc.returncode == 255
                           else err.decode(errors="replace").strip()[-200:] or "no answer")
    kitchen.update(state=words[0], vol=int(words[1]))


async def kitchen_loop() -> None:
    """One command at a time, the newest wish winning. With nothing asked,
    looks how it is every half minute while a page is open."""
    if not KITCHEN_CMD:
        return
    while True:
        before = dict(kitchen)
        try:
            if "on" in kitchen_todo:
                on = kitchen_todo.pop("on")
                kitchen["error"] = ""
                await broadcast(snapshot())
                await kitchen_run("on" if on else "off")
            elif "vol" in kitchen_todo:
                await kitchen_run("vol", str(kitchen_todo.pop("vol")))
            elif sockets:
                await kitchen_run("status")
                kitchen["error"] = ""
        except Exception as e:
            # Unknown, not off: it may well be playing.
            kitchen.update(state="", error=str(e) or type(e).__name__)
        if "on" not in kitchen_todo:
            kitchen["busy"] = ""
        if kitchen != before or before["busy"]:
            await broadcast(snapshot())
        if not kitchen_todo:
            kitchen_wake.clear()
            try:
                await asyncio.wait_for(kitchen_wake.wait(), 5 if kitchen["state"] == "waiting" else 30)
            except asyncio.TimeoutError:
                pass


def snapshot() -> dict:
    return {
        "t": "state",
        "power": {"can": CAN_POWER, "off": is_off(), **power},
        "kitchen": {"can": bool(KITCHEN_CMD), **kitchen},
        "preset": preset,
        "presets": preset_list(),
        "station": station,
        "engine": engine_state,
        "engine_alive": time.monotonic() - engine_seen < 3,
        "others": watch["others"],
        "yielding": watch["yielding"],
        "system_volume": watch["system_volume"],
        "system_muted": watch["system_muted"],
        "stream_port": int(system["stream_port"]),
        "desk": desk,
        "spec": spec,
        "kinds": kinds,
        "strips": strips,
        "tape": tape,
        "band": band,
        "now": now_doing.get("now", ""),
        "cond": cond,
        "viz_clock": viz_clock or None,
        "outside": {
            "mic": len(mic_files), "mic_list": outside.recording_list(),
            "news": len(outside.news_files), "lean": outside.lean,
        },
    }


async def broadcast(msg: dict) -> None:
    data = json.dumps(msg)
    for ws in list(sockets):
        try:
            await ws.send_str(data)
        except Exception:
            sockets.discard(ws)


def on_state(_addr: str, *args) -> None:
    global engine_seen
    new = dict(zip(args[0::2], args[1::2]))
    changed = new != engine_state or time.monotonic() - engine_seen >= 3
    engine_state.clear()
    engine_state.update(new)
    engine_seen = time.monotonic()
    if changed:
        asyncio.ensure_future(broadcast(snapshot()))


def on_meter(_addr: str, *args) -> None:
    global peak
    peak = max(map(float, args[:2]), default=0.0)
    if sockets:
        asyncio.ensure_future(broadcast({"t": "meter", "v": [round(float(a), 5) for a in args]}))


def on_desk(_addr: str, *args) -> None:
    """Parameter values. Only what changed goes on to the page."""
    changed = {}
    for k, v in zip(args[0::2], args[1::2]):
        v = round(float(v), 4)
        if desk.get(k) != v:
            desk[k] = changed[k] = v
    if changed and sockets:
        asyncio.ensure_future(broadcast({"t": "desk", "p": changed}))


def on_kinds(_addr: str, *args) -> None:
    """Which dials write the riddim and which move the timetable: a count
    of the first, their names, then the names of the second."""
    try:
        n = int(args[0])
    except (IndexError, TypeError, ValueError):
        return
    names = [str(a) for a in args[1:]]
    new = {**{k: 1 for k in names[:n]}, **{k: 2 for k in names[n:]}}
    if new != kinds:
        kinds.clear()
        kinds.update(new)
        if sockets:
            asyncio.ensure_future(broadcast(snapshot()))


spec_pending = False


def on_spec(_addr: str, *args) -> None:
    """The spec comes in several packets: one snapshot for all of them."""
    global spec_pending
    new = {k: [float(lo), float(hi)] for k, lo, hi in zip(args[0::3], args[1::3], args[2::3])}
    if any(spec.get(k) != v for k, v in new.items()):
        spec.update(new)
        if not spec_pending:
            spec_pending = True

            def later() -> None:
                global spec_pending
                spec_pending = False
                asyncio.ensure_future(broadcast(snapshot()))
            asyncio.get_running_loop().call_later(0.2, later)


def on_strips(_addr: str, *args) -> None:
    if list(args) != strips:
        strips[:] = [str(a) for a in args]
        # A different set of strips means a different set of parameters.
        desk.clear()
        spec.clear()
        asyncio.ensure_future(broadcast(snapshot()))


def on_tape(_addr: str, *args) -> None:
    new = {"files": int(args[0]), "playing": int(args[1]),
           "pos": round(float(args[2]), 1), "dur": round(float(args[3]), 1)}
    if new != tape:
        tape.update(new)
        if sockets:
            asyncio.ensure_future(broadcast({"t": "tape", "tape": tape}))


def on_band(_addr: str, *args) -> None:
    keys = ("playing", "bar", "bars", "bpm", "key", "skeleton", "name", "seed", "held", "offset")
    new = dict(zip(keys, args))
    if new != band:
        band.clear()
        band.update(new)
        if sockets:
            asyncio.ensure_future(broadcast({"t": "band", "band": band}))


def on_now(_addr: str, *args) -> None:
    """What the bar in play is doing, in the engine's words."""
    text = str(args[0]) if args else ""
    if text != now_doing.get("now"):
        now_doing["now"] = text
        if sockets:
            asyncio.ensure_future(broadcast({"t": "now", "now": text}))


def on_cond(_addr: str, *args) -> None:
    keys = ("auto", "overrides", "density", "wetness", "tension", "version", "gestures", "hands", "lean", "track")
    new = {k: (round(v, 2) if isinstance(v, float) else v) for k, v in zip(keys, args)}
    if new != cond:
        cond.clear()
        cond.update(new)
        if sockets:
            asyncio.ensure_future(broadcast({"t": "cond", "cond": cond}))


def on_riddim(_addr: str, *args) -> None:
    try:
        riddim.clear()
        riddim.update(json.loads(args[0]))
    except (ValueError, IndexError) as e:
        log.warning("riddim record: %s", e)


def on_viz_clock(_addr: str, *args) -> None:
    """Where the engine is in the riddim, as heard: session, revision,
    playing, seconds. It goes to the pages every time it comes (the
    seconds are new each time)."""
    global viz_seen
    try:
        new = {"s": int(args[0]), "rev": int(args[1]), "playing": int(args[2]), "rel": round(float(args[3]), 3)}
    except (ValueError, TypeError, IndexError):
        return
    viz_clock.clear()
    viz_clock.update(new)
    viz_seen = time.monotonic()
    # (A score of another session or revision is of no more use.)
    if viz_score and (viz_score.get("s"), viz_score.get("rev")) != (new["s"], new["rev"]):
        viz_score.clear()
    if sockets:
        asyncio.ensure_future(broadcast({"t": "viz_clock", **new}))


def on_viz_start(_addr: str, *args) -> None:
    """A score is coming in parts. One at a time for a session and a
    revision, and no more than two in all."""
    try:
        key, n = (int(args[0]), int(args[1])), int(args[2])
    except (ValueError, TypeError, IndexError):
        return
    viz_parts.pop(key, None)
    if not 1 <= n <= VIZ_MAX_PARTS:
        return
    while len(viz_parts) >= 2:
        viz_parts.pop(next(iter(viz_parts)))
    viz_parts[key] = {"n": n, "got": {}, "bytes": 0}


def on_viz_part(_addr: str, *args) -> None:
    """One part, in whatever order; the same one twice is one."""
    try:
        key, i, text = (int(args[0]), int(args[1])), int(args[2]), args[3]
    except (ValueError, TypeError, IndexError):
        return
    a = viz_parts.get(key)
    if a is None or not isinstance(text, str) or not 0 <= i < a["n"] or i in a["got"]:
        return
    a["bytes"] += len(text.encode("utf-8", "replace"))
    if a["bytes"] > VIZ_MAX_BYTES:
        viz_parts.pop(key, None)
        return
    a["got"][i] = text


def on_viz_end(_addr: str, *args) -> None:
    """The last of it. Kept only if every part came, it reads as JSON and
    says of itself what the parts said: anything else is dropped, and the
    score before it stays."""
    try:
        key = (int(args[0]), int(args[1]))
    except (ValueError, TypeError, IndexError):
        return
    a = viz_parts.pop(key, None)
    if a is None or len(a["got"]) != a["n"]:
        return
    try:
        new = json.loads("".join(a["got"][i] for i in range(a["n"])))
        if not isinstance(new, dict) or (new.get("s"), new.get("rev")) != key:
            raise ValueError("not this score")
    except ValueError as e:
        log.warning("viz score: %s", type(e).__name__)
        return
    viz_score.clear()
    viz_score.update(new)
    viz_came.set()


def viz_current() -> dict | None:
    """The score, where it is the one the clock is on."""
    if viz_score and viz_clock and (viz_score.get("s"), viz_score.get("rev")) == (viz_clock["s"], viz_clock["rev"]):
        return viz_score
    return None


async def viz_ask() -> None:
    """Ask the engine for its score and wait for the one the clock is on,
    a second and a half at most. (The engine sends its clock first.)"""
    end = time.monotonic() + VIZ_WAIT
    viz_came.clear()
    engine.send_message("/sd/viz/get", [])
    while viz_current() is None and (left := end - time.monotonic()) > 0:
        try:
            await asyncio.wait_for(viz_came.wait(), left)
        except asyncio.TimeoutError:
            break
        viz_came.clear()


async def get_viz_score(_request: web.Request) -> web.Response:
    """The score for the visualizer: the copy here where it is the clock's,
    and otherwise the engine is asked, once for everybody asking at the
    same moment. `{"score": null}` where there is none to be had."""
    global viz_asking
    # (An engine that has not been heard from for a while is not asked:
    # every page would wait out the second and a half.)
    if viz_current() is None and time.monotonic() - max(engine_seen, viz_seen) < 3:
        if viz_asking is None or viz_asking.done():
            viz_asking = asyncio.ensure_future(viz_ask())
        await asyncio.shield(viz_asking)
    return web.json_response({"score": viz_current()}, headers={"Cache-Control": "no-store"})


def static_under(folder: str, rel: str, suffixes: tuple[str, ...] | None = None) -> Path:
    """A file of the page's under one folder of `static`, or a 404:
    nothing outside that folder by any spelling, and nothing that is not
    there (the visualizer's files may not be)."""
    base = (STATIC / folder).resolve()
    try:
        path = (base / rel).resolve()
    except (OSError, ValueError):
        raise web.HTTPNotFound()
    if base not in path.parents or not path.is_file() or (suffixes and path.suffix not in suffixes):
        raise web.HTTPNotFound()
    return path


async def get_viz_js(_request: web.Request) -> web.Response:
    path = STATIC / "viz.js"
    if not path.is_file():
        raise web.HTTPNotFound()
    return web.FileResponse(path, headers={"Cache-Control": "no-cache"})


async def get_viz_file(request: web.Request) -> web.Response:
    return web.FileResponse(static_under("viz", request.match_info["path"], (".js",)), headers={"Cache-Control": "no-cache"})


async def get_vendor_file(request: web.Request) -> web.Response:
    return web.FileResponse(static_under("vendor", request.match_info["name"]), headers={"Cache-Control": "max-age=86400"})


def git_commit() -> str:
    try:
        head = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                              capture_output=True, text=True, timeout=5).stdout.strip()
        dirty = subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain", "--untracked-files=no"],
                               capture_output=True, text=True, timeout=5).stdout.strip()
        return head + ("+changes" if dirty else "")
    except Exception:
        return "unknown"


last_mark = ["", 0]


async def save_mark(msg: dict) -> str:
    """One line in marks/marks.jsonl with everything needed to find the
    moment again, and a request to the engine for the last 30 seconds."""
    now = datetime.datetime.now().astimezone()
    mark_id = now.strftime("%Y%m%d-%H%M%S")
    # Two marks in one second must not share a clip.
    if mark_id == last_mark[0]:
        last_mark[1] += 1
        mark_id += f"-{last_mark[1] + 1}"
    else:
        last_mark[:] = [mark_id, 0]
    engine.send_message("/sd/mark", [mark_id])
    tags = [str(t)[:40] for t in (msg.get("tags") or [])][:10]
    record = {
        "id": mark_id,
        "time": now.isoformat(timespec="seconds"),
        "unix": round(time.time(), 2),
        "commit": "",
        "tags": tags,
        "note": str(msg.get("note") or "")[:2000],
        "clip": f"renders/mark-{mark_id}.wav",
        "band": dict(band),
        "conductor": dict(cond),
        "tape": dict(tape),
        "engine": dict(engine_state),
        "desk": dict(desk),
        "riddim": dict(riddim),
    }
    # The settings above are of this moment. git is asked off the loop.
    record["commit"] = await asyncio.get_running_loop().run_in_executor(None, git_commit)
    MARKS.parent.mkdir(exist_ok=True)
    with open(MARKS, "a") as f:
        f.write(json.dumps(record, sort_keys=True) + "\n")
    log.info("mark %s %s", mark_id, tags)
    return mark_id


def unroll(path: str, pos: int) -> None:
    """The engine saves its ring buffer as it lies. Rewrite the file so that
    it runs from oldest to newest and ends at the mark."""
    time.sleep(0.3)  # the engine says when the file is whole; this is margin
    with wave.open(path) as w:
        params, n = w.getparams(), w.getnframes()
        data = w.readframes(n)
    width = params.sampwidth * params.nchannels
    cut = (pos % max(1, n)) * width
    tmp = path + ".part"
    with wave.open(tmp, "w") as w:
        w.setparams(params)
        w.writeframes(data[cut:] + data[:cut])
    os.replace(tmp, path)


def on_marked(_addr: str, *args) -> None:
    mark_id, path, pos = str(args[0]), str(args[1]), int(args[2])
    loop = asyncio.get_running_loop()
    fut = loop.run_in_executor(None, unroll, path, pos)
    fut.add_done_callback(lambda f: log.warning("mark clip: %s", f.exception()) if f.exception() else None)
    asyncio.ensure_future(broadcast({"t": "marked", "id": mark_id}))


def on_saved(_addr: str, *_args) -> None:
    log.info("desk tuning saved to config/desk.yaml")
    asyncio.ensure_future(broadcast({"t": "saved"}))


# ---- page -> engine --------------------------------------------------------

def num(msg: dict, key: str, default: float = 0.0) -> float:
    try:
        return float(msg.get(key, default))
    except (TypeError, ValueError):
        return default


MOMENTS = (".mute", ".pre", "runaway", "_on", "_auto", "_hand") + tuple(
    f".throw_{f}" for f in ("echo", "spring", "chamber"))


def handle_cmd(msg: dict) -> None:
    cmd = msg.get("cmd")
    # Sliders would flood the log. Buttons on the desk are logged.
    quiet = cmd in ("cal_set", "cal_bal", "hello", "kitchen_vol", "preset_changes") or (
        cmd == "p" and not str(msg.get("k", "")).endswith(MOMENTS))
    if not quiet:
        log.info("command %s", json.dumps(msg))
    if cmd == "power":
        ask_power(bool(msg.get("on")))
    elif cmd == "speakers":
        engine.send_message("/sd/speakers", [1 if msg.get("on") else 0])
    elif cmd == "kitchen":
        ask_kitchen(on=bool(msg.get("on")))
    elif cmd == "kitchen_vol":
        ask_kitchen(vol=round(max(0, min(100, num(msg, "v", 60)))))
    elif cmd == "yield_enabled":
        engine.send_message("/sd/yield_enabled", [1 if msg.get("on") else 0])
    elif cmd == "unlock":
        engine.send_message("/sd/cal/unlock", [1 if msg.get("on") else 0])
    elif cmd == "tone":
        kind = msg.get("type")
        if kind in ("sine", "sweep_down", "sweep_up", "pink"):
            engine.send_message("/sd/cal/tone", [
                kind, num(msg, "freq", 50), num(msg, "db", -90),
                1 if msg.get("bypass") else 0, num(msg, "dur", 90),
            ])
    elif cmd == "cal_set":
        if msg.get("key") in ("freq", "db", "run"):
            engine.send_message("/sd/cal/set", [msg["key"], num(msg, "value")])
    elif cmd == "cal_bal":
        engine.send_message("/sd/cal/bal", [num(msg, "value")])
    elif cmd == "cal_stop":
        engine.send_message("/sd/cal/stop", [])
    elif cmd == "hello":
        engine.send_message("/sd/hello", [])
    elif cmd == "p":
        if str(msg.get("k")) in spec:
            engine.send_message("/sd/p", [str(msg["k"]), num(msg, "v")])
    elif cmd == "tape":
        if msg.get("op") in ("play", "stop", "seek"):
            engine.send_message("/sd/tape", [msg["op"], num(msg, "pos")])
    elif cmd == "band":
        if msg.get("op") in ("play", "stop", "skip", "hold", "unhold", "broadcast"):
            engine.send_message("/sd/band", [msg["op"]])
    elif cmd == "show":
        if msg.get("op") in ("start", "stop"):
            ask_show(msg["op"])
    elif cmd == "mic_play":
        # One by name (a key in the page's list), or one the engine picks.
        stems = [Path(f).stem for f in mic_files]
        if msg.get("id") in stems:
            engine.send_message("/sd/mic/play", [0, (stems.index(msg["id"]) + 0.5) / len(stems)])
        else:
            engine.send_message("/sd/mic/play", [0])
    elif cmd == "news_play":
        engine.send_message("/sd/news/play", [])
    elif cmd == "giveback":
        engine.send_message("/sd/cond/giveback", [])
    elif cmd == "mark":
        asyncio.ensure_future(save_mark(msg))
    elif cmd == "strike":
        engine.send_message("/sd/strike", [])
    elif cmd == "release":
        engine.send_message("/sd/release", [])
    elif cmd == "desk_save":
        engine.send_message("/sd/desk/save", [])
    elif cmd in ("preset_load", "preset_save", "preset_delete"):
        name = preset_name(msg.get("name"))
        if not name:
            return
        if cmd == "preset_delete":
            # The file goes; the dials stay where they are.
            (PRESET_DIR / f"{name}.yaml").unlink(missing_ok=True)
            # If it was the one loaded, the engine says so no longer.
            engine.send_message("/sd/preset/gone", [name])
            on_preset("/sd/preset")
        else:
            engine.send_message("/sd/preset/" + cmd[7:], [name])
    elif cmd == "preset_random":
        # The engine deals every dial into the preset "random" and loads it.
        engine.send_message("/sd/preset/random", [])
    elif cmd == "preset_changes":
        engine.send_message("/sd/preset/changes", [])
    elif cmd == "desk_reset":
        engine.send_message("/sd/desk/reset", [])
    elif cmd == "station":
        engine.send_message("/sd/station/set", [
            1 if msg.get("on") else 0, preset_name(msg.get("day")), preset_name(msg.get("night")),
            station_period(msg.get("period"))])


async def ws_handler(request: web.Request) -> web.WebSocketResponse:
    ws = web.WebSocketResponse(heartbeat=20)
    await ws.prepare(request)
    sockets.add(ws)
    kitchen_wake.set()  # look how it is now, not in half a minute
    await ws.send_str(json.dumps(snapshot()))
    try:
        async for m in ws:
            if m.type == WSMsgType.TEXT:
                try:
                    handle_cmd(json.loads(m.data))
                except Exception as e:  # a bad message must not drop the socket
                    log.warning("bad message: %s", e)
    finally:
        sockets.discard(ws)
        # A held throw or runaway must not stay open when the phone goes.
        engine.send_message("/sd/release", [])
    return ws


# ---- Yield watcher ---------------------------------------------------------

def other_streams(dump: list) -> list[str]:
    """Names of other apps' playback streams that are running right now.
    Ignores this project, the system's own filter streams, and event sounds."""
    ignore = [str(s).lower() for s in system.get("yield_ignore", [])]
    names = []
    for obj in dump:
        if obj.get("type") != "PipeWire:Interface:Node":
            continue
        info = obj.get("info") or {}
        props = info.get("props") or {}
        if props.get("media.class") != "Stream/Output/Audio":
            continue
        if info.get("state") != "running":
            continue
        if str(props.get("media.role", "")).lower() in ("event", "notification"):
            continue
        label = props.get("application.name") or props.get("node.name") or "?"
        hay = f"{props.get('node.name', '')} {props.get('application.name', '')}".lower()
        if any(i in hay for i in ignore):
            continue
        names.append(str(label))
    return sorted(set(names))


def sink_id(dump: list) -> int | None:
    for obj in dump:
        if obj.get("type") != "PipeWire:Interface:Node":
            continue
        props = (obj.get("info") or {}).get("props") or {}
        if props.get("node.name") == system["hardware_sink"]:
            return obj.get("id")
    return None


async def run(*cmd: str) -> str:
    proc = await asyncio.create_subprocess_exec(
        *cmd, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.DEVNULL
    )
    out, _ = await outside.finish(proc, proc.communicate(), 5)
    return out.decode(errors="replace")


async def watcher() -> None:
    attack = float(system["yield_attack_s"])
    release = float(system["yield_release_s"])
    active_since = quiet_since = None
    last_sent = last_vol = 0.0
    while True:
        if is_off() and not power["busy"]:  # nobody to yield: do not look
            active_since = quiet_since = None
            await asyncio.sleep(1)
            continue
        try:
            dump = json.loads(await run("pw-dump"))
            others = other_streams(dump)
            now = time.monotonic()
            before = (watch["others"], watch["yielding"], watch["system_volume"], watch["system_muted"])
            if others:
                quiet_since = None
                active_since = active_since or now
                if now - active_since >= attack:
                    watch["yielding"] = True
            else:
                active_since = None
                quiet_since = quiet_since or now
                if now - quiet_since >= release:
                    watch["yielding"] = False
            watch["others"] = others

            if now - last_vol >= 3:
                last_vol = now
                sid = sink_id(dump)
                if sid is not None:
                    # "Volume: 0.58" or "Volume: 0.58 [MUTED]"
                    parts = (await run("wpctl", "get-volume", str(sid))).split()
                    try:
                        watch["system_volume"] = round(float(parts[1]) * 100)
                        watch["system_muted"] = "[MUTED]" in parts
                    except (IndexError, ValueError):
                        pass  # not a volume: keep the last one

            changed = before != (watch["others"], watch["yielding"], watch["system_volume"], watch["system_muted"])
            # Repeat every second: the engine drops the yield if this stops.
            if changed or now - last_sent >= 1:
                last_sent = now
                engine.send_message("/sd/yielding", [1 if watch["yielding"] else 0])
            if changed:
                await broadcast(snapshot())
        except Exception as e:
            log.warning("watcher: %s", e)
        await asyncio.sleep(0.5)


async def alive_ticker() -> None:
    """Tell the page when the engine goes away or comes back."""
    was = None
    while True:
        alive = time.monotonic() - engine_seen < 3
        if alive != was:
            was = alive
            if alive:  # the engine (re)started: ask for the desk's layout
                engine.send_message("/sd/desk/hello", [])
                send_clips()
                # And the lean at once: its own loop comes round slowly.
                outside.send_lean(lambda k, v: engine.send_message("/sd/p", [k, float(v)]))
            await broadcast(snapshot())
        await asyncio.sleep(1)


# ---- HTTP ------------------------------------------------------------------

async def index(_request: web.Request) -> web.Response:
    return web.FileResponse(STATIC / "index.html", headers={"Cache-Control": "no-store"})


# ---- outside sound -----------------------------------------------------------

mic_files: list[str] = []


def send_clips() -> None:
    """Tell the engine which recordings and spoken lines to hold."""
    mic_files[:] = outside.recordings()
    engine.send_message("/sd/mic/set", mic_files)
    engine.send_message("/sd/news/set", list(outside.news_files))
    engine.send_message("/sd/news/alt", list(outside.news_alt_files))


async def post_record(request: web.Request) -> web.Response:
    body = await request.read()
    if not 2000 <= len(body) <= outside.REC_MAX_BYTES:
        return web.json_response({"ok": False, "why": "empty or too long"}, status=400)
    path = await outside.take_recording(body)
    if path is None:
        return web.json_response({"ok": False, "why": "nothing in it"}, status=400)
    send_clips()
    # Once it has loaded, let it be heard: a slice into the echo.
    asyncio.get_running_loop().call_later(2.5, engine.send_message, "/sd/mic/play", [1])
    log.info("recording taken (%d held)", len(mic_files))
    await broadcast(snapshot())
    return web.json_response({"ok": True, "held": len(mic_files)})


async def delete_recordings(_request: web.Request) -> web.Response:
    n = outside.forget_recordings()
    send_clips()
    log.info("recordings forgotten (%d)", n)
    await broadcast(snapshot())
    return web.json_response({"ok": True, "forgotten": n})


async def delete_recording(request: web.Request) -> web.Response:
    """One recording, by the name the page's list gave it."""
    if not outside.forget_recording(request.match_info.get("name", "")):
        return web.json_response({"ok": False, "why": "no such recording"}, status=404)
    send_clips()
    log.info("a recording deleted (%d held)", len(mic_files))
    await broadcast(snapshot())
    return web.json_response({"ok": True, "held": len(mic_files)})


async def clip_keeper() -> None:
    """A recording put in the folder or taken out of it by hand is found
    here. (Nothing ages out: recordings are kept until they are deleted.)"""
    while True:
        await asyncio.sleep(300)
        before = list(mic_files)
        send_clips()
        if before != mic_files:
            await broadcast(snapshot())


async def stream_proxy(request: web.Request) -> web.StreamResponse:
    """The stream, through the panel. An HTTPS page may not play a plain
    HTTP stream, so the HTTPS address needs it under the same name."""
    url = f"http://{bind_host}:{int(system['stream_port'])}/stream.mp3"
    resp = web.StreamResponse(headers={"Content-Type": "audio/mpeg", "Cache-Control": "no-store"})
    timeout = aiohttp.ClientTimeout(total=None, sock_read=20)
    try:
        async with aiohttp.ClientSession(timeout=timeout) as session, session.get(url) as up:
            await resp.prepare(request)
            async for chunk in up.content.iter_chunked(2048):
                await asyncio.wait_for(resp.write(chunk), timeout=20)
    except (aiohttp.ClientError, OSError, asyncio.TimeoutError):
        pass
    if not resp.prepared:
        # (The relay is not there: it said 200 and sent nothing.)
        return web.Response(status=502, text="the stream is not running")
    return resp


async def lean_watch() -> None:
    """The page shows the lean: push it when it changes."""
    was = None
    while True:
        now = (dict(outside.lean), len(outside.news_files))
        if now != was:
            was = now
            await broadcast(snapshot())
        await asyncio.sleep(5)


async def get_calibration(_request: web.Request) -> web.Response:
    data = {}
    if CAL_PATH.exists():
        data = yaml.safe_load(CAL_PATH.read_text()) or {}
    return web.json_response({k: data.get(k) for k in CAL_KEYS})


async def post_calibration(request: web.Request) -> web.Response:
    try:
        body = await request.json()
    except ValueError:
        body = None
    if not isinstance(body, dict):
        raise web.HTTPBadRequest()
    out = {}
    for k in CAL_KEYS:
        v = body.get(k)
        if isinstance(v, str):
            v = v.strip()[:2000] or None
        elif not isinstance(v, (int, float)) or isinstance(v, bool):
            v = None
        out[k] = v
    # Whole or not at all: the engine reads the lowest bass note from here.
    tmp = CAL_PATH.with_suffix(".yaml.tmp")
    tmp.write_text(CAL_HEADER + yaml.safe_dump(out, sort_keys=False, allow_unicode=True))
    os.replace(tmp, CAL_PATH)
    log.info("calibration saved")
    return web.json_response({"ok": True})


bind_host = ""
own_names: set[str] = {"127.0.0.1", "localhost"}
names_asked = 0.0


def learn_names(host: str) -> None:
    """The names this page is rightly opened under: the Tailscale address,
    this machine's Tailscale name, and localhost."""
    global names_asked
    names_asked = time.monotonic()
    own_names.add(host)
    try:
        out = subprocess.run(["tailscale", "status", "--json"], capture_output=True, text=True, timeout=10)
        me = (json.loads(out.stdout).get("Self") or {})
        for name in (me.get("DNSName"), me.get("HostName")):
            if name:
                own_names.add(str(name).rstrip(".").lower())
                own_names.add(str(name).split(".")[0].lower())
    except Exception as e:
        log.warning("could not learn this machine's Tailscale name: %s", type(e).__name__)


@web.middleware
async def same_origin(request: web.Request, handler):
    """Refuse a socket or a change that another site's page asks for.
    The panel listens on localhost, where any page open in a browser on
    this machine can reach it, and a browser does not stop a page from
    opening a WebSocket to another site. It does always say which page is
    asking (Origin). Requests without one are not from a browser's page.

    The page has to be under one of this machine's own names. That it
    agrees with the request's Host is not enough: another site can point
    its own name at this machine's address, and then the two agree.

    For the same reason nothing at all is answered under a name that is
    not this machine's: a page of that other site could otherwise read
    whatever a GET gives (the state, the marks, the A/B answers) once its
    name points here. `tailscale serve` passes the name the page was
    asked for."""
    try:
        asked = (urlsplit("//" + request.host).hostname or "").lower()
    except ValueError:
        asked = ""
    if not await known_name(asked):
        log.warning("refused %s %s asked for under a name that is not this machine's", request.method, request.path)
        raise web.HTTPForbidden()
    origin = request.headers.get("Origin")
    if origin and (request.path == "/ws" or request.method not in ("GET", "HEAD")):
        asker = (urlsplit(origin).hostname or "").lower()
        if not await known_name(asker):
            log.warning("refused %s %s from another site's page", request.method, request.path)
            raise web.HTTPForbidden()
    return await handler(request)


async def known_name(name: str) -> bool:
    """Is this one of the machine's names? Tailscale may not have answered
    when the panel started, so an unknown name asks it again, at most once
    a minute."""
    if name not in own_names and bind_host and time.monotonic() - names_asked > 60:
        await asyncio.get_running_loop().run_in_executor(None, learn_names, bind_host)
    return name in own_names


async def main() -> None:
    global bind_host
    logging.basicConfig(level=logging.INFO, format="%(name)s %(message)s")
    logging.getLogger("aiohttp.access").setLevel(logging.WARNING)
    host, port = tailscale_ip(), int(system["panel_port"])
    bind_host = host
    learn_names(host)

    disp = Dispatcher()
    disp.map("/sd/state", on_state)
    disp.map("/sd/meter", on_meter)
    disp.map("/sd/desk", on_desk)
    disp.map("/sd/spec", on_spec)
    disp.map("/sd/kinds", on_kinds)
    disp.map("/sd/strips", on_strips)
    disp.map("/sd/tape", on_tape)
    disp.map("/sd/band", on_band)
    disp.map("/sd/cond", on_cond)
    disp.map("/sd/now", on_now)
    disp.map("/sd/riddim", on_riddim)
    disp.map("/sd/marked", on_marked)
    disp.map("/sd/saved", on_saved)
    disp.map("/sd/preset", on_preset)
    disp.map("/sd/station", on_station)
    disp.map("/sd/preset/changes", on_changes)
    disp.map("/sd/viz/clock", on_viz_clock)
    disp.map("/sd/viz/start", on_viz_start)
    disp.map("/sd/viz/part", on_viz_part)
    disp.map("/sd/viz/end", on_viz_end)
    osc = AsyncIOOSCUDPServer(
        ("127.0.0.1", int(system["panel_osc_port"])), disp, asyncio.get_running_loop()
    )
    await osc.create_serve_endpoint()

    app = web.Application(client_max_size=outside.REC_MAX_BYTES + 4096, middlewares=[same_origin])
    app.router.add_get("/", index)
    app.router.add_get("/board", index)  # the same page, with the board up (static/board.js)
    app.router.add_get("/stream.mp3", stream_proxy)
    app.router.add_post("/api/record", post_record)
    app.router.add_delete("/api/recordings", delete_recordings)
    app.router.add_delete("/api/recordings/{name}", delete_recording)
    for name in ("board.js", "dials.js", "manifest.json", "icon-192.png", "icon-512.png", "apple-touch-icon.png"):
        app.router.add_get("/" + name, lambda _r, n=name: web.FileResponse(
            STATIC / n, headers={"Cache-Control": "no-cache"}))
    app.router.add_get("/viz.js", get_viz_js)
    app.router.add_get("/viz/{path:.+}", get_viz_file)
    app.router.add_get("/vendor/{name:.+}", get_vendor_file)
    app.router.add_get("/api/viz-score", get_viz_score)
    app.router.add_get("/ws", ws_handler)
    app.router.add_get("/api/calibration", get_calibration)
    app.router.add_post("/api/calibration", post_calibration)
    ab.routes(app)  # the A/B page: questions for his ear (scripts/ab.py)
    runner = web.AppRunner(app)
    await runner.setup()
    await web.TCPSite(runner, host, port).start()
    # For `tailscale serve`, which proxies to localhost only.
    await web.TCPSite(runner, "127.0.0.1", port).start()
    log.info("serving http://%s:%d/ and localhost", host, port)

    engine.send_message("/sd/hello", [])
    engine.send_message("/sd/desk/hello", [])
    send_clips()
    await asyncio.gather(
        watcher(), alive_ticker(), clip_keeper(), lean_watch(), kitchen_loop(),
        outside.lean_loop(lambda k, v: engine.send_message("/sd/p", [k, float(v)])),
        outside.news_loop(send_clips, is_off),
    )


if __name__ == "__main__":
    asyncio.run(main())
