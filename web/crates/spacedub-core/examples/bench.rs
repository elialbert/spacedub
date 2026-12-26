//! How long each heavy part takes, for 20 seconds of sound.
use spacedub_core::dsp::faust;
use std::time::Instant;
fn main() {
    let sr = 48000.0f32;
    let blocks = (20.0 * sr / 64.0) as usize;
    let mut x = [0.0f32; 64];
    x[0] = 1.0;
    let mut sp = faust::Spring::new(sr);
    let mut out = [[0.0f32; 64]; 2];
    let t = Instant::now();
    let mut acc = 0.0f32;
    for _ in 0..blocks {
        sp.process(&x, &mut out, 2.5, 0.3, 0.5);
        acc += out[0][3];
    }
    println!("spring  {:.2} s for 20 s ({:.1}% of real time) {}", t.elapsed().as_secs_f64(), t.elapsed().as_secs_f64() * 5.0, acc);
    let mut hand = spacedub_core::dsp::spring::SpringTank::new(sr);
    let t = Instant::now();
    for _ in 0..blocks {
        hand.process(&x, &mut out, 2.5, 0.3, 0.5);
        acc += out[0][3];
    }
    println!("by hand {:.2} s for 20 s ({:.1}% of real time) {}", t.elapsed().as_secs_f64(), t.elapsed().as_secs_f64() * 5.0, acc);
    let mut ch = faust::Chamber::new(sr);
    let xin = [x, x];
    let t = Instant::now();
    for _ in 0..blocks {
        ch.process(&xin, &mut out, 5.0, 0.7, 3.0);
        acc += out[0][3];
    }
    println!("chamber {:.2} s for 20 s ({:.1}% of real time) {}", t.elapsed().as_secs_f64(), t.elapsed().as_secs_f64() * 5.0, acc);
}
