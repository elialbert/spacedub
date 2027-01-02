# spacedub in a browser

`web/` is the whole machine as a web page: the clock, the riddims, the
sequencer, the conductor, the band, the desk, the effects and the master
safety bus, compiled to WebAssembly. It needs no server: the page makes
the sound on the device it is opened on.

It sits beside the SuperCollider engine (`engine/`, `panel/`, `scripts/`)
and shares its presets (`config/presets/`), its saved tuning
(`config/desk.yaml`), its safety limits (`config/safety.yaml`) and its
spring (`dsp/SdSpring.dsp`). Neither knows about the other. `docs/WASM_PLAN.md`
is the plan this was built from, and
`spec.md`, "The browser version", says what it is and how it differs.

## Build and open

```sh
web/build-web.sh            # writes web/dist
web/build-web.sh --serve    # and serves it on http://127.0.0.1:8480/
web/serve-https.sh          # or: on the Tailscale name, for a phone
```

A browser runs the engine only on a secure address: `https`, or this
machine itself (`127.0.0.1`). `web/dist` is a plain folder of files and can
be served by anything.

Needs Rust with the `wasm32-unknown-unknown` target, and python3:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
rustup target add wasm32-unknown-unknown
```

## On the web

**https://spacedub.elialbert.com** is `web/dist` served by a Cloudflare
Worker named `spacedub` (static files only, no code: `web/wrangler.jsonc`).
It is public. **A push to `main` deploys it** when it changes something
under `web/`, `config/` or `panel/static/`, other than a `.md` file.
Cloudflare's Workers Builds runs `web/ci-build.sh` and then
`npx --yes wrangler@4 deploy`, both in `web/`; it takes about a minute.
The build fails, and the site stays as it was, if a file is missing or the
engine's smoke test does not pass.

- The build settings are at Cloudflare, not in the repository. To read
  them: `cf builds workers get <tag>`, with the tag from
  `cf workers scripts search --name spacedub`.
- To build by hand: `cf builds create <tag> --branch main`.
- Which commit is live: `commit` in `/bundle.json`.
- The page opens from its own saved copy and fetches the new one behind
  it, so a new build shows on the second load.
- To test the live site, silently:
  `SPACEDUB_URL=https://spacedub.elialbert.com/ node web/test/browser.mjs`.

## What is where

```
web/
  Cargo.toml              the Rust workspace
  build-web.sh            builds web/dist
  ci-build.sh             the same on Cloudflare's build machine
  wrangler.jsonc          the Cloudflare Worker that serves it
  build-faust.sh          makes the Rust for the two Faust effects
  serve-https.sh          `tailscale serve` for web/dist
  crates/
    spacedub-core/        everything, portable (no browser in it)
      src/music/          riddim, clock, conductor, seq: ports of engine/*.scd
      src/params.rs       the desk's parameter table
      src/controller.rs   dials, presets, the station, calibration's lock
      src/dsp/            ugens, band (15 voices), desk, spring, master, engine
      src/safety.rs       the limits of config/safety.yaml, as constants
      src/machine.rs      controller + engine on one thread (CLI, tests)
      tests/parity.rs     the composition, against SuperCollider's dumps
      tests/safety.rs     scripts/check-safety.py, offline
    spacedub-wasm/        the C interface the page calls
    spacedub-cli/         dump, render, bands, diff, lost
  app/                    the page
    index.html            the panel's page, with the server taken out
    bridge.js             what panel/server.py was: storage, marks, tape
    worklet.js            the engine, in an AudioWorklet
    controller.worker.js  the controller, in a Web Worker
    recorder.js           your voice: microphone, level, IndexedDB
    outside.js            the lean and the headlines
    wav.js, sw.js         WAV files; the page's offline copy of itself
  test/
    smoke.mjs             the module in Node, timed
    browser.mjs           the page in headless Chrome, sound switched off
```

Two threads, as in the plan: the engine runs in the audio thread and is
handed events stamped with the audio frame they are for; the controller
runs in a worker, a little ahead. That is SuperCollider's timestamped
bundles, so notes land on their sample whatever the page is doing.

## Checking it without ears

```sh
cd web
../scripts/test.sh                   # parity, safety, the spring: a minute and a half (`safety` alone: 40 s; `extended`: the long sweeps, four and a half)
node test/smoke.mjs 30               # the module, and how long a block takes
node test/smoke.mjs 30 x_cloud=1     # the same with a dial moved first
node test/browser.mjs                # the page: Start, presets, Mark, mic, tape, offline
node test/browser.mjs --shots DIR    # the same, with pictures of each tab
```

**`browser.mjs` starts Chrome with `--disable-audio-output --mute-audio`.
Never run a browser against this page from an agent without them: the
page plays through the machine's default output, which is the house's
speakers.**

The CLI renders faster than real time, with no browser and no audio
device at all:

```sh
cargo run --release -p spacedub-cli -- render --out OUT.wav --seconds 60 \
    --unix $(date +%s) --tz -21600 --preset e1
cargo run --release -p spacedub-cli -- dump --unix $(date +%s) --tz -21600 --preset e1
cargo run --release -p spacedub-cli -- bands A.wav B.wav
cargo run --release -p spacedub-cli -- diff A.wav B.wav
cargo run --release -p spacedub-cli -- lost --unix $(date +%s) --tz -21600 --preset e1
```

`--tz` is local time's offset from UTC in seconds (US Central is -21600,
or -18000 in summer). `--set key=value` moves a dial; `--bar N` goes to a
bar of the riddim; `--visit melodica` presses a "now" button.

`diff` is the levels of the second file less the first, sample by sample:
render the same moment twice with one dial moved, and it is what that dial
added. (The levels of the whole mix hardly show an effect: the mix is nine
tenths bass.)

`dump` posts what the SuperCollider engine's `/sd/dev/dump` posts, to the
character. To check a change against SuperCollider: set the private dev
engine's clock (`/sd/dev/clock`), dump there, and `diff` against `dump`
here at the same Unix time. `tests/fixtures/` holds 64 such dumps, and 91 passages as played.

## What stays in the browser

Nothing leaves the device. Dials, presets, the station and calibration
notes are in `localStorage`; marks (a record, and a 30-second clip for the
newest six) and recordings (kept until they are deleted; the newest twelve play) are in IndexedDB. The Sound
tab saves a preset as a file and brings one in: that is how a preset made
on a phone gets into `config/presets/`. The Listen tab saves every mark's
record as `marks.jsonl`, in the form `marks/marks.jsonl` has.

## The lean and the headlines

A browser that has been told nothing reads Eli's public daily file
(`DEFAULT_DATA` in `app/outside.js`) for both: its colours and numbers lean
the day, and the few sentences in it are spoken. An address saved on the
Outside tab replaces it. For the lines, an empty address is the
default file again and `none` switches fetching off; for the lean, an
empty address is off.

- **The day** takes two addresses that answer with JSON (the ones in
  `config/local.yaml` on the desktop). A browser may only read an address
  that allows it: the server has to send
  `Access-Control-Allow-Origin: *` (or this page's address). If it does
  not, the page says so and the clock alone decides.
- **Headlines** are lines typed or pasted in, together with lines
  fetched from an address (same rule): plain text, the titles of an RSS
  or Atom feed, every sentence in any JSON, or `@name` for the public
  posts of a Bluesky account. They are spoken by meSpeak (eSpeak in
  JavaScript, GPL), which `build-web.sh` fetches from npm into
  `web/app/vendor/` and which is not in this repository. It is 5 MB and is
  loaded only when there is a line to speak. `SPACEDUB_NO_SPEECH=1
  web/build-web.sh` builds without it.

## After changing the SuperCollider engine

The two are kept the same by hand. A change to `engine/*.scd` that should
reach the browser is made again in the Rust file of the same name, and
then `scripts/test.sh` says whether the composition still matches the
fixtures (if the change was meant to move the notes, post new dumps and
replace them). A new control goes in `params.rs`, in the order the
SuperCollider engine adds it.
