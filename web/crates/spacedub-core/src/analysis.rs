//! Measuring sound without ears: levels of single tones and of bands of
//! the spectrum. For the tests and for the CLI's reports.

use std::f64::consts::PI;

pub fn db(x: f64) -> f64 {
    if x > 1e-12 {
        20.0 * x.log10()
    } else {
        -240.0
    }
}
pub fn peak(x: &[f32]) -> f64 {
    x.iter().fold(0.0f64, |m, v| m.max(v.abs() as f64))
}
pub fn rms(x: &[f32]) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    (x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / x.len() as f64).sqrt()
}

/// The peak amplitude of the component of `x` at `freq` (Goertzel, with a
/// Hann window).
pub fn tone_amp(x: &[f32], freq: f64, sr: f64) -> f64 {
    let n = x.len();
    if n == 0 {
        return 0.0;
    }
    let w = 2.0 * PI * freq / sr;
    let (mut re, mut im, mut wsum) = (0.0f64, 0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let h = 0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos();
        let a = w * i as f64;
        re += *v as f64 * h * a.cos();
        im -= *v as f64 * h * a.sin();
        wsum += h;
    }
    2.0 * (re * re + im * im).sqrt() / wsum
}

/// In-place radix-2 FFT. The length must be a power of two.
pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0f64, 0.0f64);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let tr = re[b] * cr - im[b] * ci;
                let ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let ncr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = ncr;
            }
        }
        len <<= 1;
    }
}

/// The RMS level in each band of `bands` (Hz from, to), averaged over the
/// whole of `x` (Welch's method, Hann windows half overlapped).
pub fn band_rms(x: &[f32], sr: f64, bands: &[(f64, f64)]) -> Vec<f64> {
    const N: usize = 16384;
    let mut acc = vec![0.0f64; N / 2 + 1];
    let mut count = 0usize;
    let win: Vec<f64> = (0..N).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / N as f64).cos()).collect();
    let wpow: f64 = win.iter().map(|w| w * w).sum::<f64>();
    let mut start = 0;
    let mut re = vec![0.0f64; N];
    let mut im = vec![0.0f64; N];
    while start + N <= x.len() {
        for i in 0..N {
            re[i] = x[start + i] as f64 * win[i];
            im[i] = 0.0;
        }
        fft(&mut re, &mut im);
        for k in 0..=N / 2 {
            acc[k] += re[k] * re[k] + im[k] * im[k];
        }
        count += 1;
        start += N / 2;
    }
    if count == 0 {
        return vec![0.0; bands.len()];
    }
    bands
        .iter()
        .map(|(lo, hi)| {
            let a = (lo / sr * N as f64).ceil() as usize;
            let b = ((hi / sr * N as f64).floor() as usize).min(N / 2);
            let mut p = 0.0;
            // (A band above half the rate has nothing in it: it read past
            // the spectrum, at `--sr 8000`.)
            if a > N / 2 {
                return 0.0;
            }
            for k in a..=b.max(a) {
                // Two-sided power: bins other than DC and Nyquist twice.
                p += acc[k] * if k == 0 || k == N / 2 { 1.0 } else { 2.0 };
            }
            (p / count as f64 / (wpow * N as f64)).sqrt()
        })
        .collect()
}

/// The five bands the port is compared in.
pub const BANDS: [(f64, f64); 5] = [(35.0, 70.0), (70.0, 160.0), (160.0, 1000.0), (1000.0, 8000.0), (8000.0, 20000.0)];
