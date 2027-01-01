// Your voice: a recording from this device's microphone, for the echo.
//
// What panel/outside.py did with ffmpeg on the server is done here: the
// microphone is read as plain samples (an AudioWorklet, so no browser's
// own file format comes into it), high-passed at 120 Hz, brought to an
// even level, and kept in this browser until it is deleted (2026-12-29:
// they used to go after a day). The engine holds the newest twelve.
// Nothing leaves the device.

window.SDRec = (() => {
  const PLAY = 12, SECONDS = 10;
  let state = 'idle', note = '', stream = null, src = null, cap = null, chunks = [], timer = null, onchange = () => {};
  const set = (s, n) => { state = s; if (n !== undefined) note = n; onchange(); };

  // Every recording kept, newest first. None is dropped for its age.
  let listed = [];
  async function kept() {
    let all = [];
    try { all = await SD.idb.all('recordings'); } catch (e) { return []; }
    all.sort((a, b) => b.createdAt - a.createdAt);
    // For the page's list: a name to delete it by, when it was taken, how
    // long it is, and whether the engine holds it.
    listed = all.map((r, i) => ({ id: r.id, at: Math.round(r.createdAt / 1000), secs: Math.round(r.pcm.length / r.sampleRate * 10) / 10, play: i < PLAY }));
    return all;
  }
  // The recordings in play: the newest of them.
  async function recordings() { return (await kept()).slice(0, PLAY); }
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
  // Delete one, by the name the list gave it.
  async function forgetOne(id) {
    await SD.idb.del('recordings', id).catch(() => {});
    await sync();
    onchange();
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
      // (A file brought in with a sample that is no number: not kept.)
      if (!Number.isFinite(v)) return null;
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

  // Recordings brought in from files of this device (2027-01-01, Eli: "copy
  // my current batch of active recordings over to the web version"). The
  // site is public and a recording is a voice of the house, so they do not
  // come by way of it: the files are put on the device by hand and chosen
  // here, and like one taken here they are kept in this browser and go
  // nowhere. Each is read by the browser, made one channel, cut at the
  // same ten seconds, and tidied as a take is. Its time is the one in a
  // panel recording's name (rec-YYYYMMDD-HHMMSS), else the file's, so the
  // newest twelve here are the newest there; the same file brought in
  // twice is kept once.
  async function bring(files) {
    if (state !== 'idle') return 0;
    set('saving', '');
    const AC = window.OfflineAudioContext || window.webkitOfflineAudioContext;
    let n = 0, bad = 0;
    for (const f of files) {
      try {
        const raw = await f.arrayBuffer();
        const buf = await new Promise((ok, no) => { const p = new AC(1, 1, 48000).decodeAudioData(raw, ok, no); if (p && p.catch) p.catch(no); });
        const sr = buf.sampleRate, len = Math.min(buf.length, sr * SECONDS), x = new Float32Array(len);
        for (let ch = 0; ch < buf.numberOfChannels; ch++) { const d = buf.getChannelData(ch); for (let i = 0; i < len; i++) x[i] += d[i] / buf.numberOfChannels; }
        const pcm = tidy(x, sr);
        if (!pcm) { bad++; continue; }
        const m = /(\d{4})(\d\d)(\d\d)-(\d\d)(\d\d)(\d\d)/.exec(f.name);
        const at = m ? new Date(+m[1], m[2] - 1, +m[3], +m[4], +m[5], +m[6]).getTime() : (f.lastModified || Date.now());
        await SD.idb.put('recordings', { id: 'file-' + f.name, createdAt: at, sampleRate: sr, pcm });
        n++;
      } catch (e) { bad++; }
    }
    await sync();
    set('idle', (n ? n + ' brought in' : 'None brought in') + (bad ? ', ' + bad + ' could not be read.' : '.'));
    return n;
  }

  // One taken or deleted in another tab of this browser is found here.
  setInterval(() => { if (state === 'idle' && SD.context()) sync(true); }, 300e3);

  return {
    toggle, sync, forget, forgetOne, bring, list: () => listed,
    can: () => !!(navigator.mediaDevices && navigator.mediaDevices.getUserMedia && window.AudioWorkletNode),
    state: () => state, note: () => note, setNote(n) { note = n; },
    onchange(f) { onchange = f; },
  };
})();
