// Spring reverb tank for the spacedub desk: three springs, mono in, stereo
// out. After Valimaki, Parker and Abel, "Parametric Spring Reverberation
// Effect" (JAES 2010), simplified.
//
// Each spring is a feedback delay loop with a long chain of allpass filters
// in it. The allpasses delay low frequencies more than high ones up to a
// transition frequency, so every trip round the loop smears an echo into a
// longer downward chirp: the "drip" of a spring. A second, quieter loop
// makes the chirps above the transition frequency.
//
// The loop is linear and its gain is below 1 at every setting, so it cannot
// run away by itself. The desk saturates the input.
//
// Build and install with scripts/build-dsp.sh. Assumes 48 kHz.
declare name "SdSpring";
import("stdfaust.lib");

// Order matters: engine/ext/SdSpring.sc passes controls in this order.
decay  = hslider("[0]decay", 2.5, 0.3, 8, 0.01) : si.smoo;   // seconds to -60 dB
bright = hslider("[1]bright", 0.3, 0, 1, 0.01) : si.smoo;    // level of the high chirps
wobble = hslider("[2]wobble", 0.5, 0, 1, 0.01) : si.smoo;    // delay modulation

// Stretched allpass: (a + z^-K) / (1 + a z^-K). The feedback operator
// already delays by one sample.
ap(K, a) = (+ ~ (@(K - 1) : *(0 - a))) <: *(a), @(K) :> _;

// Loop gain for a loop of td seconds to decay 60 dB in `decay` seconds.
// Negative, as in a real spring, and never above 0.96 in size.
loopGain(td) = 0 - min(0.96, pow(10, -3 * td / decay));

// Slow random movement of the loop length, in samples.
drift(i) = no.multinoise(3) : ba.selector(i, 3) : fi.lowpass(2, 3) : *(600 * wobble);

// Low chirps: M allpasses stretched by K, transition at SR / (2K).
low(K, a, M, td, i) = (+ : seq(j, M, ap(K, a)) : fi.lowpass(4, fc))
    ~ (de.fdelay(8192, len + drift(i)) : *(loopGain(td)))
with {
    fc = 0.95 * ma.SR / (2 * K);
    len = max(64, td * ma.SR - M * K * (1 - a) / (1 + a));
};

// High chirps: plain first-order allpasses, a shorter loop.
high(M, td, i) = (+ : seq(j, M, ap(1, 0 - 0.6)))
    ~ (de.fdelay(4096, max(64, td * ma.SR / 2.3) + drift(i) * 0.4) : *(loopGain(td) * 0.95));

spring(K, a, td, i) = _ <: low(K, a, 100, td, i), (high(200, td, i) : *(bright * 0.25)) :> fi.dcblocker;

tank = _ <: spring(5, 0.62, 0.0560, 0), spring(6, 0.66, 0.0667, 1), spring(5, 0.70, 0.0413, 2);
spread(a, b, c) = a * 0.8 + b * 0.2 + c * 0.5, a * 0.2 + b * 0.8 + c * 0.5;

process = tank : spread;
