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
	var names = [\bass, \growl, \mid, \kick, \snare, \hat, \stab, \skank, \organ];
	var defs = (bass: \sdBass, growl: \sdGrowl, mid: \sdGrowl, kick: \sdKick, snare: \sdSnare, hat: \sdHat,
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

	// The bass is two synths for every note, on two strips.
	//
	// Bass, the body: the fundamental and nothing above 260 Hz. It is
	// the physical part and it hardly changes, so the character can go
	// anywhere without the weight going with it. `from` is the previous
	// note, for slides; `attack` is soft for some notes and immediate for
	// others.
	//
	// `pres` (the Bass presence dial) moves some of the note from the
	// fundamental to its second and third harmonics. The roots are at 37
	// to 70 Hz, where the ear and the sub both do least, and as a bare
	// sine the bass used all of the mix's peak level and was hardly
	// heard (Eli, 2026-12-26). The harmonics land at 70 to 200 Hz and
	// the peak stays where it was. Higher notes get less: their
	// fundamental is already there.
	// `rel` is the release in seconds, or below zero for the usual one
	// (the sequencer shortens it when it keeps the bass to one note at a
	// time).
	SynthDef(\sdBass, { |out = 0, freq = 49, from = 49, slide = 0.03, amp = 1, dur = 0.3, tone = 0.3,
			deep = 0, shape = 0, attack = 0.008, pres = 0, rel = -1|
		var f = XLine.kr(from.max(lowest), freq.max(lowest), slide.max(0.001));
		var env = EnvGen.ar(Env.linen(attack.clip(0.003, 0.2), dur.max(0.02),
			Select.kr(rel < 0, [rel.max(0.01), 0.08 + (deep * 0.14)]), 1, \sine), doneAction: 2);
		var p = pres.clip(0, 1) * f.explin(60, 120, 1, 0.3);
		var sig = (SinOsc.ar(f) * (1 - (p * 0.35))) + (SinOsc.ar(f * 2, 0.6) * 0.15 * tone * (1 - (deep * 0.7)))
			+ (SinOsc.ar(f * 2, 0.6) * 0.9 * p) + (SinOsc.ar(f * 3, 1.3) * 0.45 * p);
		sig = (sig * (1 + tone + (shape * 2))).tanh / (1 + (shape * 0.3));
		sig = LPF.ar(sig, 260) * 0.32;
		Out.ar(out, (sig * env * amp) ! 2);
	}).add;

	// Growl, the character: everything above the fundamental, with the
	// bottom taken off so that it adds no weight. Each note has a life,
	// not only an envelope:
	//   swell   it starts as almost nothing and grows through the note
	//   bloom   distortion that comes on as the note is held
	//   tremor  two pairs of upper harmonics a little apart, beating
	//   pluck   the note falls away and closes up after its start
	//   ghost   a faint high tone left behind as the note ends
	// and a colour, set by the sequencer between five personalities:
	//   shape   drive, toward a square
	//   open, res   the low-pass, and how much it rings and moves
	//   grit    a low sample rate
	//   pulse   a tremolo in time with the sixteenths
	//   string  a plucked string at the note's pitch
	//   inharm  overtones that are not harmonics, each unsteady
	// `fund` adds the fundamental back, for the second bass (the mid
	// strip), which plays an octave up.
	SynthDef(\sdGrowl, { |out = 0, freq = 49, from = 49, slide = 0.03, amp = 1, dur = 0.3, attack = 0.008,
			shape = 0.3, open = 0.4, res = 0.2, grit = 0, pulse = 0, pulseHz = 6, pluck = 0, string = 0,
			inharm = 0, tremor = 0, swell = 0, bloom = 0, ghost = 0, fund = 0|
		var f = XLine.kr(from.max(lowest), freq.max(lowest), slide.max(0.001));
		var hold = dur.max(0.05);
		var env = EnvGen.ar(Env.linen(attack.clip(0.003, 0.2), hold, 0.12, 1, \sine));
		var prog = Line.ar(0, 1, hold);
		var fall = EnvGen.ar(Env.perc(0.004, (hold * 0.9) + 0.25, 1, -3));
		var drive = 1 + (shape * 8) + (bloom * prog * 12);
		var sine = SinOsc.ar(f);
		var harm = (sine * drive).tanh + ((SinOsc.ar(f * 2, 0.4) * drive * 0.3).tanh * 0.5);
		var beat = Mix(SinOsc.ar(f * [3, 3.036, 4, 4.03], [0, 1, 2, 3], [0.3, 0.3, 0.2, 0.2])) * tremor;
		var bell = Mix(SinOsc.ar(f * [2.76, 4.07, 5.43, 6.8] * LFNoise1.kr(0.4 ! 4).range(0.994, 1.006), 0,
			LFNoise1.kr(1.3 ! 4).range(0.05, 0.3))) * inharm;
		var str = Pluck.ar(PinkNoise.ar, Impulse.ar(0), 0.03, f.reciprocal.min(0.03), 2.5, 0.55) * string * 0.8;
		var sig = harm + beat + bell + str, crushed, cut, ring, ghostHz;
		crushed = Latch.ar(sig, Impulse.ar(grit.linexp(0, 1, 16000, 1700)));
		sig = sig + ((crushed - sig) * (grit * 2).clip(0, 1));
		cut = 170 * (2 ** (open * 4)) * (1 + (pluck * 2 * fall)) * (1 + (res * 0.45 * SinOsc.kr(0.23, Rand(0, 2pi))));
		// The resonance stays short of whistling.
		sig = RLPF.ar(sig, cut.clip(120, 6000), (1 - (res * 0.65)).clip(0.3, 1));
		sig = sig + (sine * fund);
		// No sub: that is the body's.
		sig = HPF.ar(HPF.ar(sig, 95 - (fund * 50)), 95 - (fund * 50));
		sig = sig * env * (1 - swell + (swell * prog.squared)) * (1 - (pluck * 0.75 * (1 - fall)))
			* (1 - (pulse * 0.45 * (0.5 + (SinOsc.kr(pulseHz, 1.5pi) * 0.5))));
		// The ghost: a faint tone some harmonics up that comes in as the
		// note ends and fades over two seconds. It is an oscillator of its
		// own and not a resonator fed by the note: a resonator tuned to
		// one of the note's own harmonics rang hundreds of times too
		// loud, which Eli heard as feedback.
		ghostHz = (f * Rand(5, 11).round).clip(300, 1400);
		ring = SinOsc.ar(ghostHz * [1, 1.007], Rand(0, 2pi))
			* EnvGen.ar(Env([0, 0, 1, 0], [hold * 0.6, (hold * 0.4) + 0.05, 2.2], [0, 2, -4])) * 0.03 * ghost;
		// The ghost's own envelope ends 2.25 s after the note, however faint it is.
		EnvGen.kr(Env.linen(0, hold + 0.3 + ((ghost > 0) * 2.1), 0.4), doneAction: 2);
		Out.ar(out, ((sig * 0.2).tanh + ring) * amp);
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
	// closes the top. `phaser` is the depth of a phaser, four all-pass
	// stages mixed with the dry hat; `phHz` is where its notches sit for
	// this note, and the sequencer moves that from note to note. At 0 the
	// hat is as it was.
	SynthDef(\sdHat, { |out = 0, amp = 1, decay = 0.035, pan = 0.25, crunch = 0, deep = 0, organic = 0,
			phaser = 0, phHz = 4000|
		var env = EnvGen.ar(Env.perc(0.0008 + (organic * 0.004), decay, 1, -6), doneAction: 2);
		var sq = Mix(Pulse.ar([205.3, 304.4, 369.6, 522.7, 540, 800] * 2.1, 0.5)) / 6;
		var metal = HPF.ar(BPF.ar(sq, 9200, 0.7), 6500) + (HPF.ar(WhiteNoise.ar, 8000) * 0.12);
		var shake = BPF.ar(WhiteNoise.ar, 5200, 0.6) * 0.35;
		var sig = metal + ((shake - metal) * organic);
		sig = LPF.ar(sig, deep.linexp(0, 1, 16000, 3800));
		sig = crunchFn.(sig * env * amp * 2.5, crunch, 5000);
		{
			var ap = sig, k;
			[0.6, 1, 1.7, 2.6].do { |m|
				k = (pi * (phHz * m).clip(300, 18000) / SampleRate.ir).tan;
				k = (k - 1) / (k + 1);
				ap = FOS.ar(ap, k, 1, k.neg);
			};
			sig = sig + ((((sig + ap) * 0.7) - sig) * phaser.clip(0, 1));
		}.value;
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
