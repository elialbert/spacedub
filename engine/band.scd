// spacedub band: the synthesized voices. Milestone 2 has the first seven
// (room tone, the eighth, is in desk.scd).
//
// Every note is one short-lived synth that writes to its voice's strip on
// the desk. Nothing here decides what to play: seq.scd does that.
//
// The function returns an Event:
//   names        the voices, in desk order
//   note.(voice, when, args)   start a note `when` seconds from now
//
// Levels are set so that a note at amp 1 peaks near the figures in
// `peak` below. They were set by measurement against the stems of the
// reference record, not by ear.
{ |ctx|
	var s = ctx[\server];
	var names = [\bass, \kick, \snare, \hat, \stab, \skank, \organ];
	var defs = (bass: \sdBass, kick: \sdKick, snare: \sdSnare, hat: \sdHat,
		stab: \sdStab, skank: \sdSkank, organ: \sdOrgan);
	// The lowest note the sub is allowed: nothing is played below it.
	var lowest = ctx[\lowestHz] ? 36.7;
	var crunchFn;

	// The character dials (see "Character" in spec.md) reach every voice
	// as three numbers from 0 to 1: `crunch`, `deep` and `organic`. At 0 a
	// voice is the clean synthesizer it was first built as.

	// Crunch: hard clipping, a low sample rate and few bits, as an old
	// sampler has. The level is brought back down afterwards.
	crunchFn = { |sig, crunch, lowRate = 4000|
		var rate = crunch.linexp(0, 1, 22000, lowRate);
		var c = (sig * (1 + (crunch * 4))).clip2(1);
		c = Latch.ar(c, Impulse.ar(rate));
		c = c.round(crunch.linexp(0, 1, 1 / 4096, 1 / 40));
		c = LPF.ar(c, (rate * 1.6).min(18000)) / (1 + (crunch * 1.2));
		sig + ((c - sig) * (crunch * 4).clip(0, 1));
	};

	// Bass: a sine, kept clean so the fundamental does the work. Beside it
	// a clipped copy with the bottom taken off is the grit. `deep` takes
	// the second harmonic away and lets the note ring out longer. `from`
	// is the previous note, for slides.
	// Four more things move its tone, all slowly, from the sequencer:
	// `tone` is the second harmonic, `shape` drives the sine toward a
	// square, `open` is the low-pass, and `pluck` makes each note fall
	// away and close up after its start, in place of holding.
	SynthDef(\sdBass, { |out = 0, freq = 49, from = 49, slide = 0.03, amp = 1, dur = 0.3, tone = 0.5,
			crunch = 0, deep = 0, shape = 0, open = 0.3, pluck = 0|
		var f = XLine.kr(from.max(lowest), freq.max(lowest), slide.max(0.001));
		var env = EnvGen.ar(Env.linen(0.008, dur.max(0.02), 0.08 + (deep * 0.14), 1, \sine), doneAction: 2);
		var sine = SinOsc.ar(f);
		var sig = sine + (SinOsc.ar(f * 2, 0.6) * 0.15 * tone * (1 - (deep * 0.7)));
		var grit = (sine * (2 + (crunch * 24))).clip2(1);
		var fall = EnvGen.ar(Env.perc(0.004, (dur * 0.9) + 0.25, 1, -3));
		var cut = (700 - (deep * 350)) * (2 ** ((open - 0.3) * 3.2)) * (1 + (pluck * 1.5 * fall));
		grit = Latch.ar(grit, Impulse.ar(crunch.linexp(0, 1, 16000, 2600)));
		grit = LPF.ar(HPF.ar(grit, 110), crunch.linexp(0, 1, 500, 1500)) * crunch * 0.2;
		sig = (sig * (1 + tone + (shape * 6))).tanh / (1 + (shape * 0.4));
		sig = LPF.ar(sig, cut.clip(120, 4000)) * 0.32;
		sig = (sig + grit) * (1 - (pluck * 0.75 * (1 - fall)));
		Out.ar(out, (sig * env * amp) ! 2);
	}).add;

	// Kick: a sine that drops fast in pitch, and a short click. `deep`
	// tunes it down toward the lowest note the sub is allowed, makes it
	// longer and takes the click off. `crunch` overdrives it.
	SynthDef(\sdKick, { |out = 0, amp = 1, freq = 56, sweep = 3.5, decay = 0.26, click = 0.4,
			crunch = 0, deep = 0|
		var f = (freq * (1 - (deep * 0.24))).max(lowest * 1.08);
		var fenv = EnvGen.ar(Env([f * sweep, f * 1.4, f], [0.016, 0.07], \exp));
		var env = EnvGen.ar(Env.perc(0.001, decay * (1 + (deep * 1.1)), 1, -5), doneAction: 2);
		var sig = SinOsc.ar(fenv, 0.5pi) * env;
		sig = sig + (HPF.ar(WhiteNoise.ar, 1800) * EnvGen.ar(Env.perc(0.0005, 0.007)) * click * 0.4
			* (1 - (deep * 0.6)));
		sig = (sig * (1.4 + (crunch * 5))).tanh * 0.5;
		sig = crunchFn.(sig, crunch * 0.6, 5000);
		Out.ar(out, (sig * amp) ! 2);
	}).add;

	// Snare / rim. tone 0 is a rimshot (tuned resonators, almost no
	// noise), tone 1 a snare (body and noise). The one-drop uses the rim.
	// `deep` tunes the whole drum down and darkens the noise.
	SynthDef(\sdSnare, { |out = 0, amp = 1, tone = 0, decay = 0.13, crunch = 0, deep = 0|
		var tune = 1 - (deep * 0.3);
		var hit = EnvGen.ar(Env.perc(0.0003, 0.004));
		var rim = Mix(Ringz.ar(hit * WhiteNoise.ar, [437, 911, 1733, 2690] * tune, [0.035, 0.028, 0.018, 0.01],
			[0.5, 0.35, 0.25, 0.12])) * 0.25;
		var body = SinOsc.ar(XLine.ar(235, 178, 0.05) * tune) * EnvGen.ar(Env.perc(0.001, 0.09)) * 0.5;
		var noise = BPF.ar(WhiteNoise.ar, 3600 * (1 - (deep * 0.45)), 0.9)
			* EnvGen.ar(Env.perc(0.001, decay * (1 + (deep * 0.6)), 1, -5)) * 0.7;
		var sig = (rim * (1 - (tone * 0.6))) + ((body + noise) * tone);
		DetectSilence.ar(sig + EnvGen.ar(Env.perc(0, 0.4)) , 0.0001, 0.05, 2);
		sig = crunchFn.((sig * amp * 0.9).tanh, crunch, 3600);
		Out.ar(out, sig ! 2);
	}).add;

	// Hat: six square waves at unrelated pitches, band-passed. decay is
	// short for a closed hat, longer for an open one. `organic` turns the
	// squares into plain noise, a shaker more than a machine. `deep`
	// closes the top.
	SynthDef(\sdHat, { |out = 0, amp = 1, decay = 0.035, pan = 0.25, crunch = 0, deep = 0, organic = 0|
		var env = EnvGen.ar(Env.perc(0.0008 + (organic * 0.004), decay, 1, -6), doneAction: 2);
		var sq = Mix(Pulse.ar([205.3, 304.4, 369.6, 522.7, 540, 800] * 2.1, 0.5)) / 6;
		var metal = HPF.ar(BPF.ar(sq, 9200, 0.7), 6500) + (HPF.ar(WhiteNoise.ar, 8000) * 0.12);
		var shake = BPF.ar(WhiteNoise.ar, 5200, 0.6) * 0.35;
		var sig = metal + ((shake - metal) * organic);
		sig = LPF.ar(sig, deep.linexp(0, 1, 16000, 3800));
		sig = crunchFn.(sig * env * amp * 2.5, crunch, 5000);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	// Chord stab. As a synthesizer: detuned saws through a resonant
	// low-pass that closes quickly. `organic` crossfades to an electric
	// piano: a struck tine for each note, with a slow wobble as if off
	// tape. `deep` lowers the filter. Four notes.
	SynthDef(\sdStab, { |out = 0, amp = 1, cutoff = 1300, res = 0.35, decay = 0.22, detune = 0.006,
			crunch = 0, deep = 0, organic = 0|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var dark = 1 - (deep * 0.55);
		var env = EnvGen.ar(Env.perc(0.004, decay * (1 + organic), 1, -4), doneAction: 2);
		var fenv = EnvGen.ar(Env([cutoff * 3.5, cutoff, cutoff * 0.6], [0.05, decay], \exp)) * dark;
		var l = Mix(Saw.ar(freqs * (1 - detune))), r = Mix(Saw.ar(freqs * (1 + detune)));
		var synth = RLPF.ar([l, r] + (Mix(Saw.ar(freqs)) * 0.5), fenv.clip(100, 12000), res.clip(0.1, 1)) * 0.18;
		var wob = 1 + SinOsc.kr(0.7, Rand(0, 2pi), 0.003);
		var tine = Mix(freqs.collect { |f, i|
			var mod = SinOsc.ar(f * wob * 7.01) * EnvGen.ar(Env.perc(0.001, 0.05)) * 1.2;
			var body = SinOsc.ar(f * wob * 2) * EnvGen.ar(Env.perc(0.001, 0.3)) * 0.35;
			Pan2.ar(SinOsc.ar(f * wob, mod + body), (i - 1.5) * 0.3);
		}) * 0.22;
		var sig;
		tine = LPF.ar(tine, (2400 * dark).clip(200, 12000));
		sig = synth + ((tine - synth) * organic);
		sig = crunchFn.(HPF.ar(sig, 150) * env * amp, crunch, 3200);
		Out.ar(out, sig);
	}).add;

	// Skank: the offbeat chop, very short. As a synthesizer: narrow
	// pulses, thinned out. `organic` crossfades to damped plucked strings,
	// strummed a few milliseconds apart.
	SynthDef(\sdSkank, { |out = 0, amp = 1, decay = 0.06, bright = 2600, pan = -0.25,
			crunch = 0, deep = 0, organic = 0|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var dark = 1 - (deep * 0.5);
		var env = EnvGen.ar(Env.linen(0.002, 0.025 + (organic * 0.04), decay, 1, -4), doneAction: 2);
		var synth = Mix(Pulse.ar(freqs, 0.28) + LFTri.ar(freqs * 2, 0, 0.4)) * 0.17;
		var pluck = Mix(freqs.collect { |f, i|
			Pluck.ar(PinkNoise.ar, DelayN.ar(Impulse.ar(0), 0.03, i * 0.006), 0.05, f.reciprocal, 0.35, 0.45);
		}) * 0.5;
		var sig = synth + ((pluck - synth) * organic);
		sig = LPF.ar(HPF.ar(sig, 320), (bright * dark).clip(200, 12000));
		sig = crunchFn.(sig * env * amp, crunch, 3600);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	// Organ bubble: drawbar tones with a key click. `organic` pushes the
	// upper drawbars in, leaving a duller, rounder note. Three notes.
	SynthDef(\sdOrgan, { |out = 0, amp = 1, dur = 0.08, pan = 0.3, crunch = 0, deep = 0, organic = 0|
		var freqs = \freqs.ir([220, 261.6, 329.6]);
		var env = EnvGen.ar(Env.linen(0.004, dur.max(0.02), 0.035, 1, \sine), doneAction: 2);
		var upper = 1 - (organic * 0.85);
		var sig = Mix(freqs.collect { |f|
			Mix(SinOsc.ar(f * [1, 2, 3, 4, 6], 0, [1, 0.55, 0.4 * upper, 0.2 * upper, 0.08 * upper]))
		}) * 0.07;
		sig = sig + (HPF.ar(WhiteNoise.ar, 2500) * EnvGen.ar(Env.perc(0.0005, 0.004)) * 0.03);
		sig = LPF.ar(HPF.ar(sig, 260), 3200 * (1 - (deep * 0.5)));
		sig = crunchFn.(sig * env * amp, crunch, 3600);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	(
		names: names,
		lowest: lowest,

		// Raise a frequency by octaves until the sub is allowed to play it.
		safeHz: { |self, hz|
			while { hz < (lowest * 0.995) } { hz = hz * 2 };
			hz;
		},

		// note.(voice, when, args): args is a flat [\name, value, ...] list.
		// `when` is seconds from now; the server starts the note on time
		// whatever the language's own timing is doing.
		note: { |self, voice, when, args|
			var bus = ctx[\inBus][voice];
			if(bus.notNil) {
				s.sendBundle(when.max(0.01), Synth.basicNew(defs[voice], s)
					.newMsg(ctx[\srcGroup], [\out, bus.index] ++ args, \addToHead));
			};
		}
	);
}
