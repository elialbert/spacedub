// The WASM module, driven from Node the way the browser drives it: one
// instance as the engine (the AudioWorklet's part), one as the controller
// (the Worker's part), with events passed between them as numbers.
//
//   node web/test/smoke.mjs [seconds] [dial=value ...]
//
// It starts the show, checks that sound comes out and stays under the
// limiter, and says how long the engine took: the figure that matters for
// a phone.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { repoConfig } from './config.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.join(here, '../..');
const wasmPath = [path.join(here, '../dist/spacedub.wasm'), path.join(here, '../target/wasm32-unknown-unknown/release/spacedub_wasm.wasm')].find(p => fs.existsSync(p));
if (!wasmPath) { console.error('build the module first: web/build-web.sh'); process.exit(2); }
const mod = new WebAssembly.Module(fs.readFileSync(wasmPath));
const E = new WebAssembly.Instance(mod, {}).exports;
const C = new WebAssembly.Instance(mod, {}).exports;
const seconds = parseFloat(process.argv[2] || '30');
const sr = 48000, unix0 = 1798315200;

const put = (x, s) => { const b = new TextEncoder().encode(s); const p = x.sd_alloc(b.length); new Uint8Array(x.memory.buffer, p, b.length).set(b); return [p, b.length]; };
const cfg = put(C, repoConfig(root, { sr }));
const c = C.sd_ctl_new(...cfg);
const e = E.sd_engine_new(sr, 1);
const seen = {};
function flush() {
  const n = C.sd_ctl_events(c);
  if (n) {
    const ev = new Float64Array(C.memory.buffer, C.sd_ctl_events_ptr(c), n);
    if (n > E.sd_engine_events_cap()) throw new Error('more events than fit: ' + n);
    new Float64Array(E.memory.buffer, E.sd_engine_events(e), n).set(ev);
    E.sd_engine_push(e, n);
  }
  const len = C.sd_ctl_msgs(c);
  if (len) for (const line of new TextDecoder().decode(new Uint8Array(C.memory.buffer, C.sd_ctl_msgs_ptr(c), len)).split('\n')) {
    const m = JSON.parse(line);
    seen[m.t] = (seen[m.t] || 0) + 1;
    if (m.t === 'band' && !seen.said) { seen.said = 1; console.log('playing:', m.band.name, Math.round(m.band.bpm) + ' BPM'); }
  }
}
const cmd = line => { C.sd_ctl_command(c, ...put(C, line)); flush(); };
C.sd_ctl_begin(c, 0, unix0, 0);
cmd('hello');
// Dials to move first: `x_cloud=1 x_tunnel=1` and so on, to time the engine
// with the effects that rest at nothing switched on.
for (const kv of process.argv.slice(3)) { const [k, v] = kv.split('='); cmd(`p\t${k}\t${v}`); }
cmd('show\tstart');

let peak = 0, sum = 0, n = 0, engine = 0n, ctl = 0n, worst = 0n;
const quanta = Math.round(seconds * sr / 128);
for (let q = 0; q < quanta; q++) {
  if (q % 8 === 0) {
    const f = E.sd_engine_frame(e), t0 = process.hrtime.bigint();
    C.sd_ctl_tick(c, f, unix0 + f / sr, f / sr);
    flush();
    ctl += process.hrtime.bigint() - t0;
  }
  const t0 = process.hrtime.bigint();
  E.sd_engine_process(e);
  const dt = process.hrtime.bigint() - t0;
  engine += dt; if (dt > worst && q > 50) worst = dt;
  const l = new Float32Array(E.memory.buffer, E.sd_engine_out_l(e), 128);
  for (let i = 0; i < 128; i++) { const v = Math.abs(l[i]); if (v > peak) peak = v; sum += v * v; n++; }
}
const db = v => 20 * Math.log10(Math.max(v, 1e-9));
const perQ = Number(engine) / 1e6 / quanta;
console.log(`${seconds} s: peak ${db(peak).toFixed(2)} dBFS, rms ${db(Math.sqrt(sum / n)).toFixed(1)} dBFS`);
console.log(`engine: ${perQ.toFixed(3)} ms a quantum on average, ${(Number(worst) / 1e6).toFixed(3)} ms at worst, of 2.667 (${(perQ / 2.667 * 100).toFixed(1)}% of real time)`);
console.log(`controller: ${(Number(ctl) / 1e6 / (quanta / 8)).toFixed(3)} ms a tick`);
console.log('messages:', JSON.stringify(seen));
let bad = 0;
const check = (ok, what) => { if (!ok) { bad++; console.log('FAIL', what); } };
check(peak > 0.05, 'sound comes out');
check(db(peak) <= -0.99, 'the limiter holds');
check(seen.spec === 1 && seen.band >= 1 && seen.cond >= 1 && seen.riddim >= 1 && seen.desk >= 1, 'the page is told about the desk, the band and the conductor');
console.log(bad ? `${bad} FAILED` : 'ALL OK');
process.exit(bad ? 1 : 0);
