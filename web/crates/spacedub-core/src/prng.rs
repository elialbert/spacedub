//! The generator's own random numbers (Park-Miller, exact in floats), and
//! the arithmetic of sclang that the port has to repeat to the last bit.

pub const MODULUS: f64 = 2147483647.0;
const MULT: f64 = 48271.0;

#[derive(Clone, Debug)]
pub struct Rng(f64);

impl Rng {
    pub fn new(seed: f64) -> Rng {
        let mut st = (seed.abs() % (MODULUS - 1.0)) + 1.0;
        for _ in 0..3 {
            st = (st * MULT) % MODULUS;
        }
        Rng(st)
    }
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        // (In whole numbers where the state is one, which it is from any
        // whole seed: the product is under 2^47 and exact either way, so
        // the number is the same to the last bit, and a remainder of
        // floats is a loop in software that was two fifths of the time a
        // day takes to deal, 2027-01-02.)
        self.0 = if self.0 >= 0.0 && self.0 < MODULUS && self.0.trunc() == self.0 { ((self.0 as u64 * 48271) % 2147483647) as f64 } else { (self.0 * MULT) % MODULUS };
        self.0 / MODULUS
    }
}

/// The first number of a generator made from `seed`.
pub fn first(seed: f64) -> f64 {
    Rng::new(seed).next()
}

/// Mix two numbers into a new seed. The generator is linear, so
/// neighbouring inputs would give seeds in a regular row; the product of
/// the two halves breaks that up.
pub fn seed_mix(a: f64, b: f64) -> f64 {
    let s = ((a * 16807.0) + (b * 69621.0) + 12345.0).rem_euclid(MODULUS);
    let hi = (s / 65536.0).floor();
    let lo = s % 65536.0;
    let mut f = Rng::new(((hi + 1.0) * (lo + 7.0)) + s);
    (f.next() * (MODULUS - 2.0)).floor() + 1.0
}

/// sclang's `round(quant)`: floor(x / quant + 0.5) * quant.
/// Two dials read the other way up from what the code calls them: Synth
/// (`feel_synth`) is 1 less `organic`, and Melodic (`feel_melodic`) 1 less
/// `static`. To four places, as a preset is written, so that a preset
/// turned over plays exactly as it did.
pub fn feel_flip(x: f64) -> f64 {
    ((1.0 - x) * 10000.0).round() / 10000.0
}

pub fn round_to(x: f64, quant: f64) -> f64 {
    if quant == 0.0 {
        x
    } else {
        (x / quant + 0.5).floor() * quant
    }
}
pub fn round1(x: f64) -> f64 {
    (x + 0.5).floor()
}
pub fn clip(x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}
pub fn lerp(a: f64, b: f64, x: f64) -> f64 {
    a + ((b - a) * clip(x, 0.0, 1.0))
}
pub fn midicps(m: f64) -> f64 {
    440.0 * 2f64.powf((m - 69.0) / 12.0)
}
pub fn cpsmidi(f: f64) -> f64 {
    69.0 + 12.0 * (f / 440.0).log2()
}
pub fn dbamp(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}
pub fn ampdb(a: f64) -> f64 {
    20.0 * a.max(1e-12).log10()
}
/// `(v * n).floor.asInteger.min(n - 1)`
pub fn ix(v: f64, n: usize) -> usize {
    ((v * n as f64).floor() as usize).min(n - 1)
}

/// sclang's `asString` for a Float: 14 significant digits, and ".0" on a
/// whole number.
pub fn sc_float(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let s = fmt_g14(x);
    if s.contains('.') || s.contains('e') {
        s
    } else {
        s + ".0"
    }
}

/// C's "%.14g".
fn fmt_g14(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    let exp = x.abs().log10().floor() as i32;
    // Scientific form first, to learn the true exponent after rounding.
    let sci = format!("{:.13e}", x);
    let (mant, e) = sci.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap_or(exp);
    if e < -4 || e >= 14 {
        let mant = trim_zeros(mant);
        format!("{}e{}{:02}", mant, if e < 0 { '-' } else { '+' }, e.abs())
    } else {
        let decimals = (13 - e).max(0) as usize;
        trim_zeros(&format!("{:.*}", decimals, x))
    }
}
fn trim_zeros(s: &str) -> String {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s.to_string()
    }
}

/// A small fast generator for everything that is not composition: the
/// "now" buttons' choices, and (in `dsp`) noise.
#[derive(Clone, Debug)]
pub struct Xo(pub [u32; 4]);
impl Xo {
    pub fn new(seed: u64) -> Xo {
        // SplitMix64 to fill the state.
        let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
        let mut s = [0u32; 4];
        for v in s.iter_mut() {
            z = z.wrapping_add(0x9E3779B97F4A7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
            x ^= x >> 31;
            *v = (x >> 16) as u32 | 1;
        }
        Xo(s)
    }
    #[inline]
    pub fn u32(&mut self) -> u32 {
        let s = &mut self.0;
        let r = s[0].wrapping_add(s[3]).rotate_left(7).wrapping_add(s[0]);
        let t = s[1] << 9;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(11);
        r
    }
    /// 0 to 1.
    #[inline]
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 * (1.0 / 16777216.0)
    }
    /// -1 to 1.
    #[inline]
    pub fn bi(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floats_print_as_sclang_prints_them() {
        assert_eq!(sc_float(112.0), "112.0");
        assert_eq!(sc_float(0.08), "0.08");
        assert_eq!(sc_float(1.0285975630528), "1.0285975630528");
        assert_eq!(sc_float(1127.872480711), "1127.872480711");
        assert_eq!(sc_float(4.0 / 3.0), "1.3333333333333");
        assert_eq!(sc_float(0.14783648035854), "0.14783648035854");
        assert_eq!(sc_float(-1.0), "-1.0");
    }
    #[test]
    fn rounding_is_floor_of_half_up() {
        assert_eq!(round_to(0.125, 0.05), 0.15000000000000002);
        assert_eq!(round1(-0.5), 0.0);
        assert_eq!(round1(2.5), 3.0);
    }

    /// The whole-number step is the float one, to the bit.
    #[test]
    fn the_whole_number_step_is_the_float_one() {
        for seed in [0.0, 1.0, 2.0, 12345.0, 1798315200.0, 2147483645.0, 2147483646.0, 2147483647.0, 9.0e15, -77.0, 0.5, 1234.75] {
            let mut r = Rng::new(seed);
            let mut st = r.0;
            for _ in 0..20000 {
                st = (st * MULT) % MODULUS;
                assert_eq!(r.next().to_bits(), (st / MODULUS).to_bits(), "seed {}", seed);
            }
        }
    }
}
