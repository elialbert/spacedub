// spacedub's sound engine in an AudioWorklet. It is spacedub.wasm with
// nothing around it but this: the page hands over the module's bytes, the
// controller (controller.worker.js) sends events through a port of its
// own, and 128 frames are asked for at a time.
//
// Nothing is logged and nothing is allocated in process().

class SpacedubProcessor extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const o = options.processorOptions;
    this.x = new WebAssembly.Instance(new WebAssembly.Module(o.wasm), {}).exports;
    this.e = this.x.sd_engine_new(sampleRate, o.seed || 1);
    this.pl = this.x.sd_engine_out_l(this.e) >> 2;
    this.pr = this.x.sd_engine_out_r(this.e) >> 2;
    this.evp = this.x.sd_engine_events(this.e) >> 3;
    this.cap = this.x.sd_engine_events_cap();
    this.buf = null;
    this.count = 0;
    this.ctl = null;
    this.vizOff = NaN;
    this.view();
    this.port.onmessage = e => this.fromPage(e.data);
  }

  // The module's memory moves when it grows: look again.
  view() {
    const b = this.x.memory.buffer;
    if (b !== this.buf) {
      this.buf = b;
      this.f32 = new Float32Array(b);
      this.f64 = new Float64Array(b);
    }
  }

  // Events as numbers: [kind, frame, count, args...], one after another.
  push(ev) {
    let at = 0;
    while (at < ev.length) {
      // As many whole events as fit.
      let end = at;
      while (end < ev.length && end + 3 + ev[end + 2] - at <= this.cap) end += 3 + ev[end + 2];
      if (end === at) return;
      this.view();
      this.f64.set(ev.subarray(at, end), this.evp);
      this.x.sd_engine_push(this.e, end - at);
      at = end;
    }
  }

  // A Float32Array into the module's memory for as long as `use` runs.
  lend(data, use) {
    const p = this.x.sd_alloc(data.length * 4);
    this.view();
    this.f32.set(data, p >> 2);
    use(p);
    this.x.sd_free(p, data.length * 4);
  }

  fromPage(m) {
    if (m.t === 'port') {
      this.ctl = m.port;
      this.ctl.onmessage = e => { if (e.data.ev) this.push(e.data.ev); };
    } else if (m.t === 'clips') {
      // Recordings, or spoken lines: the whole list.
      for (const c of m.clips) this.lend(c.data, p => this.x.sd_engine_clip_add(this.e, p, c.data.length, c.sr));
      this.x.sd_engine_clip_commit(this.e, m.news ? 1 : 0);
    } else if (m.t === 'tape') {
      this.lend(m.data, p => this.x.sd_engine_tape(this.e, m.slot, p, m.data.length, m.sr));
    } else if (m.t === 'tape_clear') {
      this.x.sd_engine_tape_clear(this.e);
    } else if (m.t === 'mark') {
      // The last 30 seconds, oldest first, interleaved stereo.
      const n = this.x.sd_engine_ring_len(this.e);
      const p = this.x.sd_alloc(n * 4);
      this.x.sd_engine_ring_copy(this.e, p, n);
      this.view();
      const data = this.f32.slice(p >> 2, (p >> 2) + n);
      this.x.sd_free(p, n * 4);
      this.port.postMessage({ t: 'ring', id: m.id, sr: sampleRate, data }, [data.buffer]);
    }
  }

  process(inputs, outputs) {
    const out = outputs[0];
    this.x.sd_engine_process(this.e);
    this.view();
    const n = Math.min(128, out[0].length);
    out[0].set(this.f32.subarray(this.pl, this.pl + n));
    if (out[1]) out[1].set(this.f32.subarray(this.pr, this.pr + n));
    // Tell the controller where the engine is, about fifty times a second.
    // That is also the controller's tick: a timer in a page that is not
    // in front is slowed down, and messages are not.
    if ((++this.count & 7) === 0) {
      const frame = this.x.sd_engine_frame(this.e);
      if (this.ctl) this.ctl.postMessage(frame);
      // For the visualizer's playhead (VISUALIZER_SPEC.md, 11.2): which
      // of the context's frames the engine's frame is. The engine has
      // just made this block, so its count is the frame after it. Said
      // once, and again only if the two ever part.
      const off = frame - (currentFrame + n);
      if (off !== this.vizOff) {
        this.vizOff = off;
        this.port.postMessage({ t: 'viz_frame', engine: frame, context: currentFrame + n });
      }
    }
    const mp = this.x.sd_engine_meter(this.e);
    if (mp) {
      const q = mp >> 2, f = this.f32;
      const v = [f[q], f[q + 1], f[q + 2], f[q + 3], f[q + 4], f[q + 5]];
      // After the six, a peak for each strip in the desk's order (the
      // board's strip meters; the page's own meters read the six).
      if (this.x.sd_engine_levels) {
        const l = this.x.sd_engine_levels(this.e) >> 2, n = this.x.sd_engine_levels_len(this.e);
        for (let i = 0; i < n; i++) v.push(Math.round(f[l + i] * 1e4) / 1e4);
      }
      this.port.postMessage({ t: 'meter', v });
    }
    return true;
  }
}
registerProcessor('spacedub', SpacedubProcessor);

// The microphone, as plain samples: for a recording. It only listens.
class CaptureProcessor extends AudioWorkletProcessor {
  process(inputs) {
    const ch = inputs[0];
    if (ch && ch[0] && ch[0].length) {
      // Mono: the mean of what there is.
      const n = ch[0].length, out = new Float32Array(n);
      for (const c of ch) for (let i = 0; i < n; i++) out[i] += c[i] / ch.length;
      this.port.postMessage(out, [out.buffer]);
    }
    return true;
  }
}
registerProcessor('sd-capture', CaptureProcessor);
