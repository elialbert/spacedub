"""Stream: encode the engine's phone bus to MP3 and serve it over HTTP.

ffmpeg is a JACK client (under pw-jack) with two input ports. The engine's
scripts/link.sh connects outputs 3-4 to them. ffmpeg itself serves one HTTP
client at a time, so this relays its output to any number of listeners, and
restarts it if it dies.

Binds to the Tailscale address only.
"""

import asyncio
import logging

from aiohttp import web

from common import load_config, tailscale_ip

log = logging.getLogger("stream")
CHUNK = 2048
MAX_QUEUE = 256  # chunks a slow listener may fall behind before being dropped

listeners: set[asyncio.Queue] = set()


async def run_ffmpeg(client: str, bitrate: str) -> None:
    cmd = [
        "pw-jack", "ffmpeg", "-hide_banner", "-loglevel", "warning", "-nostdin",
        "-f", "jack", "-channels", "2", "-i", client,
        "-c:a", "libmp3lame", "-b:a", bitrate, "-ar", "48000",
        "-flush_packets", "1", "-f", "mp3", "pipe:1",
    ]
    while True:
        log.info("starting ffmpeg")
        proc = await asyncio.create_subprocess_exec(*cmd, stdout=asyncio.subprocess.PIPE)
        try:
            while True:
                chunk = await proc.stdout.read(CHUNK)
                if not chunk:
                    break
                for q in list(listeners):
                    if q.qsize() >= MAX_QUEUE:
                        listeners.discard(q)  # too far behind: end its handler
                        q.put_nowait(None)
                    else:
                        q.put_nowait(chunk)
        finally:
            if proc.returncode is None:
                proc.kill()
            await proc.wait()
        log.warning("ffmpeg exited with %s, restarting", proc.returncode)
        await asyncio.sleep(1)


async def handle_stream(request: web.Request) -> web.StreamResponse:
    resp = web.StreamResponse(headers={
        "Content-Type": "audio/mpeg",
        "Cache-Control": "no-store",
        "Access-Control-Allow-Origin": "*",
    })
    await resp.prepare(request)
    q: asyncio.Queue = asyncio.Queue(maxsize=MAX_QUEUE + 1)
    listeners.add(q)
    log.info("listener joined (%d)", len(listeners))
    try:
        while True:
            chunk = await q.get()
            if chunk is None:
                break
            # A phone that has gone without saying so would hold this
            # handler until the system gave up on the socket.
            await asyncio.wait_for(resp.write(chunk), timeout=15)
    except (OSError, asyncio.TimeoutError, asyncio.CancelledError):
        pass
    finally:
        listeners.discard(q)
        log.info("listener left (%d)", len(listeners))
    return resp


async def main() -> None:
    logging.basicConfig(level=logging.INFO, format="%(name)s %(message)s")
    logging.getLogger("aiohttp.access").setLevel(logging.WARNING)
    system = load_config("system.yaml")
    host, port = tailscale_ip(), int(system["stream_port"])
    app = web.Application()
    app.router.add_get("/stream.mp3", handle_stream)
    runner = web.AppRunner(app)
    await runner.setup()
    await web.TCPSite(runner, host, port).start()
    log.info("serving http://%s:%d/stream.mp3", host, port)
    await run_ffmpeg(system["stream_client"], str(system["stream_bitrate"]))


if __name__ == "__main__":
    asyncio.run(main())
