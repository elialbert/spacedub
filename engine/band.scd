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

	// Bass: a sine with light saturation, so the fundamental does the
	// work and a little third harmonic lets small speakers find the note.
	// `from` is the previous note, for slides.
	SynthDef(\sdBass, { |out = 0, freq = 49, from = 49, slide = 0.03, amp = 1, dur = 0.3, tone = 0.5|
		var f = XLine.kr(from.max(lowest), freq.max(lowest), slide.max(0.001));
		var env = EnvGen.ar(Env.linen(0.008, dur.max(0.02), 0.08, 1, \sine), doneAction: 2);
		var sig = SinOsc.ar(f) + (SinOsc.ar(f * 2, 0.6) * 0.15 * tone);
		sig = LPF.ar((sig * (1 + tone)).tanh, 700) * 0.32;
		Out.ar(out, (sig * env * amp) ! 2);
	}).add;

	// Kick: a sine that drops fast in pitch, and a short click. Tuned to
	// sit above the bass's lowest notes.
	SynthDef(\sdKick, { |out = 0, amp = 1, freq = 56, sweep = 3.5, decay = 0.26, click = 0.4|
		var fenv = EnvGen.ar(Env([freq * sweep, freq * 1.4, freq], [0.016, 0.07], \exp));
		var env = EnvGen.ar(Env.perc(0.001, decay, 1, -5), doneAction: 2);
		var sig = SinOsc.ar(fenv, 0.5pi) * env;
		sig = sig + (HPF.ar(WhiteNoise.ar, 1800) * EnvGen.ar(Env.perc(0.0005, 0.007)) * click * 0.4);
		sig = (sig * 1.4).tanh * 0.5;
		Out.ar(out, (sig * amp) ! 2);
	}).add;

	// Snare / rim. tone 0 is a rimshot (tuned resonators, almost no
	// noise), tone 1 a snare (body and noise). The one-drop uses the rim.
	SynthDef(\sdSnare, { |out = 0, amp = 1, tone = 0, decay = 0.13|
		var hit = EnvGen.ar(Env.perc(0.0003, 0.004));
		var rim = Mix(Ringz.ar(hit * WhiteNoise.ar, [437, 911, 1733, 2690], [0.035, 0.028, 0.018, 0.01],
			[0.5, 0.35, 0.25, 0.12])) * 0.25;
		var body = SinOsc.ar(XLine.ar(235, 178, 0.05)) * EnvGen.ar(Env.perc(0.001, 0.09)) * 0.5;
		var noise = BPF.ar(WhiteNoise.ar, 3600, 0.9) * EnvGen.ar(Env.perc(0.001, decay, 1, -5)) * 0.7;
		var sig = (rim * (1 - (tone * 0.6))) + ((body + noise) * tone);
		DetectSilence.ar(sig + EnvGen.ar(Env.perc(0, 0.3)) , 0.0001, 0.05, 2);
		Out.ar(out, (sig * amp * 0.9).tanh ! 2);
	}).add;

	// Hat: six square waves at unrelated pitches, band-passed. decay is
	// short for a closed hat, longer for an open one.
	SynthDef(\sdHat, { |out = 0, amp = 1, decay = 0.035, pan = 0.25|
		var env = EnvGen.ar(Env.perc(0.0008, decay, 1, -6), doneAction: 2);
		var sig = Mix(Pulse.ar([205.3, 304.4, 369.6, 522.7, 540, 800] * 2.1, 0.5)) / 6;
		sig = HPF.ar(BPF.ar(sig, 9200, 0.7), 6500) + (HPF.ar(WhiteNoise.ar, 8000) * 0.12);
		Out.ar(out, Pan2.ar(sig * env * amp * 2.5, pan));
	}).add;

	// Chord stab: detuned saws through a resonant low-pass that closes
	// quickly. Four notes.
	SynthDef(\sdStab, { |out = 0, amp = 1, cutoff = 1300, res = 0.35, decay = 0.22, detune = 0.006|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var env = EnvGen.ar(Env.perc(0.004, decay, 1, -4), doneAction: 2);
		var fenv = EnvGen.ar(Env([cutoff * 3.5, cutoff, cutoff * 0.6], [0.05, decay], \exp));
		var l = Mix(Saw.ar(freqs * (1 - detune))), r = Mix(Saw.ar(freqs * (1 + detune)));
		var sig = RLPF.ar([l, r] + (Mix(Saw.ar(freqs)) * 0.5), fenv.clip(100, 12000), res.clip(0.1, 1)) * 0.18;
		Out.ar(out, HPF.ar(sig, 150) * env * amp);
	}).add;

	// Skank: the offbeat chop. Narrow pulses, thinned out, very short.
	SynthDef(\sdSkank, { |out = 0, amp = 1, decay = 0.06, bright = 2600, pan = -0.25|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var env = EnvGen.ar(Env.linen(0.002, 0.025, decay, 1, -4), doneAction: 2);
		var sig = Mix(Pulse.ar(freqs, 0.28) + LFTri.ar(freqs * 2, 0, 0.4)) * 0.17;
		sig = LPF.ar(HPF.ar(sig, 320), bright);
		Out.ar(out, Pan2.ar(sig * env * amp, pan));
	}).add;

	// Organ bubble: drawbar tones with a key click. Three notes.
	SynthDef(\sdOrgan, { |out = 0, amp = 1, dur = 0.08, pan = 0.3|
		var freqs = \freqs.ir([220, 261.6, 329.6]);
		var env = EnvGen.ar(Env.linen(0.004, dur.max(0.02), 0.035, 1, \sine), doneAction: 2);
		var sig = Mix(freqs.collect { |f|
			Mix(SinOsc.ar(f * [1, 2, 3, 4, 6], 0, [1, 0.55, 0.4, 0.2, 0.08]))
		}) * 0.07;
		sig = sig + (HPF.ar(WhiteNoise.ar, 2500) * EnvGen.ar(Env.perc(0.0005, 0.004)) * 0.03);
		sig = LPF.ar(HPF.ar(sig, 260), 3200);
		Out.ar(out, Pan2.ar(sig * env * amp, pan));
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
