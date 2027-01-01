// spacedub's controller in a Web Worker: the clock, the riddims, the
// sequencer, the conductor and the desk's dials. It is the other half of
// spacedub.wasm. It makes no sound: it sends the engine (worklet.js)
// events stamped with the audio frame they are for, and sends the page
// JSON messages in the form the panel has always had.
//
// The engine reports the frame it has reached about fifty times a second,
// and each report is this worker's tick. Dealing a day's riddims when a
// dial moves happens here, away from both the sound and the page.

let x = null, c = 0, port = null, lastFrame = 0, lastTick = 0, waiting = [];
const enc = new TextEncoder(), dec = new TextDecoder();
const wall = () => Date.now() / 1000;
const mono = () => performance.now() / 1000;

function put(s) {
  const b = enc.encode(s);
  const p = x.sd_alloc(b.length);
  new Uint8Array(x.memory.buffer, p, b.length).set(b);
  return [p, b.length];
}

function flush() {
  const n = x.sd_ctl_events(c);
  if (n) {
    const ev = new Float64Array(x.memory.buffer, x.sd_ctl_events_ptr(c), n).slice();
    if (port) port.postMessage({ ev }, [ev.buffer]);
    else waiting.push(ev);
  }
  const len = x.sd_ctl_msgs(c);
  if (len) postMessage({ msgs: dec.decode(new Uint8Array(x.memory.buffer, x.sd_ctl_msgs_ptr(c), len)).split('\n') });
}

function command(line) {
  const [p, n] = put(line);
  x.sd_ctl_command(c, p, n);
  x.sd_free(p, n);
  flush();
}

// Where the sound's own ticks last were: the frame, and the wall clock.
let heardFrame = -1, heardWall = 0;
function tick(frame) {
  // The sound stood still while the clock went on (a laptop asleep with
  // the page open: the browser does not always say the sound stopped, and
  // the band then played an hour behind the broadcast until its riddim
  // ended). More than two seconds gone with under a second of frames:
  // go by the wall clock, as after a pause the browser did tell of.
  const w = wall(), late = heardFrame >= 0 && w - heardWall > 2 && frame - heardFrame < 40000;
  heardFrame = frame; heardWall = w;
  lastFrame = frame;
  lastTick = performance.now();
  if (late) x.sd_ctl_resync(c, frame, w, mono());
  x.sd_ctl_tick(c, frame, wall(), mono());
  flush();
}

onmessage = e => {
  const m = e.data;
  if (m.t === 'init') {
    x = new WebAssembly.Instance(new WebAssembly.Module(m.wasm), {}).exports;
    const [p, n] = put(m.cfg);
    c = x.sd_ctl_new(p, n);
    x.sd_free(p, n);
    x.sd_ctl_begin(c, 0, wall(), mono());
    if (m.port) attach(m.port);
    command('hello');
    postMessage({ ready: true });
    // With the sound suspended the engine reports nothing: the page
    // still wants to see the broadcast move.
    setInterval(() => { if (performance.now() - lastTick > 180) { x.sd_ctl_tick(c, lastFrame, wall(), mono()); flush(); } }, 200);
  } else if (!x) {
    return;
  } else if (m.t === 'cmd') {
    command(m.line);
  } else if (m.t === 'resync') {
    // The sound stopped for a while and is back: go by the wall clock.
    x.sd_ctl_resync(c, lastFrame, wall(), mono());
    flush();
  }
};

function attach(p) {
  port = p;
  port.onmessage = e => tick(e.data);
  for (const ev of waiting) port.postMessage({ ev }, [ev.buffer]);
  waiting = [];
}
