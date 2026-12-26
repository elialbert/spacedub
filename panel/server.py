"""Panel: the web page, the WebSocket-to-OSC bridge, and the Yield watcher.

Binds to the Tailscale address only. Talks to the engine over OSC on
localhost. Safety limits live in the engine; this process cannot raise them.
"""

import asyncio
import json
import logging
import time
from pathlib import Path

import yaml
from aiohttp import WSMsgType, web
from pythonosc.dispatcher import Dispatcher
from pythonosc.osc_server import AsyncIOOSCUDPServer
from pythonosc.udp_client import SimpleUDPClient

from common import ROOT, load_config, tailscale_ip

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
# Nothing reads lowest_usable_hz or port_tuning_hz automatically yet. The
# subsonic filter is set by hand in config/safety.yaml once these are known.
"""

system = load_config("system.yaml")
engine = SimpleUDPClient("127.0.0.1", int(system["engine_osc_port"]))
sockets: set[web.WebSocketResponse] = set()

engine_state: dict = {}
engine_seen = 0.0
watch = {"others": [], "yielding": False, "system_volume": None, "system_muted": None}


# ---- engine -> page --------------------------------------------------------

def snapshot() -> dict:
    return {
        "t": "state",
        "engine": engine_state,
        "engine_alive": time.monotonic() - engine_seen < 3,
        "others": watch["others"],
        "yielding": watch["yielding"],
        "system_volume": watch["system_volume"],
        "system_muted": watch["system_muted"],
        "stream_port": int(system["stream_port"]),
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
    if sockets:
        asyncio.ensure_future(broadcast({"t": "meter", "v": [round(float(a), 5) for a in args]}))


# ---- page -> engine --------------------------------------------------------

def num(msg: dict, key: str, default: float = 0.0) -> float:
    try:
        return float(msg.get(key, default))
    except (TypeError, ValueError):
        return default


def handle_cmd(msg: dict) -> None:
    cmd = msg.get("cmd")
    if cmd not in ("volume", "cal_set", "hello"):  # sliders would flood the log
        log.info("command %s", json.dumps(msg))
    if cmd == "volume":
        engine.send_message("/sd/volume", [num(msg, "db", -90)])
    elif cmd == "speakers":
        engine.send_message("/sd/speakers", [1 if msg.get("on") else 0])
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
    elif cmd == "cal_stop":
        engine.send_message("/sd/cal/stop", [])
    elif cmd == "hello":
        engine.send_message("/sd/hello", [])


async def ws_handler(request: web.Request) -> web.WebSocketResponse:
    ws = web.WebSocketResponse(heartbeat=20)
    await ws.prepare(request)
    sockets.add(ws)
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
        props = (obj.get("info") or {}).get("props") or {}
        if props.get("node.name") == system["hardware_sink"]:
            return obj.get("id")
    return None


async def run(*cmd: str) -> str:
    proc = await asyncio.create_subprocess_exec(
        *cmd, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.DEVNULL
    )
    out, _ = await asyncio.wait_for(proc.communicate(), timeout=5)
    return out.decode(errors="replace")


async def watcher() -> None:
    attack = float(system["yield_attack_s"])
    release = float(system["yield_release_s"])
    active_since = quiet_since = None
    last_sent = last_vol = 0.0
    while True:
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
                    if len(parts) >= 2:
                        watch["system_volume"] = round(float(parts[1]) * 100)
                        watch["system_muted"] = "[MUTED]" in parts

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
            await broadcast(snapshot())
        await asyncio.sleep(1)


# ---- HTTP ------------------------------------------------------------------

async def index(_request: web.Request) -> web.Response:
    return web.FileResponse(STATIC / "index.html", headers={"Cache-Control": "no-store"})


async def get_calibration(_request: web.Request) -> web.Response:
    data = {}
    if CAL_PATH.exists():
        data = yaml.safe_load(CAL_PATH.read_text()) or {}
    return web.json_response({k: data.get(k) for k in CAL_KEYS})


async def post_calibration(request: web.Request) -> web.Response:
    body = await request.json()
    out = {}
    for k in CAL_KEYS:
        v = body.get(k)
        if isinstance(v, str):
            v = v.strip()[:2000] or None
        elif not isinstance(v, (int, float)) or isinstance(v, bool):
            v = None
        out[k] = v
    CAL_PATH.write_text(CAL_HEADER + yaml.safe_dump(out, sort_keys=False, allow_unicode=True))
    log.info("calibration saved")
    return web.json_response({"ok": True})


async def main() -> None:
    logging.basicConfig(level=logging.INFO, format="%(name)s %(message)s")
    logging.getLogger("aiohttp.access").setLevel(logging.WARNING)
    host, port = tailscale_ip(), int(system["panel_port"])

    disp = Dispatcher()
    disp.map("/sd/state", on_state)
    disp.map("/sd/meter", on_meter)
    osc = AsyncIOOSCUDPServer(
        ("127.0.0.1", int(system["panel_osc_port"])), disp, asyncio.get_running_loop()
    )
    await osc.create_serve_endpoint()

    app = web.Application()
    app.router.add_get("/", index)
    app.router.add_get("/ws", ws_handler)
    app.router.add_get("/api/calibration", get_calibration)
    app.router.add_post("/api/calibration", post_calibration)
    runner = web.AppRunner(app)
    await runner.setup()
    await web.TCPSite(runner, host, port).start()
    log.info("serving http://%s:%d/", host, port)

    engine.send_message("/sd/hello", [])
    await asyncio.gather(watcher(), alive_ticker())


if __name__ == "__main__":
    asyncio.run(main())
