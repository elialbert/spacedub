// Your voice: a recording from this device's microphone, for the echo.
//
// What panel/outside.py did with ffmpeg on the server is done here: the
// microphone is read as plain samples (an AudioWorklet, so no browser's
// own file format comes into it), high-passed at 120 Hz, brought to an
// even level, and kept in this browser: twelve at most, for a day each.
// Nothing leaves the device.

window.SDRec = (() => {
  const KEEP = 12, HOURS = 24, SECONDS = 10;
  let state = 'idle', note = '', stream = null, src = null, cap = null, chunks = [], timer = null, onchange = () => {};
  const set = (s, n) => { state = s; if (n !== undefined) note = n; onchange(); };

  // The recordings in play, newest first, after dropping the old ones.
  async function recordings() {
    let all = [];
    try { all = await SD.idb.all('recordings'); } catch (e) { return []; }
    all.sort((a, b) => b.createdAt - a.createdAt);
    const keep = [];
    for (const [i, r] of all.entries()) {
      if (i >= KEEP || Date.now() - r.createdAt > HOURS * 3600e3) await SD.idb.del('recordings', r.id).catch(() => {});
      else keep.push(r);
    }
    return keep;
  }
  // Tell the engine which it holds.
  // (`ifChanged`: the five-minute look for aged recordings. Sending the
  // same ones again copied every recording to the sound thread, enough to
  // make it stumble, and cut off one that was playing.)
  let sent = null;
  async function sync(ifChanged) {
    const list = await recordings();
    const ids = list.map(r => r.id).join(',');
    if (ifChanged === true && ids === sent) return list.length;
    sent = ids;
    SD.setClips('mic', list.map(r => ({ data: r.pcm, sr: r.sampleRate })));
    return list.length;
  }
  async function forget() {
    for (const r of await SD.idb.all('recordings').catch(() => [])) await SD.idb.del('recordings', r.id).catch(() => {});
    await sync();
  }

  // A second-order high-pass at 120 Hz, then an even level: -18 dBFS RMS,
  // no peak above -3 dBFS. Returns null for a slip of the thumb.
  function tidy(x, sr) {
    if (x.length < sr * 0.5) return null;
    const w = 2 * Math.PI * 120 / sr, cs = Math.cos(w), al = Math.sin(w) / Math.SQRT2;
    const b0 = (1 + cs) / 2 / (1 + al), b1 = -(1 + cs) / (1 + al), a1 = -2 * cs / (1 + al), a2 = (1 - al) / (1 + al);
    const y = new Float32Array(x.length);
    let x1 = 0, x2 = 0, y1 = 0, y2 = 0, sum = 0, peak = 0;
    for (let i = 0; i < x.length; i++) {
      const v = b0 * x[i] + b1 * x1 + b0 * x2 - a1 * y1 - a2 * y2;
      x2 = x1; x1 = x[i]; y2 = y1; y1 = v; y[i] = v;
    }
    // The level of the part that has something in it.
    const gate = 0.003;
    let n = 0;
    for (let i = 0; i < y.length; i++) { const a = Math.abs(y[i]); if (a > peak) peak = a; if (a > gate) { sum += a * a; n++; } }
    if (peak < 0.004 || n < sr * 0.03) return null;
    const rms = Math.sqrt(sum / n);
    const g = Math.min(Math.pow(10, -18 / 20) / rms, Math.pow(10, -3 / 20) / peak, 40);
    for (let i = 0; i < y.length; i++) y[i] *= g;
    return y;
  }

  function stopTracks() {
    try { src && src.disconnect(); cap && cap.disconnect(); } catch (e) {}
    if (stream) stream.getTracks().forEach(t => t.stop());  // the microphone light goes out
    stream = src = cap = null;
  }

  async function finish() {
    clearTimeout(timer);
    const ctx = SD.context(), sr = ctx.sampleRate;
    stopTracks();
    set('saving');
    let n = 0;
    for (const c of chunks) n += c.length;
    const x = new Float32Array(Math.min(n, sr * SECONDS));
    let o = 0;
    for (const c of chunks) { if (o >= x.length) break; x.set(c.subarray(0, Math.min(c.length, x.length - o)), o); o += c.length; }
    chunks = [];
    const pcm = tidy(x, sr);
    // iOS keeps the sound for a while after the microphone: ask for it
    // back once it has let go.
    setTimeout(() => SD.resume(), 300);
    if (!pcm) return set('idle', 'Nothing usable in that one.');
    try {
      await SD.idb.put('recordings', { id: Date.now() + '-' + Math.random().toString(16).slice(2, 6), createdAt: Date.now(), sampleRate: sr, pcm });
    } catch (e) { return set('idle', 'This browser would not keep it.'); }
    await sync();
    // Let it be heard: a slice into the echo.
    setTimeout(() => SD.send({ cmd: 'mic_play', newest: true }), 700);
    set('idle', 'Taken. Listen for it in the echo.');
  }

  async function toggle() {
    if (state === 'on') return finish();
    if (state !== 'idle') return;
    set('asking', '');
    await SD.resume();
    const ctx = SD.context();
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: true } });
    } catch (e) { return set('idle', 'The browser would not give the microphone.'); }
    try {
      src = ctx.createMediaStreamSource(stream);
      cap = new AudioWorkletNode(ctx, 'sd-capture', { numberOfInputs: 1, numberOfOutputs: 0 });
      chunks = [];
      cap.port.onmessage = e => { if (state === 'on') chunks.push(e.data); };
      src.connect(cap);
    } catch (e) { stopTracks(); return set('idle', 'The browser could not record.'); }
    set('on');
    timer = setTimeout(finish, SECONDS * 1000);
  }

  // Recordings age out, and the page should say so.
  setInterval(() => { if (state === 'idle' && SD.context()) sync(true); }, 300e3);

  return {
    toggle, sync, forget,
    can: () => !!(navigator.mediaDevices && navigator.mediaDevices.getUserMedia && window.AudioWorkletNode),
    state: () => state, note: () => note, setNote(n) { note = n; },
    onchange(f) { onchange = f; }, hours: HOURS,
  };
})();
