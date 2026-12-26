// WAV files, written by hand: 24-bit stereo from interleaved samples, for
// the clip a Mark keeps; and 16-bit mono, for a recording's export.
(() => {
  function header(view, bytes, channels, sr, bits) {
    const put = (o, s) => { for (let i = 0; i < s.length; i++) view.setUint8(o + i, s.charCodeAt(i)); };
    const frame = channels * bits / 8;
    put(0, 'RIFF'); view.setUint32(4, 36 + bytes, true); put(8, 'WAVEfmt ');
    view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, channels, true);
    view.setUint32(24, sr, true); view.setUint32(28, sr * frame, true); view.setUint16(32, frame, true);
    view.setUint16(34, bits, true); put(36, 'data'); view.setUint32(40, bytes, true);
  }
  // Interleaved stereo Float32Array -> Blob, 24-bit.
  function stereo24(data, sr) {
    const buf = new ArrayBuffer(44 + data.length * 3), view = new DataView(buf), out = new Uint8Array(buf);
    header(view, data.length * 3, 2, sr, 24);
    let o = 44;
    for (let i = 0; i < data.length; i++) {
      const v = Math.round(Math.max(-1, Math.min(1, data[i])) * 8388607);
      out[o++] = v & 255; out[o++] = (v >> 8) & 255; out[o++] = (v >> 16) & 255;
    }
    return new Blob([buf], { type: 'audio/wav' });
  }
  // Start a quiet stretch at the head of a clip where the sound starts:
  // a Mark made a few seconds after Start is mostly silence otherwise.
  function trimLead(data, floor = 1e-5) {
    let i = 0;
    while (i + 1 < data.length && Math.abs(data[i]) < floor && Math.abs(data[i + 1]) < floor) i += 2;
    return i > 0 && i < data.length ? data.subarray(i) : data;
  }
  window.SDWav = { stereo24, trimLead };
})();
