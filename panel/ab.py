"""The A/B page: questions for Eli's ear, two to four short clips each,
and his answers written to a file an agent is waiting on.

`scripts/ab.py` makes the questions and the clips and reads the answers;
this serves them. The questions are read from disk at every asking, so
one added while the page is open shows on it without a restart or a
push. Nothing here reaches the engine: the clips are files, rendered
offline, and the browser plays them on the device the page is open on.
"""

import datetime
import json
import re
import time

from aiohttp import web

from common import ROOT

QUESTIONS = ROOT / "ab" / "questions.jsonl"
ANSWERS = ROOT / "ab" / "answers.jsonl"
CLIPS = ROOT / "renders" / "ab"
PAGE = ROOT / "panel" / "static" / "ab.html"
CLIP_NAME = re.compile(r"q\d{3,6}-[a-d]\.flac")
TEXT_MAX = 4000


def lines(path) -> list[dict]:
    try:
        text = path.read_text()
    except OSError:
        return []
    out = []
    for line in text.splitlines():
        try:
            out.append(json.loads(line))
        except ValueError:
            pass  # a line half written: it is whole at the next asking
    return out


async def page(_request: web.Request) -> web.Response:
    return web.FileResponse(PAGE, headers={"Cache-Control": "no-store"})


async def queue(_request: web.Request) -> web.Response:
    answers = lines(ANSWERS)
    last: dict[str, dict] = {}
    for a in answers:
        last[a.get("id", "")] = a
    qs = []
    for q in lines(QUESTIONS):
        if q.get("retired"):
            continue
        q["answer"] = last.get(q["id"])
        qs.append(q)
    notes = [a for a in answers if a.get("id") == "note"][-5:]
    return web.json_response({"questions": qs, "notes": notes}, headers={"Cache-Control": "no-store"})


async def clip(request: web.Request) -> web.Response:
    name = request.match_info["name"]
    if not CLIP_NAME.fullmatch(name) or not (CLIPS / name).is_file():
        raise web.HTTPNotFound()
    # A clip made again keeps its name: the browser asks each time whether
    # the one it holds is still the file.
    return web.FileResponse(CLIPS / name, headers={"Cache-Control": "no-cache"})


async def answer(request: web.Request) -> web.Response:
    try:
        msg = await request.json()
    except ValueError:
        raise web.HTTPBadRequest()
    if not isinstance(msg, dict):
        raise web.HTTPBadRequest()
    qid = str(msg.get("id", ""))[:20]
    if qid != "note" and qid not in {q["id"] for q in lines(QUESTIONS)}:
        raise web.HTTPNotFound()
    heard = msg.get("heard") if isinstance(msg.get("heard"), dict) else {}
    rec = {
        "id": qid,
        "time": datetime.datetime.now().astimezone().isoformat(timespec="seconds"),
        "unix": int(time.time()),
        "choice": str(msg.get("choice") or "")[:200],
        "text": str(msg.get("text") or "")[:TEXT_MAX],
        "listening": str(msg.get("listening") or "")[:40],
        "heard": {str(k)[:1]: round(float(v), 1) for k, v in list(heard.items())[:4]
                  if isinstance(v, (int, float)) and v == v and abs(v) < 1e9},
        "switches": int(sw) if isinstance(sw := msg.get("switches"), (int, float)) and sw == sw and abs(sw) < 1e9 else 0,
    }
    if msg.get("later"):
        rec["later"] = True
    ANSWERS.parent.mkdir(exist_ok=True)
    with open(ANSWERS, "a") as f:
        f.write(json.dumps(rec, sort_keys=True) + "\n")
    return web.json_response({"ok": True})


def routes(app: web.Application) -> None:
    app.router.add_get("/ab", page)
    app.router.add_get("/api/ab", queue)
    app.router.add_get("/ab/clip/{name}", clip)
    app.router.add_post("/api/ab/answer", answer)
