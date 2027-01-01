//! WAV files, written and read by hand: 24-bit out, 16/24/32-bit in.

/// A stereo file from two channels, 24-bit.
pub fn encode(l: &[f32], r: &[f32], sr: u32) -> Vec<u8> {
    let n = l.len().min(r.len());
    let data = n * 6;
    let mut v = Vec::with_capacity(44 + data);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&((36 + data) as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&sr.to_le_bytes());
    v.extend_from_slice(&(sr * 6).to_le_bytes());
    v.extend_from_slice(&6u16.to_le_bytes());
    v.extend_from_slice(&24u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(data as u32).to_le_bytes());
    for i in 0..n {
        for s in [l[i], r[i]] {
            let x = (s.clamp(-1.0, 1.0) as f64 * 8388607.0).round() as i32;
            v.extend_from_slice(&x.to_le_bytes()[..3]);
        }
    }
    v
}

/// (channels of samples, sample rate), or None if it is not PCM WAV.
pub fn decode(b: &[u8]) -> Option<(Vec<Vec<f32>>, u32)> {
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12;
    let (mut ch, mut sr, mut bits, mut fmt) = (0usize, 0u32, 0usize, 0u16);
    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let len = u32::from_le_bytes(b[pos + 4..pos + 8].try_into().ok()?) as usize;
        let body = pos + 8;
        if id == b"fmt " && body + 16 <= b.len() {
            fmt = u16::from_le_bytes([b[body], b[body + 1]]);
            ch = u16::from_le_bytes([b[body + 2], b[body + 3]]) as usize;
            sr = u32::from_le_bytes(b[body + 4..body + 8].try_into().ok()?);
            bits = u16::from_le_bytes([b[body + 14], b[body + 15]]) as usize;
        } else if id == b"data" {
            // (Fewer than eight bits a sample divided by nothing, below.)
            if ch == 0 || bits < 8 || !(fmt == 1 || fmt == 3 || fmt == 0xFFFE) {
                return None;
            }
            let end = (body + len).min(b.len());
            let bytes = bits / 8;
            let frames = (end - body) / (bytes * ch);
            let mut out = vec![Vec::with_capacity(frames); ch];
            for f in 0..frames {
                for (c, o) in out.iter_mut().enumerate() {
                    let p = body + (f * ch + c) * bytes;
                    let s = match (bits, fmt) {
                        (16, _) => i16::from_le_bytes([b[p], b[p + 1]]) as f32 / 32768.0,
                        (24, _) => (i32::from_le_bytes([0, b[p], b[p + 1], b[p + 2]]) >> 8) as f32 / 8388608.0,
                        (32, 3) => f32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]),
                        (32, _) => i32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]) as f32 / 2147483648.0,
                        _ => return None,
                    };
                    o.push(s);
                }
            }
            return Some((out, sr));
        }
        pos = body + len + (len & 1);
    }
    None
}
