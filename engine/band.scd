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
	// The last six are the visitors (milestone 5, and the drone of the
	// contemporary batch): they have strips like the rest and are silent
	// until something asks for them.
	var names = [\bass, \growl, \mid, \kick, \snare, \hat, \stab, \skank, \organ,
		\melodica, \perc, \sigh, \siren, \horn, \drone];
	var defs = (bass: \sdBass, growl: \sdGrowl, mid: \sdGrowl, kick: \sdKick, snare: \sdSnare, hat: \sdHat,
		stab: \sdStabO, skank: \sdSkankO, organ: \sdOrganO,
		melodica: \sdMelodica, perc: \sdPerc, sigh: \sdSighO, siren: \sdSirenO, horn: \sdHornO, drone: \sdDroneO,
		acidStab: \sdAcid, acidPerc: \sdAcid,
		clap: \sdClap, houseBass: \sdHouseBass, piano: \sdPianoO, vox: \sdVoxO, sweep: \sdSweep,
		super: \sdSuperO, superPad: \sdSuperO, mperc: \sdMPerc, eight: \sdEight);
	// Voices that have no strip of their own, and whose they play on.
	var stripOf = (acidStab: \stab, acidPerc: \perc, clap: \snare, houseBass: \mid, piano: \stab, vox: \melodica,
		sweep: \sigh, super: \stab, superPad: \organ, mperc: \perc, eight: \bass);
	// The lowest note the sub is allowed: nothing is played below it.
	var lowest = ctx[\lowestHz] ? 36.7;
	var roughFn;
	var crunchFn, warmFn, tonal = List.new, leadDefs, leadLevel, leadUp, voxLevel, keysLevel, drumLevel, orgDefs, velOf, argOf, withAmp, noGlide;
	var tonalNames = IdentitySet[\sdMelodica];
	// Machine drums (`x_kit`), set by measurement so that each drum peaks
	// where the one it takes over from does: what the machine's snare is
	// multiplied by; and for the hat, how much louder its squares with the
	// noise over them are than the squares alone, and how much louder its
	// shaker noise (`organic`) is, which is what the machine's hat has to
	// make up when it leaves both out.
	var machineSnare = 0.84, machineHat = [1.48, 6.13];
	// The square and the log drum (`x_bass_alt`), set by measurement so
	// that each peaks where the other three kinds do.
	var squareLevel = 0.8, logLevel = 0.6;
	// The wobble's answering voice, set so that it peaks where the open
	// reese does.
	var wobbleAnswer = 0.24;
	// The articulated square's level over the plain one's, a stab's and
	// a held note's: its short front and closing filter peak lower.
	var artLevel = [1, 1.4, 1.1];
	// Dirt (`x_bass_dirt`): its vowels (the first and second formant
	// with the mouth shut, and with it open), how much of the octave
	// below roughens each of the six gestures, how far each gesture's
	// level follows its mouth, and its level.
	var dirtVowels = [[320, 800, 750, 1200], [450, 850, 300, 2300], [700, 1100, 520, 1850], [480, 1350, 850, 1600]];
	var dirtRough = [0, 0, 1, 0.3, 0.3, 0], dirtPulse = [0.2, 0.5, 0, 0.3, 0.3, 0.7], dirtLevel = 0.36;
	// The wobble's score (`x_wobble`; MORE_BASS.md): three figures of two
	// bars, each with a second form for the last two bars of eight, the
	// turnaround. A figure is nine gestures, each [the sixteenth it
	// starts on, of the two bars' 32; how many it lasts; how far the
	// filter opens; 1 where it is an answer, which the FM voice may
	// speak]. Between gestures the filter is shut: the quiet is around
	// the halftime snare, on the 9th and the 25th sixteenth. The same
	// table is in the browser engine (`WOBBLE` in dsp/band.rs).
	var wobNo = [0, 1, 0, 0];
	var wobble = [
		[[0, 6, 1, 0], [10, 2, 0.8, 0], [12, 2, 0.9, 0], [16, 4, 1, 0], [20, 3, 0.9, 0], [26, 2, 0.8, 1], [28, 4, 1, 1], wobNo, wobNo],
		[[0, 6, 1, 0], [10, 2, 0.8, 0], [12, 2, 0.9, 0], [16, 4, 1, 0], [20, 3, 0.9, 0], [26, 2, 0.85, 1],
			[28, 4 / 3, 0.9, 1], [28 + (4 / 3), 4 / 3, 0.95, 1], [28 + (8 / 3), 4 / 3, 1, 1]],
		[[0, 4, 1, 0], [4, 3, 0.85, 0], [10, 6, 1, 0], [16, 2, 0.8, 0], [18, 2, 0.9, 0], [20, 3, 1, 0], [26, 6, 1, 1], wobNo, wobNo],
		[[0, 4, 1, 0], [4, 3, 0.85, 0], [10, 6, 1, 0], [16, 2, 0.8, 0], [18, 2, 0.9, 0], [20, 3, 1, 0],
			[26, 2, 0.9, 1], [28, 2, 0.95, 1], [30, 2, 1, 1]],
		[[0, 7, 1, 0], [10, 2, 0.8, 0], [12, 4, 1, 0], [16, 7, 1, 0], [26, 2, 0.85, 1], [28, 2, 0.9, 1], [30, 2, 0.8, 1], wobNo, wobNo],
		[[0, 7, 1, 0], [10, 2, 0.8, 0], [12, 4, 1, 0], [16, 4, 1, 0], [20, 3, 0.9, 0],
			[26, 4 / 3, 0.9, 1], [26 + (4 / 3), 4 / 3, 0.9, 1], [26 + (8 / 3), 4 / 3, 0.95, 1], [30, 2, 1, 1]]
	];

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

	// The warm grit (`x_warm_crunch`; NEXT_GEN_SOUNDS.md, 1A), for the
	// tonal voices: `warm` crossfades the crunch to another kind of grit.
	// The note is driven into a soft clip that leans to one side (a second
	// harmonic, as tape and valves give) and its top is rolled off, with no
	// held samples and no steps. It is as loud as the crunch is for a quiet
	// note, and like the crunch it is not there at all with Crunch at 0.
	// At 0 it is the crunch. The same sum is `Crunch::warm` in the
	// browser engine.
	warmFn = { |sig, crunch, warm, lowRate = 4000|
		var cc = crunch.clip(0, 1), c = crunchFn.(sig, crunch, lowRate);
		var g = 1 + (cc * 2.8), x = sig * g;
		var w = LeakDC.ar((x + (0.22 * cc * x.squared)).tanh, 0.9995);
		w = LPF.ar(w, cc.linexp(0, 1, 16000, 3800)) * ((1 + (cc * 4)) / ((1 + (cc * 1.2)) * g));
		w = sig + ((w - sig) * (cc * 4).clip(0, 1));
		c + ((w - c) * warm.clip(0, 1));
	};
	// A tonal voice is built twice, by `tonal` below: under its own name
	// with the crunch, the graph it always was, and with a W on its name
	// with the warm grit, which `note` asks for only when the dial is up.
	// (A crossfade inside one SynthDef would run both at rest.)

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
			deep = 0, shape = 0, attack = 0.008, pres = 0, rel = -1, tail = 0|
		// `tail` bends the end of the note down, by a semitone at 1, and
		// never below the lowest note the sub is allowed. At 0 it does nothing.
		var f = (XLine.kr(from.max(lowest), freq.max(lowest), slide.max(0.001))
			* (1 - (tail.clip(0, 1) * 0.06 * EnvGen.kr(Env([0, 0, 1], [dur.max(0.02) * 0.55, (dur.max(0.02) * 0.45) + 0.1], 2))))).max(lowest);
		var env = EnvGen.ar(Env.linen(attack.clip(0.003, 0.2), dur.max(0.02),
			Select.kr(rel < 0, [rel.max(0.01), 0.08 + (deep * 0.14)]), 1, \sine), doneAction: 2);
		var p = pres.clip(0, 1) * f.explin(60, 120, 1, 0.3);
		var sig = (SinOsc.ar(f) * (1 - (p * 0.35))) + (SinOsc.ar(f * 2, 0.6) * 0.15 * tone * (1 - (deep * 0.7)))
			+ (SinOsc.ar(f * 2, 0.6) * 0.9 * p) + (SinOsc.ar(f * 3, 1.3) * 0.45 * p);
		sig = (sig * (1 + tone + (shape * 2))).tanh / (1 + (shape * 0.3));
		sig = LPF.ar(sig, 260) * 0.32;
		Out.ar(out, (sig * env * amp) ! 2);
	}).add;

	// The 808 (`x_808`; "New ground", batch 5, in spec.md), on the bass's
	// strip: a kick whose tail is the bass note. The sequencer gives it a
	// share of the bass's notes in place of the body, with the body's own
	// arguments, and has the kick stand down where it plays. It is the
	// body's tone, note for note (the same sines, drive, low-pass and
	// level), with a kick's front: the pitch falls to the note from two
	// octaves over it in 20 ms, the note starts at once (2 ms, whatever
	// `attack` says), there is a click, and over the body's level it has
	// more that dies away. How much is `front`, which the sequencer sets
	// to 1 where a kick stood down for this note and 0 where there was
	// none:
	//   1  one and a half times the body's level again, dying away as the
	//      kick does (0.26 s, longer with `deep`): the kick's weight on
	//      the note's own pitch. In its first sixteenth it is 3 to 4 dB
	//      over the body and 2 to 5 under the body and the kick together.
	//   0  half as much again for 80 ms: a bass note with a tick. (This
	//      was every 808 at first, and the one landed 3 dB lighter than
	//      the kick and the note it took over from. And the heavy front
	//      on every note gave the sub a kick where no kick had been.)
	// From there it is held for the note's length and falls to three
	// quarters of the body's level by its end: it is never above the body
	// after the front. Nothing under the lowest note the sub is allowed:
	// the fall is from above.
	SynthDef(\sdEight, { |out = 0, freq = 49, from = 49, slide = 0.03, amp = 1, dur = 0.3, tone = 0.3,
			deep = 0, shape = 0, attack = 0.008, pres = 0, rel = -1, tail = 0, front = 0|
		var hold = dur.max(0.02), fr = front.clip(0, 1);
		var f0 = (XLine.kr(from.max(lowest), freq.max(lowest), slide.max(0.001))
			* (1 - (tail.clip(0, 1) * 0.06 * EnvGen.kr(Env([0, 0, 1], [hold * 0.55, (hold * 0.45) + 0.1], 2))))).max(lowest);
		var f = f0 * (4 ** Line.ar(1, 0, 0.02));
		var env = EnvGen.ar(Env.linen(0.002, hold,
			Select.kr(rel < 0, [rel.max(0.01), 0.08 + (deep * 0.14)]), 1, \sine), doneAction: 2);
		var bump = 1 + ((0.5 + fr) * EnvGen.ar(Env([1, 0], [(0.08 + (0.18 * fr)) * (1 + (deep * 1.1 * fr))], -5)));
		var fall = 0.75 + (0.25 * EnvGen.ar(Env([1, 0], [hold + 0.1], -2)));
		var p = pres.clip(0, 1) * f0.explin(60, 120, 1, 0.3);
		var sig = (SinOsc.ar(f) * (1 - (p * 0.35))) + (SinOsc.ar(f * 2, 0.6) * 0.15 * tone * (1 - (deep * 0.7)))
			+ (SinOsc.ar(f * 2, 0.6) * 0.9 * p) + (SinOsc.ar(f * 3, 1.3) * 0.45 * p);
		sig = (sig * (1 + tone + (shape * 2))).tanh / (1 + (shape * 0.3));
		sig = LPF.ar(sig, 260) * 0.32 * bump * fall;
		sig = sig + (HPF.ar(WhiteNoise.ar, 1800) * EnvGen.ar(Env.perc(0.0005, 0.007)) * 0.08 * (1 - (deep * 0.6)));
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
	// `fold` (`x_fold`) bends the wave back on itself before the filter: a
	// sine of the signal, driven up to five and a half times. Where a soft
	// clip flattens, a fold turns over, so the overtones are hollow and
	// nasal and move as the note dies away. It is all above the high-pass
	// below: the sub is the body's and stays a clean tone. At 0 it does
	// nothing.
	SynthDef(\sdGrowl, { |out = 0, freq = 49, from = 49, slide = 0.03, amp = 1, dur = 0.3, attack = 0.008,
			shape = 0.3, open = 0.4, res = 0.2, grit = 0, pulse = 0, pulseHz = 6, pluck = 0, string = 0,
			inharm = 0, tremor = 0, swell = 0, bloom = 0, ghost = 0, fund = 0, tail = 0, fold = 0|
		var hold = dur.max(0.05);
		// The same bend as the body's, so the two stay one note.
		var f = (XLine.kr(from.max(lowest), freq.max(lowest), slide.max(0.001))
			* (1 - (tail.clip(0, 1) * 0.06 * EnvGen.kr(Env([0, 0, 1], [dur.max(0.02) * 0.55, (dur.max(0.02) * 0.45) + 0.1], 2))))).max(lowest);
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
		// (At 0.45 of its level: folded, far more of the note is above the
		// high-pass, and it would be a dial for loudness.)
		sig = sig + ((((sig * (1 + (fold.clip(0, 1) * 4.5))).sin * 0.45) - sig) * fold.clip(0, 1));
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
	// `punch` (`x_kick_punch`) is the house kick: the pitch starts higher
	// and gets down sooner, the drum is up to 30% shorter, the click is
	// louder, and a knock (a tone that falls from 330 to 150 Hz in 30 ms)
	// is added under the click. The note it settles on is the same, so
	// there is no more in the sub, and less of it for less long. At 0 the
	// kick is as it was.
	// `impact` (`x_drop_impact`) is for the one kick on a drop: a thump in
	// the chest, a tone that falls from 180 to 65 Hz in 90 ms, added ahead
	// of the clipper, so the drum's peak is what it always is. (The
	// sequencer also makes that kick longer and its fall deeper, with
	// `decay` and `sweep`; the note it settles on is the same.)
	// (`freq` is the break's: its kick is tuned by the break's pitch.
	// Whatever is asked, the drum settles no lower than it ever did.)
	SynthDef(\sdKick, { |out = 0, amp = 1, freq = 56, sweep = 3.5, decay = 0.26, click = 0.4,
			crunch = 0, deep = 0, punch = 0, impact = 0|
		var pn = punch.clip(0, 1);
		var f = (freq * (1 - (deep * 0.24))).max(lowest * 1.08);
		var fenv = EnvGen.ar(Env([f * sweep * (1 + (pn * 0.9)), f * 1.4, f], [0.016 * (1 - (pn * 0.35)), 0.07 * (1 - (pn * 0.3))], \exp));
		var env = EnvGen.ar(Env.perc(0.001, decay * (1 + (deep * 1.1)) * (1 - (pn * 0.3)), 1, -5), doneAction: 2);
		var sig = SinOsc.ar(fenv, 0.5pi) * env;
		sig = sig + (HPF.ar(WhiteNoise.ar, 1800) * EnvGen.ar(Env.perc(0.0005, 0.007)) * click * 0.4
			* (1 - (deep * 0.6)) * (1 + (pn * 2.5)));
		sig = sig + (SinOsc.ar(XLine.ar(330, 150, 0.03)) * EnvGen.ar(Env.perc(0.0005, 0.035)) * 0.5 * pn);
		sig = sig + (HPF.ar(SinOsc.ar(XLine.ar(180, 65, 0.09)) * EnvGen.ar(Env.perc(0.001, 0.09)), 60) * 0.5 * impact.clip(0, 1));
		sig = (sig * (1.4 + (crunch * 5))).tanh * 0.5;
		sig = crunchFn.(sig, crunch * 0.6, 5000);
		Out.ar(out, (sig * amp) ! 2);
	}).add;

	// Snare / rim. tone 0 is a rimshot (tuned resonators, almost no
	// noise), tone 1 a snare (body and noise). The one-drop uses the rim.
	// `deep` tunes the whole drum down and darkens the noise.
	// `pitch` (the build roll, `x_snare_build`) tunes the rim and the body
	// by that much, 1 for as it is, and the noise by its square root.
	// `machine` (`x_kit`) crossfades to a drum machine's snare: two short
	// tones an octave apart that start at the top of their wave (the hard
	// front), and a burst of bright noise, high-passed and not band-passed.
	// `tone` still says how much of it is noise. Its level was set by
	// measurement, so that the drum peaks where it did. At 0 the drum is
	// as it was.
	SynthDef(\sdSnare, { |out = 0, amp = 1, tone = 0, decay = 0.13, crunch = 0, deep = 0, pitch = 1, machine = 0|
		var pt = pitch.clip(0.5, 2.5), mc = machine.clip(0, 1);
		var tune = (1 - (deep * 0.3)) * pt;
		var hit = EnvGen.ar(Env.perc(0.0003, 0.004));
		var rim = Mix(Ringz.ar(hit * WhiteNoise.ar, [437, 911, 1733, 2690] * tune, [0.035, 0.028, 0.018, 0.01],
			[0.5, 0.35, 0.25, 0.12])) * 0.25;
		var body = SinOsc.ar(XLine.ar(235, 178, 0.05) * tune) * EnvGen.ar(Env.perc(0.001, 0.09)) * 0.5;
		var noise = BPF.ar(WhiteNoise.ar, 3600 * (1 - (deep * 0.45)) * pt.sqrt, 0.9)
			* EnvGen.ar(Env.perc(0.001, decay * (1 + (deep * 0.6)), 1, -5)) * 0.7;
		var mTone = (SinOsc.ar(238 * tune, 0.5pi) * EnvGen.ar(Env.perc(0.0003, 0.09, 1, -6)) * 0.5)
			+ (SinOsc.ar(476 * tune, 0.5pi) * EnvGen.ar(Env.perc(0.0003, 0.045, 1, -6)) * 0.3);
		var mNoise = HPF.ar(WhiteNoise.ar, 2200 * (1 - (deep * 0.45)) * pt.sqrt)
			* EnvGen.ar(Env.perc(0.0003, decay * (1 + (deep * 0.6)), 1, -6)) * 0.5;
		var mach = ((mTone * (1 - (tone * 0.5))) + (mNoise * (0.25 + (0.75 * tone)))) * machineSnare;
		var sig = (rim * (1 - (tone * 0.6))) + ((body + noise) * tone);
		// (By the roots: the two are different sounds, and in a straight
		// line the drum was 3 dB down half way.)
		sig = (sig * (1 - mc).sqrt) + (mach * mc.sqrt);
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
	// `ring` (the break's ride, `x_break`): the squares spread apart, the
	// band opens downward and the note is as long as it is asked to be.
	// `tune` is the break's pitch. At 0 and 1 the hat is as it was.
	// `machine` (`x_kit`) is a drum machine's hat: up to a third shorter
	// and all squares, with no noise over them and none of `organic`'s
	// shaker in it. The squares are much quieter than the shaker, so it is
	// brought up to the level the hat had, by measurement. At 0 the hat is
	// as it was.
	SynthDef(\sdHat, { |out = 0, amp = 1, decay = 0.035, pan = 0.25, crunch = 0, deep = 0, organic = 0,
			phaser = 0, phHz = 4000, ring = 0, tune = 1, machine = 0|
		var mc = machine.clip(0, 1);
		var env = EnvGen.ar(Env.perc(0.0008 + (organic * 0.004 * (1 - mc)), decay * (1 - (0.35 * mc)), 1, -6), doneAction: 2);
		// (The squares follow the pitch; the band they are heard through
		// follows by its square root, or an octave up would be all above
		// hearing.)
		var rg = ring.clip(0, 1), tn = tune.clip(0.25, 4), ts = tn.sqrt, top = SampleRate.ir * 0.45;
		var sq = Mix(Pulse.ar([205.3, 304.4, 369.6, 522.7, 540, 800] * 2.1 * tn * (1 + (rg * [0, 0.11, -0.06, 0.17, 0.29, -0.09])), 0.5)) / 6;
		var metal = HPF.ar(BPF.ar(sq, (9200 * ts * (1 - (0.4 * rg))).min(top), 0.7 + (0.5 * rg)), (6500 * ts * (1 - (0.45 * rg))).min(top))
			+ (HPF.ar(WhiteNoise.ar, 8000 * ts) * 0.12 * (1 - mc));
		var shake = BPF.ar(WhiteNoise.ar, 5200, 0.6) * 0.35;
		// (What the hat's three parts add up to as it was, over what they
		// add up to with the machine's share of the two noises gone: 1
		// with the dial at rest, and the hat as loud all the way along it.)
		var oo = organic * (1 - mc), na = (1 + ((machineHat[0].squared - 1) * (1 - mc).squared)).sqrt;
		var mg = ((((1 - organic) * machineHat[0]).squared + (organic * machineHat[1]).squared)
			/ (((1 - oo) * na).squared + (oo * machineHat[1]).squared)).sqrt;
		var sig = (metal + ((shake - metal) * oo)) * mg;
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

	// ---- the visitors ---------------------------------------------------
	// Four voices that are not in the band. The conductor lets one in for
	// a few bars (a reveal) and they live mostly in the effects: their
	// strips start with the sends up and the fader low (desk.scd).

	// Melodica: a reed. Two pulses and a saw a little apart, a breath of
	// noise, a scoop up into the note and a vibrato that arrives late.
	// `mellow` (`x_melodica_mellow`) takes the synthesizer out of it: the
	// scoop goes, the vibrato is a third of what it was, the first pulse
	// is nearer a square (hollow, where the narrow one buzzes) and
	// quieter, the saw is nearly gone, the band at 2.5 kHz that makes it
	// honk is down, the low-pass comes down to half, the front is slower
	// and the way out longer, and the whole voice is up to 4.4 dB
	// quieter. At 0 it is the melodica it was.
	tonal.add({ |nm, cr| SynthDef(nm.(\sdMelodica), { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, scoop = 0.4, mellow = 0, warm = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1);
		var env = EnvGen.ar(Env([0, 1, 0.8, 0], [0.035 + (0.045 * m), hold, 0.14 + (0.2 * m)], [2, 0, -3]), doneAction: 2);
		var vib = SinOsc.kr(5.2 + Rand(-0.4, 0.4)) * EnvGen.kr(Env([0, 0, 1], [0.18, 0.3])) * 0.006 * (1 - (0.67 * m));
		var f = freq * (1 - (scoop * 0.03 * (1 - m) * EnvGen.kr(Env([1, 0], [0.07], -3)))) * (1 + vib);
		var breath = EnvGen.kr(Env([0.6, 1, 0.9], [0.05, hold]));
		var reed = (Pulse.ar(f, 0.32 + (0.12 * m) + (breath * 0.1 * (1 - m))) * (0.6 - (0.2 * m)))
			+ (Saw.ar(f * 1.003) * (0.3 - (0.25 * m))) + (Pulse.ar(f * 0.997, 0.5) * 0.25);
		var sig = reed + (BPF.ar(WhiteNoise.ar, (f * 3).clip(400, 9000), 0.6) * 0.06 * breath);
		// The box it sounds in.
		sig = BPF.ar(sig, 1100, 1.4) + (BPF.ar(sig, 2500, 0.8) * (0.4 - (0.28 * m))) + (sig * 0.15);
		sig = LPF.ar(HPF.ar(sig, 250), 4200 * (1 - (deep * 0.45)) * (1 - (0.5 * m)));
		sig = cr.(sig * env * amp * (1 - (0.4 * m)) * 0.7, crunch * 0.5, 4500, warm);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add });

	// Hand percussion: a tuned skin (a sine that falls a little, and three
	// modes of the head), a slap, or with `shake` a shaker. Nothing under
	// 140 Hz: it stays out of the sub's way.
	// `mode` is for the clicks and taps (`x_micro`), which play on this
	// strip: 1 is a ping, a tone that dies away in 18 to 55 ms, as a filter
	// rings when it is flicked; 2 is a dry tap, two modes of a block of wood
	// and a tick of noise. Neither has anything under
	// 300 Hz, and neither is crunched. 0 is the hand drum as it was.
	SynthDef(\sdPerc, { |out = 0, freq = 190, amp = 1, decay = 0.18, pan = 0, slap = 0.2, shake = 0, deep = 0, crunch = 0,
			mode = 0|
		var hit = EnvGen.ar(Env.perc(0.0005, 0.006));
		var f = freq * (1 - (deep * 0.2));
		var skin = SinOsc.ar(f * (1 + (EnvGen.ar(Env.perc(0, 0.03)) * 0.35))) * EnvGen.ar(Env.perc(0.001, decay, 1, -5));
		var modes = Mix(Ringz.ar(hit * PinkNoise.ar, f * [1.59, 2.14, 2.65], decay * [0.5, 0.35, 0.25], [0.3, 0.2, 0.12])) * 0.2;
		var sl = HPF.ar(WhiteNoise.ar, 2200) * EnvGen.ar(Env.perc(0.0005, 0.02)) * slap;
		var sh = BPF.ar(WhiteNoise.ar, 6200, 0.5) * EnvGen.ar(Env.perc(0.004, 0.05)) * shake;
		var sig = ((skin + modes + sl) * (1 - shake.clip(0, 1))) + sh;
		// (A cosine under an envelope that is 60 dB down at its end: what a
		// resonator answers one sample with. `Ringz` fed `Impulse.ar(0)` came
		// out twice as loud here as the same sum does in the browser.)
		var mf = freq.clip(300, 9000);
		var ping = SinOsc.ar(mf, 0.5pi) * EnvGen.ar(Env.perc(0, decay, 1, -6.908));
		var tap = (ping + (SinOsc.ar((mf * 2.71).min(12000), 0.5pi) * EnvGen.ar(Env.perc(0, decay * 0.6, 1, -6.908)) * 0.5)
			+ (HPF.ar(WhiteNoise.ar, 3000) * EnvGen.ar(Env.perc(0.0003, 0.004)) * 0.25)) * 0.7;
		var micro = HPF.ar(HPF.ar(Select.ar(mode.clip(1, 2) - 1, [ping, tap]), 300), 300);
		EnvGen.kr(Env.linen(0, decay + 0.3, 0.05), doneAction: 2);
		sig = HPF.ar(sig, 140);
		sig = crunchFn.((sig * amp * 0.5).tanh, crunch, 4000);
		sig = Select.ar(mode > 0.5, [sig, (micro * amp * 0.5).tanh]);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	// Acid / darkpsy squelch voice (`x_seq` on stab, `x_squelch` bursts on perc).
	// Combines a resonant 303-style low-pass saw/pulse core (for deep hypnotic
	// techno sequences) with audio-rate FM sidebands, pitch-LFO chirps, and a
	// dual-bandpass vowel formant morph filter (for forest/darkpsy squelches).
	// Steeply high-passed at 190 Hz so it never crowds the sub.
	SynthDef(\sdAcid, { |out = 0, freq = 220, amp = 1, dur = 0.14, pan = 0, cutoff = 900, res = 0.35,
			accent = 0.4, squelch = 0, fmRatio = 2.76, chirpHz = 28, vowel = 0.5, deep = 0, crunch = 0|
		var hold = dur.max(0.03), sq = squelch.clip(0, 1), dark = 1 - (deep.clip(0, 1) * 0.45);
		var env = EnvGen.ar(Env.perc(0.003, hold + 0.05, 1, -4), doneAction: 2);
		var fEnv = EnvGen.ar(Env.perc(0.002, (hold * 0.85).max(0.03), 1, -5));
		var chEnv = EnvGen.ar(Env.perc(0.002, (hold * 0.7).max(0.025), 1, -4));
		var sweep = Line.kr(1 + (sq * (vowel - 0.5) * 0.55), 1 - (sq * (vowel - 0.5) * 0.35), hold);
		var f = (freq * sweep * (1 + (SinOsc.ar(chirpHz.clip(8, 80)) * sq * 0.18 * chEnv))).clip(120, 6000);
		var saw = (Saw.ar(f) * 0.65) + (Pulse.ar(f * 1.004, 0.38) * 0.35);
		var fm = SinOsc.ar(f, SinOsc.ar(f * fmRatio.clip(0.5, 8)) * (1.2 + (sq * 3.6)) * fEnv);
		var src = ((saw * (1 - (sq * 0.45))) + (fm * sq * 0.85)) * (1.2 + (accent.clip(0, 1) * 1.8) + (sq * 1.4));
		var drv = src.tanh;
		var cut = (cutoff * (0.45 + (fEnv * (1.2 + (accent.clip(0, 1) * 2.6)))) * dark).clip(180, 9500);
		var acid = RLPF.ar(drv, cut, (0.55 - (res.clip(0, 1) * 0.35)).clip(0.18, 0.7));
		var v0 = vowel.clip(0, 1);
		var f1 = ((320 + (520 * v0)) + (fEnv * (380 - (700 * v0)))).clip(240, 1200);
		var f2 = ((950 + (1350 * (1 - v0))) + (fEnv * (900 * (v0 - 0.5)))).clip(650, 3200);
		var form = (BPF.ar(drv, f1, 0.14) * 1.6) + (BPF.ar(drv, f2, 0.12) * 1.3);
		var sig = acid + ((form - acid) * (sq * 0.75));
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 190), 190), (7500 * dark).clip(800, 12000));
		sig = crunchFn.((sig * env * amp * 0.28).tanh, crunch * 0.5, 4200);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	// ---- house ----------------------------------------------------------
	// Five voices for house music, none with a strip of its own (see
	// `stripOf`). There are no samples in this machine, so each is the
	// synthesized stand-in for a sound house takes from a drum machine, a
	// workstation keyboard or a record. Each is asked for by a dial of the
	// Lab's House section and is silent with that dial at 0.

	// The machine's clap (`x_clap_machine`), on the snare's strip. It was
	// the clap until 2026-12-30, when the four pairs of hands of `sdClapO`
	// took its place; it is back as the drum machine's (Eli, 2026-12-31:
	// "realistic claps in general should be used very sparingly"). Three
	// short bursts of band-passed noise 8 ms apart with slight stereo
	// spread, as several pairs of hands not quite together, and then the
	// stereo room tail that dies away over `decay`. Nothing under 400 Hz.
	// `pitch` (the build roll) moves both bands by that much.
	SynthDef(\sdClap, { |out = 0, amp = 1, decay = 0.15, pan = 0, crunch = 0, deep = 0, pitch = 1|
		var dark = (1 - (deep * 0.3)) * pitch.clip(0.5, 2.5), d = decay.max(0.03);
		var nL = WhiteNoise.ar, nR = WhiteNoise.ar;
		var b1 = EnvGen.ar(Env.perc(0.0005, 0.008));
		var b2 = EnvGen.ar(Env([0, 0, 1, 0], [0.008, 0.0005, 0.008], [0, 0, -4]));
		var b3 = EnvGen.ar(Env([0, 0, 1, 0], [0.016, 0.0005, 0.008], [0, 0, -4]));
		var tail = EnvGen.ar(Env([0, 0, 1, 0], [0.024, 0.0005, d], [0, 0, -5]));
		var sigL = (BPF.ar(nL, 1250 * dark, 0.55) * ((b1 * 1.15) + (b2 * 0.85) + b3 + tail) * 1.6)
			+ (BPF.ar(nL, 2600 * dark, 0.9) * tail * 0.35);
		var sigR = (BPF.ar(nR, 1250 * dark, 0.55) * ((b1 * 0.85) + (b2 * 1.15) + b3 + tail) * 1.6)
			+ (BPF.ar(nR, 2600 * dark, 0.9) * tail * 0.35);
		var sig = HPF.ar([sigL, sigR], 400);
		EnvGen.kr(Env.linen(0, 0.035 + d, 0.01), doneAction: 2);
		sig = crunchFn.((sig * amp * 0.9).tanh, crunch, 4200);
		// (`Balance2` is equal power: in the middle each side is 3 dB down.
		// The level puts that back, so that a clap in the middle is as loud
		// as it was built to be, and as the browser engine plays it.)
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// House bass (`x_bass_layer`), on the second bass's strip: a layer
	// over the bass's body, transposed uniformly up an octave for low keys
	// so octave jumps stay octave jumps. Follows `from`/`slide` and `tail`
	// alongside the body. `kind` (`x_bass_kind`):
	//   0  organ: hollow percussive M1-style house organ (strong 1st and
	//      percussively decaying 3rd harmonic, light 2nd/4th, key click)
	//   1  pluck: a saw and a pulse through a resonant low-pass that
	//      snaps shut, the rubbery short bass of tech house
	//   2  reese: three saws ±1.1% apart with subtle upper stereo width
	//      under a low filter, audibly beating even on short notes
	// And two more, which a dial of their own picks (`x_bass_alt`; "New
	// ground", batch 5):
	//   3  square: a square wave under a low-pass, hollow and hard-edged,
	//      that falls in 50 ms to a held level
	//   4  log drum: a struck tone that falls a fourth to its note in 40
	//      ms and dies away, with a woody knock on its front
	// High-passed twice at 85 Hz: the sub is the body's. (And turned
	// over, so that what is left of it from 70 to 160 Hz adds to the body.)
	// `move` (`x_reese_move`) is the reese's filter riding over the note,
	// from 180 Hz up by as much as three and a half octaves and a little
	// more resonant: `shape` 0 opening, 1 closing, 2 one swell, 3 a wobble
	// at `rate` Hz that starts shut. An open filter is a louder reese, so
	// it comes down as it opens, by 5 dB wide open. At 0 the filter
	// follows the note, as it did.
	// `shape` 4 is the wobble's score (`x_wobble`; MORE_BASS.md): the
	// filter plays a written rhythm of two bars in place of a steady
	// wobble. `rate` is then sixteenths a second, `pos` the sixteenth of
	// the eight bars the note starts on and `fig` the figure, so that
	// the rhythm is the bar's and not the note's: a new note under a
	// gesture goes on with it. Each gesture opens fast and closes slower
	// (three tenths and seven), from 190 Hz to between 1.15 and 2.3 kHz
	// by `move`, more resonant than the steady wobble; shut, the reese
	// drops to three tenths, so that the gaps are gaps, and wide open it
	// comes down by 1 dB, to peak where the steady wobble does. With `fm` at 1
	// the answers of the figure are not the reese's: a second voice
	// speaks them, two sines bent by two more (the note's octave bent by
	// the note, and its twelfth by the octave), driven, and high-passed
	// at 220 Hz after the drive.
	// `dirt` (`x_bass_dirt`; Eli, 2027-01-01, of dubstep's bass: "more
	// driven and dirty without being overdriven to static. more
	// complex") puts another voice in the reese's place, one that
	// speaks: two sines, the note and its octave, a hair apart on the
	// two sides and bent by a third at the note, more as its mouth
	// opens; driven to one side; through two formants that move with
	// the mouth and a low-pass for its chest; driven again, with its
	// top taken off at 5.2 kHz so that the drive is grit and not hiss.
	// It takes a fifth of the crunch, for the same reason. `dart` is
	// the note's gesture, which is how the mouth moves: 0 out and part
	// of the way back, 1 a wobble at `drate` Hz, 2 held and slowly
	// opening with the octave below roughening it (the growl), 3
	// opening, 4 closing, 5 a stutter at twice `drate`. `dvow` is the
	// pair of vowels it moves between. At 0 the reese is as it was.
	// `art` (`x_square_art`) is the square articulated: 1 a stab, 2 a
	// held note. It starts in 3 ms and ends in 25, its filter closes
	// from sixteen times the note to five in 30 ms, a stab falls to
	// 22% in 35 ms and a held note to a half in 50, and it takes less
	// of the crunch. At 0 the square is as it was.
	SynthDef(\sdHouseBass, { |out = 0, freq = 98, from = 98, slide = 0.03, amp = 1, dur = 0.2, kind = 0,
			attack = 0.004, deep = 0, crunch = 0, tail = 0, move = 0, shape = 0, rate = 2,
			fig = 0, pos = 0, fm = 0, art = 0, dirt = 0, dart = 0, dvow = 0, drate = 2|
		var hold = dur.max(0.04), dark = 1 - (deep * 0.4), loF = lowest * 2;
		var f = (XLine.kr(from.max(loF), freq.max(loF), slide.max(0.001))
			* (1 - (tail.clip(0, 1) * 0.06 * EnvGen.kr(Env([0, 0, 1], [hold * 0.55, (hold * 0.45) + 0.1], 2))))).max(loF);
		var arted = art > 0;
		var env = EnvGen.ar(Env.linen(Select.kr(arted, [attack.clip(0.002, 0.05), 0.003]), hold,
			Select.kr(arted, [0.05, 0.025]), 1, \sine), doneAction: 2);
		// (It starts at its top: a filter that is opened in a jump rings.)
		var fall = EnvGen.ar(Env([1, 0], [(hold * 0.9).max(0.06)], -4));
		var perc3 = EnvGen.ar(Env([1, 0], [(hold * 0.6).clip(0.035, 0.14)], -5));
		var organ = (((SinOsc.ar(f) * 0.85) + (SinOsc.ar(f * 2, 0.5) * 0.22) + (SinOsc.ar(f * 3, 1.1) * 0.72 * (0.25 + (0.75 * perc3)))
			+ (SinOsc.ar(f * 4) * 0.1)) * (0.65 + (0.35 * fall)))
			+ (BPF.ar(WhiteNoise.ar, 1800, 0.8) * EnvGen.ar(Env.perc(0.0005, 0.008)) * 0.55);
		var pluck = RLPF.ar((Saw.ar(f) * 0.7) + (Pulse.ar(f, 0.45) * 0.4), (f * (1.5 + (9 * fall)) * dark).clip(120, 5000), 0.4)
			* (0.35 + (0.65 * fall));
		var sLo = Saw.ar(f * 0.989), sMid = Saw.ar(f), sHi = Saw.ar(f * 1.011);
		var mv = move.clip(0, 1), ph = Line.kr(0, 1, hold), secs = Line.kr(0, hold + 0.2, hold + 0.2);
		// The score: where the note is in the eight bars, the row of the
		// table that is (the figure, and its turnaround in the last two
		// bars), and what its gestures add up to there, the reese's and
		// the answering voice's.
		var scored = (shape.round >= 4) * (mv > 0), fmOn = fm > 0.5;
		var at = pos + (secs * rate), row = ((fig.round.clip(0, 2) * 2) + (((at / 32).floor % 4) >= 3)), pp = at % 32;
		var gest = 9.collect { |k|
			var g = 4.collect { |j| Select.kr(row, wobble.collect { |r| r[k][j] }) };
			var x = (pp - g[0]) / g[1], in = (x >= 0) * (x < 1);
			var sm = (x / 0.3).min((1 - x) / 0.7).clip(0, 1);
			[sm * sm * (3 - (2 * sm)) * g[2] * in, g[3] * fmOn];
		};
		var rideR = gest.collect { |g| g[0] * (1 - g[1]) }.sum.clip(0, 1);
		var rideF = gest.collect { |g| g[0] * g[1] }.sum.clip(0, 1);
		var ride = Select.kr(shape.round.clip(0, 4), [ph, 1 - ph, (ph * pi).sin, 0.5 - (0.5 * (2pi * rate * secs).cos), rideR]);
		var rCut = Select.kr(mv > 0, [(f * 4.5 * dark).clip(180, 1600),
			Select.kr(scored, [180 * (2 ** (3.5 * mv * ride)), 190 * (2 ** ((2.6 + mv) * rideR))])]);
		var rRq = Select.kr(scored, [0.6 - (0.25 * mv), 0.5 - (0.2 * mv)]);
		var reese = [
			RLPF.ar((sLo * 0.7) + (sMid * 0.5) + (sHi * 0.2), rCut, rRq),
			RLPF.ar((sHi * 0.7) + (sMid * 0.5) + (sLo * 0.2), rCut, rRq)
		] * 0.68 * Select.kr(scored, [1 - (0.45 * mv * ride), (0.3 + (0.7 * rideR.sqrt)) * (1 - (0.1 * rideR))]);
		var fmIdx = 1 + (5 * rideF);
		var answer = HPF.ar((((SinOsc.ar(f * 2, SinOsc.ar(f) * fmIdx) + (SinOsc.ar(f * 3, SinOsc.ar(f * 2) * fmIdx * 0.6) * 0.5))
			* (1.5 + (2 * rideF))).tanh), 220) * Lag.kr(rideF, 0.004) * wobbleAnswer * scored;
		var sqCut = EnvGen.ar(Env([1, 0], [0.03], -4));
		var square = RLPF.ar(Pulse.ar(f, 0.5), Select.kr(arted, [(f * 14 * dark).clip(400, 6000), (f * (5 + (11 * sqCut)) * dark).clip(400, 7000)]), 0.7)
			* Select.ar(art.round.clip(0, 2), [0.45 + (0.55 * EnvGen.ar(Env([1, 0], [0.05], -4))),
				(0.22 + (0.78 * EnvGen.ar(Env([1, 0], [0.035], -4)))) * artLevel[1], (0.5 + (0.5 * EnvGen.ar(Env([1, 0], [0.05], -4)))) * artLevel[2]]);
		var lf = f * (1 + (0.3348 * EnvGen.ar(Env([1, 0], [0.04], -3))));
		var logDrum = (((SinOsc.ar(lf) + (SinOsc.ar(lf * 2, 0.4) * 0.55)) * 1.6).tanh
				* EnvGen.ar(Env([1, 0], [(hold + 0.12).clip(0.12, 0.45)], -4)))
			+ (BPF.ar(WhiteNoise.ar, 1100, 0.5) * EnvGen.ar(Env.perc(0.0005, 0.012)) * 0.6)
			+ (SinOsc.ar(lf * 3.01) * EnvGen.ar(Env.perc(0.0005, 0.03)) * 0.25);
		var dOn = (dirt > 0) * ((kind.round - 2).abs < 0.5), dd = dirt.clip(0, 1), dA = dart.round.clip(0, 5), dSm = { |x| x * x * (3 - (2 * x)) };
		var dM = Select.kr(dA, [
			dSm.((ph / 0.35).min(1)) * (1 - (0.6 * dSm.(((ph - 0.45) / 0.55).clip(0, 1)))),
			0.5 - (0.5 * (2pi * drate * secs).cos),
			0.45 + (0.2 * ph),
			ph * ph,
			(1 - ph) * (1 - ph),
			dSm.(0.5 - (0.5 * (2pi * 2 * drate * secs).cos))]);
		var dV = 4.collect { |j| Select.kr(dvow.round.clip(0, 3), dirtVowels.collect { |v| v[j] }) };
		var dF1 = dV[0] * ((dV[2] / dV[0]) ** dM), dF2 = dV[1] * ((dV[3] / dV[1]) ** dM);
		var dPm = SinOsc.ar(f) * (0.8 + (2.2 * dd)) * (0.3 + (0.7 * dM)) * (1 + (Select.kr(dA, dirtRough) * 0.6 * SinOsc.ar(f * 0.5)));
		var dirty = [0.996, 1.004].collect { |k|
			var car = SinOsc.ar(f * k, dPm) + (SinOsc.ar(f * k * 2, dPm * 0.6) * 0.5);
			var t = (car * (1 + (3 * dd))).tanh, y = LeakDC.ar(t + (0.25 * t * t), 0.995);
			var filt = (BPF.ar(y, dF1, 0.3) * 1.6) + (BPF.ar(y, dF2, 0.2) * 1.2) + (LPF.ar(y, 240 + (500 * dM)) * 0.6);
			LPF.ar((filt * (1.5 + (3.5 * dd))).tanh, 5200 * dark);
		} * (1 - (Select.kr(dA, dirtPulse) * (1 - dM))) * dirtLevel;
		var sig = Select.ar(kind.round.clip(0, 4), [(organ * 0.5) ! 2, (pluck * 0.9) ! 2, ((reese + (answer ! 2)) * (1 - dOn)) + (dirty * dOn),
			(square * squareLevel) ! 2, (logDrum * logLevel) ! 2]);
		sig = HPF.ar(HPF.ar(sig, 85), 85);
		sig = crunchFn.((sig * env * amp * 0.5).tanh, crunch * Select.kr(arted, [Select.kr(dOn, [0.5, 0.2]), 0.15]), 4000);
		// (Turned over: two high-passes at 85 Hz put the layer's lowest
		// octave half a turn ahead of the body's own harmonics there, and
		// the sum was less than the body alone. BUGS.md, 51.)
		Out.ar(out, sig.neg);
	}).add;

	// Machine percussion (`x_machine_perc`), on the hand drums' strip: a
	// drum machine's cowbell, clave and toms. `kind` 0 is the cowbell: two
	// squares a fifth and a bit apart (540 and 800 Hz at the pitch it is
	// given) through a band-pass, with a sharp front and a tail of
	// `decay`. 1 is the clave: one tone that is gone in `decay`, as a
	// struck resonator. 2 is a tom: a sine that falls from a little over
	// half as high again to its note in 60 ms, and a tick of noise.
	// Nothing under 180 Hz.
	SynthDef(\sdMPerc, { |out = 0, freq = 540, amp = 1, decay = 0.2, pan = 0, kind = 0, crunch = 0, deep = 0|
		var k = kind.round.clip(0, 2), d = decay.max(0.005);
		var bell = BPF.ar(Pulse.ar(freq, 0.5) + Pulse.ar(freq * 1.4815, 0.5), (freq * 4.889).min(12000), 0.7)
			* ((EnvGen.ar(Env.perc(0.0005, 0.018, 1, -4)) * 0.7) + (EnvGen.ar(Env.perc(0.0005, d, 1, -5)) * 0.5));
		var clave = SinOsc.ar(freq, 0.5pi) * EnvGen.ar(Env.perc(0, d, 1, -6.908));
		var tom = (SinOsc.ar(freq * (1 + (EnvGen.ar(Env.perc(0, 0.06)) * 0.6))) * EnvGen.ar(Env.perc(0.001, d, 1, -4)))
			+ (HPF.ar(WhiteNoise.ar, 2000) * EnvGen.ar(Env.perc(0.0005, 0.01)) * 0.15);
		var sig = HPF.ar(HPF.ar(Select.ar(k, [bell, clave, tom]), 180), 180);
		EnvGen.kr(Env.linen(0, d + 0.1, 0.05), doneAction: 2);
		sig = crunchFn.((sig * amp * 0.5).tanh, crunch, 4000);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	// Sweep (`x_riser`), on the sigh's strip: noise through a resonant
	// band-pass that climbs from `lo` to `hi` over `dur` while it gets
	// louder, the riser that leads into a return; or with `fall` the other
	// way round, loud and bright at once and then sinking, the crash on the
	// one. The two sides have noise of their own. Nothing under 250 Hz.
	//
	// The pitched riser (`x_pitch_riser`) is a second layer, `pitchMix` of
	// it against `noiseMix` of the noise: two saws a little apart (0.6% at
	// the start, 1.4% at the end) and a sine an octave over them, climbing
	// `octaves` octaves from `rootHz`, faster toward the end, with a
	// vibrato that speeds up from 2 to 10 Hz, through a low-pass that
	// opens from 1.6 to 5 times the note. Nothing under 240 Hz.
	//
	// `impact` (`x_drop_impact`, with `fall`) puts a splash of cymbal on
	// the front of the crash: noise over 4.5 kHz that dies away in a third
	// of a second.
	//
	// With those three at rest it is the sweep it was.
	SynthDef(\sdSweep, { |out = 0, amp = 1, dur = 4, fall = 0, lo = 500, hi = 9000,
			pitchMix = 0, rootHz = 220, octaves = 1, noiseMix = 1, impact = 0|
		var hold = dur.max(0.2), prog = Line.kr(0, 1, hold), down = fall > 0.5;
		var cut = Select.kr(down, [prog.linexp(0, 1, lo, hi), prog.linexp(0, 1, hi, lo)]).clip(200, 12000);
		var lvl = Select.kr(down, [prog.squared, (1 - prog).squared]);
		var env = EnvGen.ar(Env.linen(0.005, hold, 0.03), doneAction: 2);
		var sig = HPF.ar(BPF.ar(WhiteNoise.ar(1 ! 2), cut, 0.38), 250);
		var f = rootHz.clip(120, 880) * (2 ** (octaves.clip(0.5, 2) * (prog ** 1.25)))
			* (1 + (SinOsc.kr(2 + (8 * prog)) * 0.006 * prog));
		var det = 0.006 + (0.008 * prog);
		var top = SinOsc.ar(f * 2) * 0.4;
		var tone = RLPF.ar([Saw.ar(f * (1 - det)) + top, Saw.ar(f * (1 + det)) + top], (f * (1.6 + (3.4 * prog))).clip(200, 9000), 0.45);
		var splash = HPF.ar(WhiteNoise.ar(1 ! 2), 4500) * EnvGen.ar(Env.perc(0.001, 0.35, 1, -4)) * impact.clip(0, 1) * down * 0.5;
		tone = HPF.ar(HPF.ar(tone, 240), 240);
		Out.ar(out, (((sig * noiseMix) + (tone * pitchMix * 0.55)) * lvl * env * amp * 0.6) + (splash * amp));
	}).add;

	// The tonal voices, each twice (see `warmFn`).
	[false, true].do { |w|
		var nm = { |n| if(w) { (n ++ "W").asSymbol } { n } };
		var cr = if(w) { { |sig, crunch, lowRate, warm| warmFn.(sig, crunch, warm, lowRate) } }
			{ { |sig, crunch, lowRate, warm| crunchFn.(sig, crunch, lowRate) } };
		tonal.do { |f| f.(nm, cr) };
	};

	// ---- the next-generation voices (NEXT_GEN_SOUNDS.md) -----------------
	// Newer instruments that stand in for the band's own when a dial of
	// the desk asks. Each is a SynthDef of its own, which `note` below
	// asks for in place of the old one: with the dials at 0 none of them
	// is made a synth of and the band is the band it was. The same
	// instruments are in the browser engine's `dsp/organic.rs`.
	//
	// Every one takes `vel`, how hard the note is played (its level over
	// the band's trim: `note` works it out), and `warm` (`x_warm_crunch`).

	// The lead (`x_lead_voice`): four instruments the melodica's notes can
	// be played on. Each takes the melodica's arguments, with `mellow`, and
	// three of the phrasing's (`x_lead_feel`): `from` and `slide`, the note
	// before and how long the glide from it takes (0 for no glide), and
	// `slur`, 1 for a note joined to the one before, which has no attack
	// of its own. Nothing under 220 Hz. Their levels were set by
	// measurement against the melodica with Mellow at 70% (`leadLevel`,
	// the same numbers as `LEAD_LEVEL` in the browser engine): the reed
	// and the flute, which are held, as loud as it on average; the mallet
	// and the kora, which are struck and die away, peaking 4 dB over it.
	leadLevel = [0.209, 0.115, 0.204, 0.31, 0.3, 0.15, 0.135, 0.09, 0.12, 0.1, 0.1, 0.078, 0.2, 0.115, 0.1, 0.2];
	// And over A4 each is brought up, by so many times an octave: the
	// melodica's three oscillators stay loud as they go up, and these,
	// which are nearer a plain tone, did not.
	leadUp = [1, 0.55, 0.5, 0.45, 0.3, 0.55, 0.4, 0.75, 0.8, 0.6, 0.5, 0.5, 1.6, 0.5, 0.5, 0.5];

	// The reed: one free reed in a box, where the melodica is three
	// oscillators a little apart. A sine whose phase its own pitch bends,
	// the harder the more breath there is, through a soft clip that leans
	// to one side: quiet notes and the ends of notes are nearly a plain
	// tone, loud ones have a reed's edge. A valve's click, air at the
	// reed, a vibrato half the melodica's that comes late, a pitch that
	// sags a few cents as the breath runs out, and three resonances of the
	// box a little apart on the two sides.
	SynthDef(\sdLeadReed, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3), sl = slur.clip(0, 1);
		var att = Select.kr(sl > 0.5, [0.025 + (0.035 * m), 0.012]), rel = 0.16 + (0.14 * m);
		var press = EnvGen.ar(Env([0, 1, 0.85, 0], [att, hold, rel], [2, 0, -3]), doneAction: 2);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var vib = SinOsc.kr(4.4 + Rand(-0.4, 0.4)) * EnvGen.kr(Env([0, 0, 1], [0.28, 0.3])) * 0.0028 * (1 - (0.5 * m));
		var settle = 1 - (0.008 * (1 - sl) * EnvGen.kr(Env([1, 0], [0.035], -3)));
		var sag = 1 - (0.006 * EnvGen.kr(Env([0, 0, 1], [att + hold, rel], 2)));
		var f = glide * settle * sag * (1 + vib);
		var pm = (press * (1 + (LFNoise2.kr(3.8) * 0.04))).max(0);
		var idx = (0.35 + (1.15 * v * (1 - (0.45 * m)))) * (pm ** 1.4);
		var reed = SinOsc.ar(f, (SinOsc.ar(f) * idx) + (SinOsc.ar(f * 2) * idx * 0.22));
		var click = BPF.ar(PinkNoise.ar, 1800, 0.4) * EnvGen.ar(Env.perc(0.001, 0.009)) * 0.18 * (1 - sl);
		var air = BPF.ar(PinkNoise.ar, (freq * 2.5).clip(500, 4500), 0.35) * 0.09 * (pm ** 1.5);
		var sig, b1, b2, b3, mid, side;
		reed = LeakDC.ar(((reed * (1 + (1.4 * pm))) + (0.28 * pm * reed.squared)).tanh, 0.9995);
		sig = ((reed + air) * pm) + click;
		// The box it sounds in, a little wider than a point.
		b1 = BPF.ar(sig, 580, 0.45) * 0.55; b2 = BPF.ar(sig, 1280, 0.55) * 0.45;
		b3 = BPF.ar(sig, 2350, 0.65) * (0.22 * (1 - (0.55 * m)));
		mid = b1 + b2 + b3 + (LPF.ar(sig, 900) * 0.35);
		side = (b2 - b1 - b3) * 0.12;
		sig = LPF.ar(HPF.ar(HPF.ar([mid + side, mid - side], 220), 220), 3200 * (1 - (deep * 0.45)) * (1 - (0.35 * m)));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[0] * ((freq / 440).clip(1, 2.5) ** leadUp[0]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The flute: a bamboo pipe. A plain tone with an octave that comes in
	// as it is blown harder and a faint twelfth, a puff of air on the
	// front, and breath at the note's own pitch that outlasts the tone by
	// 60 ms, some of it rung by a short comb the pipe's length. It starts
	// a little flat, the more the harder it is blown. The air is two
	// noises, one to a side.
	SynthDef(\sdLeadFlute, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3), sl = slur.clip(0, 1);
		var att = Select.kr(sl > 0.5, [0.03 + (0.03 * m), 0.012]), rel = 0.12 + (0.1 * m);
		var press = EnvGen.ar(Env([0, 1, 0.9, 0], [att, hold, rel], [2, 0, -3]));
		var breath = EnvGen.ar(Env([0, 1, 0.9, 0], [att, hold, rel + 0.06], [2, 0, -3]), doneAction: 2);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var vib = SinOsc.kr(4.8 + Rand(-0.4, 0.4)) * EnvGen.kr(Env([0, 0, 1], [0.3, 0.3])) * 0.003 * (1 - (0.5 * m));
		var flat = 1 - (0.0104 * (1 - sl) * v.min(1) * EnvGen.kr(Env([1, 0], [0.055], -3)));
		var f = glide * flat * (1 + (LFNoise2.kr(2.8) * 0.003)) * (1 + vib);
		var ov2 = ((press * v) - 0.35).clip(0, 1) * 0.42 * (1 - (0.4 * m));
		var bore = SinOsc.ar(f) + (SinOsc.ar(f * 2, 0.3) * ov2) + (SinOsc.ar(f * 3, 0.7) * 0.08 * press.squared);
		var n = PinkNoise.ar(1 ! 2), dt = freq.reciprocal.clip(0.0002, 0.01);
		var air = (BPF.ar(n, (freq * 2).clip(600, 6500), 0.22) * EnvGen.ar(Env.perc(0.004, 0.045, 1, -3)) * 0.45 * v * (1 - (sl * 0.7)))
			+ (BPF.ar(n, (freq * 1.02).clip(350, 5000), 0.14) * 0.22 * breath);
		// The pipe rings the air at its own pitch.
		var sig = ((bore * 1.15).tanh * press) + air + CombC.ar(air * 0.18, 0.012, dt, 0.018);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), 5200 * (1 - (deep * 0.45)) * (1 - (0.4 * m)));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[1] * ((freq / 440).clip(1, 2.5) ** leadUp[1]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The mallet: a struck bar, between a kalimba's tine (Mellow at 0) and
	// a rosewood bar (at 1). Five modes, each a cosine under an envelope
	// that is 60 dB down at its end (see `sdPerc` for why not `Ringz`),
	// weighted by where on the bar this note was struck, which is another
	// place every note; high bars are shorter than low ones; a thump of
	// the mallet; the upper modes a little to either side. A mode near the
	// top of what the rate can carry fades out. A slurred note is struck
	// more softly; nothing glides.
	SynthDef(\sdLeadMallet, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3), sl = slur.clip(0, 1);
		var pos = Rand(0.18, 0.44), base = ((hold * 1.6) + 0.35).clip(0.35, 2.2) * ((261.6 / freq.max(180)) ** 0.35);
		var bright = (0.5 + (0.5 * v)) * (1 - (0.5 * sl));
		var bend = 1 + (0.006 * v * EnvGen.ar(Env.perc(0, 0.015)));
		var tine = [1, 2.92, 6.25, 10.8, 15.9], bar = [1, 3.98, 9.25, 14.8, 21.0];
		var modes = Mix(5.collect { |k|
			var fk = freq * (tine[k] + ((bar[k] - tine[k]) * m));
			var top = (((0.45 * SampleRate.ir) - fk) / (0.1 * SampleRate.ir)).clip(0, 1);
			var w = ((k + 1) * pi * pos).sin.abs * [1, 0.5, 0.3, 0.2, 0.12][k] * if(k == 0) { 1 } { bright } * top;
			Pan2.ar(SinOsc.ar(fk * bend, 0.5pi) * EnvGen.ar(Env.perc(0.001, base * [1, 0.34, 0.15, 0.07, 0.035][k], 1, -6.908)) * w,
				(pan + [0, -0.25, 0.25, -0.25, 0.25][k]).clip(-1, 1));
		});
		var hit = ((SinOsc.ar(freq * 1.45, 0.5pi) * EnvGen.ar(Env.perc(0.0003, 0.007)) * 0.14)
			+ (BPF.ar(PinkNoise.ar, (freq * 3.2 * (0.6 + (0.5 * v))).clip(600, 6000), 0.4) * EnvGen.ar(Env.perc(0.0005, 0.006)) * 0.28)) * (1 - (0.6 * sl));
		var sig = modes + Pan2.ar(hit, pan);
		EnvGen.kr(Env.linen(0, 0.001 + base, 0), doneAction: 2);
		sig = sig + (BPF.ar(sig, freq, 0.45) * 0.25);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), (6000 * (1 - (deep * 0.45)) * (1 - (0.4 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[2] * ((freq / 440).clip(1, 2.5) ** leadUp[2]), crunch * 0.5, warm, 4500);
		Out.ar(out, sig * 2.sqrt);
	}).add;

	// The kora: two plucked strings a hair apart, one to either side, and
	// two resonances of a gourd. What plucks a string is its shape as the
	// thumb lets go, a triangle with its corner a part of the way along
	// (at another place every note), and a little noise for the thumb,
	// more of it the harder it plucks. (Noise alone, as the skank's
	// strings have, is a string as loud as its one period of noise
	// happens to be: several dB from note to note.) A slurred note is
	// plucked more softly; nothing glides.
	SynthDef(\sdLeadKora, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3), sl = slur.clip(0, 1);
		var pos = Rand(0.14, 0.32), ring = ((hold * 2) + 0.8).clip(0.8, 3), coef = 0.25 + (0.2 * m);
		var env = EnvGen.ar(Env.linen(0.001, hold.min(1.9), 0.45, 1, -3), doneAction: 2);
		var sig = Mix(2.collect { |c|
			var fs = freq * [1, 1.0018][c];
			var x = ((VarSaw.ar(fs, 0, pos) * 0.5) + (LPF.ar(PinkNoise.ar, 5000) * (0.1 + (0.3 * v)))) * (1 - (0.4 * sl));
			var str = Pluck.ar(x, Impulse.ar(0), 0.03, fs.reciprocal.min(0.03), ring, coef);
			Pan2.ar((BPF.ar(str, 290, 0.45) * 0.35) + (BPF.ar(str, 740, 0.5) * 0.25) + (str * 0.65), (pan + [-0.14, 0.14][c]).clip(-1, 1));
		});
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), 6500 * (1 - (deep * 0.45)) * (1 - (0.35 * m)));
		sig = warmFn.(sig * env * amp * (1 - (0.3 * m)) * leadLevel[3] * ((freq / 440).clip(1, 2.5) ** leadUp[3]), crunch * 0.5, warm, 4500);
		Out.ar(out, sig * 2.sqrt);
	}).add;
	// The synth leads (`x_lead_synth`), for the dance presets, where a
	// reed or a kora is the wrong instrument (Eli, 2026-12-31: "maybe some
	// more 80s synth"). They take the lead's arguments, and are held, so
	// their levels are the reed's kind: as loud as the melodica on
	// average, measured in the browser engine (`SynthLead` in
	// `dsp/organic.rs`, the same sums).

	// Rougher and wider (`x_lead_rough`; Eli, 2026-12-31: "rougher. wider.
	// more."; and of the first of this, which was six times the drive: "i
	// can barely tell"), on any of the synth leads. Each side is driven up
	// to twenty-one times harder into a soft clip, bent to one side (which
	// puts in the octave), and up to seven tenths of it is held at a low
	// sample rate, from 9 kHz down to 3; what differs between the two sides
	// is brought up to five times, and the middle 17 ms late is added to
	// one side and taken from the other (which is gone again when the two
	// are summed). At 0 the lead is as it was.
	// (`less`: by so many dB at full, so that a lead is about as loud rough
	// as it was: measured, one for each lead, as `ROUGH_LESS` in the
	// browser engine.)
	roughFn = { |sig, rough, less = 0|
		var r = rough.clip(0, 1), hold = Impulse.ar(9000 - (6000 * r)), down = (less.neg * r).dbamp;
		var x = sig.collect { |c|
			var a = (c * (1 + (20 * r))).tanh, b = a + (0.6 * r * a.abs);
			Select.ar(r > 0, [c, ((b * (1 - (0.7 * r))) + (Latch.ar(b, hold) * 0.7 * r)) / (1 + (1.2 * r))]);
		};
		var mid = (x[0] + x[1]) * 0.5, side = (x[0] - x[1]) * 0.5 * (1 + (4 * r)), w = DelayN.ar(mid, 0.02, 0.017) * 0.9 * r;
		[mid + side + w, mid - side - w] * down;
	};

	// The saw: two saws a little apart, one more to either side, and a
	// square an octave under (not under a note whose octave under is in
	// the bass), through a resonant low-pass that opens with the note,
	// the wider the harder it is played, and closes part of the way.
	SynthDef(\sdLeadSaw, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), sl = slur.clip(0, 1);
		var att = Select.kr(sl > 0.5, [0.008, 0.004]), rel = 0.14, dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.8, 0], [att, hold, rel], [2, 0, -3]), doneAction: 2);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var vib = SinOsc.kr(5.2 + Rand(-0.3, 0.3)) * EnvGen.kr(Env([0, 0, 1], [0.22, 0.25])) * 0.004 * (1 - (0.5 * m));
		var f = glide * (1 + vib);
		var open = EnvGen.kr(Env([0.3, 1, 0.5], [att + 0.01, 0.3], [0, -3]));
		var cut = (((f * 1.5) + (5200 * v * (1 - (0.5 * m)) * open)) * dark).clip(300, 9000);
		var s1 = Saw.ar(f * 0.996), s2 = Saw.ar(f * 1.004);
		var sub = Pulse.ar(f * 0.5, 0.5) * 0.35 * ((freq - 440) / 220).clip(0, 1);
		var mid = ((s1 + s2) * 0.5) + sub, side = (s1 - s2) * 0.25;
		var sig = RLPF.ar([mid + side, mid - side], cut, 0.5) * env;
		sig = roughFn.(sig, rough, 13.5);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), 9000);
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[4] * ((freq / 440).clip(1, 2.5) ** leadUp[4]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The square: hollow, its width drifting a little, with a quiet one
	// an octave over that is louder the harder the note. Quick on and off.
	SynthDef(\sdLeadSquare, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.9, 0], [0.004, hold, 0.07], [2, 0, -3]), doneAction: 2);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var vib = SinOsc.kr(5.6 + Rand(-0.3, 0.3)) * EnvGen.kr(Env([0, 0, 1], [0.18, 0.25])) * 0.0035 * (1 - (0.5 * m));
		var f = glide * (1 + vib);
		var sig = (Pulse.ar(f, 0.5 + (SinOsc.kr(0.9) * 0.12)) + (Pulse.ar(f * 2.004, 0.5) * 0.18 * v)) * env;
		sig = roughFn.([sig, sig], rough, 1);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), ((freq * 6).clip(1200, 6500) * dark * (1 - (0.4 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[5] * ((freq / 440).clip(1, 2.5) ** leadUp[5]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The FM brass, of the DX kind: two sines a little apart, one to a
	// side, whose phase a third at the same pitch bends, hard at the front
	// and less after, the harder the note the more; and a short bell three
	// and a half times up on the attack, which a slurred note has not.
	SynthDef(\sdLeadFm, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), sl = slur.clip(0, 1);
		var att = Select.kr(sl > 0.5, [0.012, 0.006]), rel = 0.22, dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.75, 0], [att, hold, rel], [2, 0, -3]), doneAction: 2);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var vib = SinOsc.kr(5 + Rand(-0.3, 0.3)) * EnvGen.kr(Env([0, 0, 1], [0.25, 0.25])) * 0.003 * (1 - (0.5 * m));
		var f = glide * (1 + vib);
		var idx = (0.6 + (2.2 * v * (1 - (0.5 * m)))) * EnvGen.ar(Env([0.3, 1, 0.45], [att + 0.02, 0.35], [0, -3]));
		var bell = SinOsc.ar(f * 3.5) * 0.9 * v * EnvGen.ar(Env.perc(0.001, 0.12)) * (1 - sl);
		var bend = (SinOsc.ar(f) * idx) + bell;
		var sig = SinOsc.ar(f * [0.9985, 1.0015], bend) * env;
		sig = roughFn.(sig, rough, 9);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), (6000 * dark * (1 - (0.35 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[6] * ((freq / 440).clip(1, 2.5) ** leadUp[6]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;
	// The rough three (Eli, 2026-12-31: "synth instruments that sound a lot
	// weirder... synth, driven, rough, heavy, ugly").

	// The synced saw: two saws a little apart, each begun again by a clock
	// at the note's pitch while its own pitch starts up to five times over
	// it and falls (the harder the note, the higher), driven into a soft
	// clip. It screams at the front of a note and growls after.
	SynthDef(\sdLeadSync, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0, still = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var env = EnvGen.ar(Env([0, 1, 0.85, 0], [0.006, hold, 0.12], [2, 0, -3]), doneAction: 2);
		var vib = SinOsc.kr(5.2 + Rand(-0.3, 0.3)) * EnvGen.kr(Env([0, 0, 1], [0.22, 0.25])) * 0.004 * (1 - (0.5 * m)) * (1 - still.clip(0, 1));
		var f = glide * (1 + vib), own = 1.5 + (3.5 * v * EnvGen.kr(Env([1, 0.35], [0.4], -3)));
		var y = SyncSaw.ar(f * [1, 1.006], f * [1, 1.006] * own);
		var mid = (y[0] + y[1]) * 0.5, side = (y[0] - y[1]) * 0.3, g = 1.5 + (2.5 * v);
		var sig = ([mid + side, mid - side] * g).tanh * env;
		sig = roughFn.(sig, rough, 4);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), (7000 * dark * (1 - (0.4 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[7] * ((freq / 440).clip(1, 2.5) ** leadUp[7]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The folded sine: a sine and a little of its octave, turned back on
	// itself wherever it goes over the top, the further the harder the
	// note, most just after the front; two a little apart, one to a side.
	SynthDef(\sdLeadFold, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0, still = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var env = EnvGen.ar(Env([0, 1, 0.8, 0], [0.01, hold, 0.18], [2, 0, -3]), doneAction: 2);
		var vib = SinOsc.kr(5 + Rand(-0.3, 0.3)) * EnvGen.kr(Env([0, 0, 1], [0.25, 0.25])) * 0.003 * (1 - (0.5 * m)) * (1 - still.clip(0, 1));
		var f = glide * (1 + vib);
		var amt = (1.5 + (6 * v * (1 - (0.5 * m)))) * EnvGen.ar(Env([0.4, 1, 0.55], [0.03, 0.4], [0, -3]));
		var oct = SinOsc.ar(f * 2.01) * 0.3;
		var sig = ((((SinOsc.ar(f * [1, 1.004]) + oct) * amt).fold2(1)) * 1.5).tanh * env;
		sig = roughFn.(sig, rough, 9);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), (8000 * dark * (1 - (0.4 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[8] * ((freq / 440).clip(1, 2.5) ** leadUp[8]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The ring: a square, and the square times a sine that is not in tune
	// with it (2.414 times its pitch, and half as high again at the front), held at a low sample rate
	// (eight times the note's pitch, 3 to 9 kHz) and driven. Metal.
	SynthDef(\sdLeadRing, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0, still = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var glide = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var env = EnvGen.ar(Env([0, 1, 0.9, 0], [0.004, hold, 0.08], [2, 0, -3]), doneAction: 2);
		var vib = SinOsc.kr(5.6 + Rand(-0.3, 0.3)) * EnvGen.kr(Env([0, 0, 1], [0.18, 0.25])) * 0.0035 * (1 - (0.5 * m)) * (1 - still.clip(0, 1));
		var f = glide * (1 + vib), sq = Pulse.ar(f, 0.5);
		var mix = (sq * 0.5) + (sq * SinOsc.ar(f * 2.414 * (1 + (0.5 * EnvGen.ar(Env([1, 0], [0.08], -4))))) * 1.2);
		// (What the low rate folds down into the bass is taken out again:
		// two more high-passes than the others have.)
		var sig = HPF.ar(HPF.ar((Latch.ar(mix, Impulse.ar((freq * 8).clip(3000, 9000))) * 3).tanh, 220), 220) * env;
		sig = roughFn.([sig, sig], rough, 0);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 220), 220), (7500 * dark * (1 - (0.4 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[9] * ((freq / 440).clip(1, 2.5) ** leadUp[9]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;
	// The weird six (`x_lead_weird`; MORE_CREATIVE_SOUNDS.md, 2A; Eli,
	// 2026-12-31: "synth, driven, rough, heavy, ugly"), over the synth
	// leads when up. None has the steady 5 Hz vibrato of the others. They
	// take the lead's arguments and the rough stage. Nothing under 220 Hz.

	// The chaos horn: two sines a little apart, each bending its own
	// phase by what it last put out (`SinOscFB`), by an amount that
	// swells through the note (the harder the note the further) and falls
	// back as it ends: a dark tone that tears open and closes. A third
	// sine, a fifth over, bent by the first.
	SynthDef(\sdLeadChaos, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.85, 0], [0.008, hold, 0.16], [2, 0, -3]), doneAction: 2);
		var f = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var fb = EnvGen.ar(Env([0.35, (1.35 + (0.55 * v)) * (1 - (0.4 * m)), 0.25], [hold * 0.55, (hold * 0.45) + 0.16], [1, -1]));
		var y = SinOscFB.ar(f * [0.997, 1.003], fb);
		var car = SinOsc.ar(f * 1.5, y[0] * 1.2) * 0.45;
		var sig = ((y + car) * 1.4).tanh * env;
		sig = roughFn.(sig, rough, 8.5);
		sig = LPF.ar(HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220), (6500 * dark).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[10] * ((freq / 440).clip(1, 2.5) ** leadUp[10]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The bowed metal: noise in a band and a clipped saw, pressed on over
	// a twentieth of a second and more, into four narrow resonances that
	// are not harmonics of one another (1, 1.503, 2.756, 4.12 times the
	// note), each at a place of its own between the speakers. The pitch
	// slips a little, as a bow does.
	SynthDef(\sdLeadBowed, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var att = 0.11 - (0.07 * v);
		var env = EnvGen.ar(Env([0, 1, 0.9, 0], [att, hold, 0.25], [2, 0, -3]), doneAction: 2);
		var f = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001)) * (1 + (LFNoise2.kr(2.3) * 0.008));
		var ex = (BPF.ar(PinkNoise.ar, (f * 2.5).min(9000), 0.6) * 2) + ((Saw.ar(f) * 8).clip2(1) * 0.25 * (0.4 + (0.6 * v)));
		var pos = [-0.6, 0.4, -0.3, 0.7], lv = [1, 0.7, 0.5, 0.35];
		var sig = Mix([1, 1.503, 2.756, 4.12].collect { |k, i|
			Pan2.ar(BPF.ar(ex * env, (f * k).min(10000), 0.025) * lv[i] * 6, pos[i]);
		});
		sig = roughFn.(sig, rough, -4);
		sig = LPF.ar(HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220), (7000 * dark * (1 - (0.4 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[11] * ((freq / 440).clip(1, 2.5) ** leadUp[11]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The throat: a synced saw and a square, folded, the harder the note
	// the further, through two narrow bands that move as a mouth does: one
	// to the left from 320 Hz up to 850 and back to 420, one to the right
	// from 1900 down to 950 and up to 2400, that one shaken thirty times a
	// second, which is the gargle.
	SynthDef(\sdLeadThroat, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.85, 0], [0.005, hold, 0.1], [2, 0, -3]), doneAction: 2);
		var f = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var amt = 1.2 + (3.5 * v * (1 - (0.5 * m)));
		var src = ((SyncSaw.ar(f, f * 2.3) + (Pulse.ar(f, 0.5) * 0.6)) * amt).fold2(1);
		var t1 = hold * 0.45, t2 = (hold * 0.55) + 0.1, rq = 0.22 - (0.1 * v);
		var f1 = EnvGen.kr(Env([320, 850, 420], [t1, t2], \exp));
		var f2 = EnvGen.kr(Env([1900, 950, 2400], [t1, t2], \exp)) * (1 + (SinOsc.kr(30) * 0.18));
		var sig = [BPF.ar(src, f1, rq) * 2.2, BPF.ar(src, f2, rq) * 1.6] * env;
		// (Each band mostly to its own side.)
		sig = [sig[0] + (sig[1] * 0.38), sig[1] + (sig[0] * 0.38)];
		sig = roughFn.(sig, rough, 9);
		sig = LPF.ar(HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220), (7000 * dark).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[12] * ((freq / 440).clip(1, 2.5) ** leadUp[12]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The subharmonium: the note, and two more that are pure intervals
	// from it and step to another nine times a second while the note is
	// held (over it a fifth, a fourth, a third, a seventh; the second one
	// two places on in the same four), a little folded, through a low-pass.
	// The chord inside the note changes and the note does not.
	SynthDef(\sdLeadSubharm, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.85, 0], [0.01, hold, 0.14], [2, 0, -3]), doneAction: 2);
		var f = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var k = (Sweep.kr(Impulse.kr(0), 9)).floor, rat = [1.5, 4 / 3, 1.25, 1.75];
		var r1 = Select.kr(k % 4, rat), r2 = Select.kr((k + 2) % 4, rat);
		var a = Saw.ar(f) * 0.6, b = Pulse.ar(f * r1, 0.5) * 0.5, c = Pulse.ar(f * r2, 0.35) * 0.4;
		var x = [((a + b + (c * 0.4)) * (1.1 + (0.9 * v))).fold2(1), ((a + c + (b * 0.4)) * (1.1 + (0.9 * v))).fold2(1)];
		var sig = RLPF.ar(x, ((f * 2) + (3800 * v * (1 - (0.5 * m)))).clip(400, 8000) * dark, 0.6) * env;
		sig = roughFn.(sig, rough, 6);
		sig = LPF.ar(HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220), 9000);
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[13] * ((freq / 440).clip(1, 2.5) ** leadUp[13]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The eski zap: a cold pluck. Its pitch dives from 1.8 times the note
	// to the note in 35 ms; a sine bent by two more that are not in tune
	// with it (1.414 and 2.828 times), hard for 45 ms and hardly after; a
	// click; over in a tenth of a second however long the note. One
	// repeat, 38 ms late and 8 dB down, on the right.
	SynthDef(\sdLeadEski, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.clip(0.04, 0.11), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.5, 0], [0.002, hold, 0.05], [2, -2, -3]));
		var f = freq * XLine.kr(1.8, 1, 0.035);
		var idx = (0.3 + (3.2 * v * (1 - (0.5 * m)) * EnvGen.ar(Env.perc(0.0005, 0.045))));
		var x = SinOsc.ar(f, (SinOsc.ar(f * 1.414) * idx) + (SinOsc.ar(f * 2.828) * idx * 0.5))
			+ (BPF.ar(WhiteNoise.ar, 3200, 0.4) * 1.5 * EnvGen.ar(Env.perc(0.0005, 0.006)));
		var sig;
		x = x * env;
		sig = [x, (x * 0.8) + (DelayN.ar(x, 0.05, 0.038) * 0.4)];
		EnvGen.kr(Env.linen(0, 0.002 + hold + 0.05 + 0.045, 0), doneAction: 2);
		sig = roughFn.(sig, rough, 6);
		sig = LPF.ar(HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220), (8500 * dark).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[14] * ((freq / 440).clip(1, 2.5) ** leadUp[14]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The swarm: five voices that begin on the one note and fan out over
	// the first third of it, to a little under and a little over, a fifth
	// and an octave that are not quite true; each a sine and some of a
	// triangle, the outer four each shimmering at a rate of its own, each
	// at its own place between the speakers.
	SynthDef(\sdLeadSwarm, { |out = 0, freq = 440, amp = 1, dur = 0.5, pan = -0.12, deep = 0, crunch = 0, mellow = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0, rough = 0|
		var hold = dur.max(0.08), m = mellow.clip(0, 1), v = vel.clip(0.25, 1.3).min(1), dark = 1 - (deep * 0.45);
		var env = EnvGen.ar(Env([0, 1, 0.85, 0], [0.03, hold, 0.3], [2, 0, -3]), doneAction: 2);
		var f = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001));
		var fan = EnvGen.kr(Env([0, 1], [hold * 0.35], \sin));
		var pos = [0, -0.75, 0.75, -0.4, 0.4], am = [0, 3.1, 5.3, 8.7, 13.9], lv = [1, 0.8, 0.8, 0.6, 0.4];
		var sig = Mix([1, 0.985, 1.019, 1.498, 2.012].collect { |k, i|
			var fp = f * (1 + ((k - 1) * fan));
			var o = (SinOsc.ar(fp) + (LFTri.ar(fp) * 0.3)) * lv[i] * (1 - (0.35 * (0.5 + (0.5 * SinOsc.kr(am[i]))) * (i > 0).binaryValue));
			Pan2.ar(o, pos[i]);
		}) * 0.4 * (0.6 + (0.4 * v)) * env;
		sig = roughFn.(sig, rough, 9);
		sig = LPF.ar(HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220), (7000 * dark * (1 - (0.4 * m))).min(SampleRate.ir * 0.45));
		sig = warmFn.(sig * amp * (1 - (0.3 * m)) * leadLevel[15] * ((freq / 440).clip(1, 2.5) ** leadUp[15]), crunch * 0.5, warm, 4500);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;
	leadDefs = [\sdLeadReed, \sdLeadFlute, \sdLeadMallet, \sdLeadKora, \sdLeadSaw, \sdLeadSquare, \sdLeadFm, \sdLeadSync, \sdLeadFold, \sdLeadRing,
		\sdLeadChaos, \sdLeadBowed, \sdLeadThroat, \sdLeadSubharm, \sdLeadEski, \sdLeadSwarm];

	// The visitors (NEXT_GEN_SOUNDS.md, batch 2; they had a dial,
	// `x_organic_vox`, until the voices before them were removed):
	// the horn, the sigh, the vocal chop, the siren and the drone. The
	// dial is how much of a note is the newer instrument's: `note` plays
	// both, the old one at the root of what is left and the new one at
	// the root of the dial, and at 1 the new one alone. Each takes its old
	// one's arguments. Their levels were set by measurement against the
	// old ones (`voxLevel`, the same numbers as `VOX_LEVEL` in the browser
	// engine): the horn, the sigh, the chop, the siren, the drone.
	voxLevel = [0.123, 4.2, 1.45, 0.2, 1];

	// The horn: two players, each a sine whose phase its own pitch bends
	// (and its octave a little), by an amount that comes up after the note
	// has begun and goes down as it is held: the note speaks first and the
	// brass comes into it, where a saw through a filter is bright from its
	// first sample. A bell (a band that follows the note, one that does
	// not, the low part plain and a fifth of the whole), some air, the second player 9 to 16 ms
	// behind the first (another amount every note), a little duller, its
	// pitch wandering by a few cents, and the two a little apart. It has
	// the old horn's scoop, late vibrato and fall, and the phrasing's
	// glide (`from`, `slide`, `slur`: see the lead). Nothing under 130 Hz.
	SynthDef(\sdHornO, { |out = 0, freq = 220, amp = 1, dur = 0.5, pan = 0.18, deep = 0, crunch = 0, fall = 0,
			warm = 0, vel = 0.85, from = 0, slide = 0.001, slur = 0|
		var hold = dur.max(0.08), v = vel.clip(0.25, 1.3), sl = slur.clip(0, 1);
		var env = EnvGen.ar(Env([0, 1, 0.75, 0], [Select.kr(sl > 0.5, [0.045, 0.015]), hold, 0.16], [2, -1, -3]));
		var lip = EnvGen.kr(Env([0.15, 1, 0.72, 0.2], [0.075, hold * 0.6, (hold * 0.4) + 0.14], [2, -1, -2]));
		var vib = SinOsc.kr(4.6 + Rand(-0.3, 0.3)) * EnvGen.kr(Env([0, 0, 1], [0.25, 0.35])) * 0.005;
		var drop = 1 - (fall.clip(0, 1) * 0.11 * EnvGen.kr(Env([0, 0, 1], [hold * 0.6, (hold * 0.4) + 0.16], 2)));
		var f = XLine.kr(Select.kr(from > 0, [freq, from]), freq, slide.max(0.001))
			* (1 - (0.02 * (1 - sl) * EnvGen.kr(Env([1, 0], [0.06], -3)))) * (1 + vib) * drop;
		var late = Rand(0.009, 0.016);
		var sig = Mix(2.collect { |c|
			var fp = f * [1, 1 + (LFNoise2.kr(1.9) * 0.004)][c];
			var idx = (0.3 + (3.3 * lip * v)) * (1 - (0.35 * deep)) * [1, 0.85][c];
			var brass = SinOsc.ar(fp, (SinOsc.ar(fp) * idx) + (SinOsc.ar(fp * 2) * idx * 0.18));
			var bell = (BPF.ar(brass, (freq * 2.8).clip(550, 1800), 0.7) * 0.55) + (BPF.ar(brass, 1450, 0.6) * 0.25) + (LPF.ar(brass, 1100) * 0.45) + (brass * 0.2)
				+ (BPF.ar(PinkNoise.ar, (freq * 3.5).clip(600, 4200), 0.5) * 0.05 * lip);
			Pan2.ar(if(c == 0) { bell } { DelayN.ar(bell, 0.02, late) }, (pan + [-0.14, 0.14][c]).clip(-1, 1));
		});
		EnvGen.kr(Env.linen(0, 0.045 + hold + 0.16, 0), doneAction: 2);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 130), 130), 4800);
		sig = warmFn.(sig * env * amp * voxLevel[0], crunch * 0.5, warm, 4500);
		Out.ar(out, sig * 2.sqrt);
	}).add;

	// The sigh: a small choir. Each of the two notes is three voices, to
	// the left, the middle and the right, each with a slow drift of its own
	// (where the old sigh has a steady vibrato) and the unsteadiness of a
	// throat; the voice is a saw with its top taken off, nearer what a
	// throat gives than a bare saw; five formants that move from "ah" to
	// "oo", the second turned over, and breath that grows as the sigh
	// runs out. (Two band-passes side by side cancel between them when
	// they have the same sign. The plan turned every other one over. By
	// the sums of their responses, turning the second over fills the band
	// between the first two by 10 to 13 dB and costs 4 dB between the
	// second and third; turning the fourth over as well only deepens the
	// gaps above. So the second, alone.) Nothing under 200 Hz.
	SynthDef(\sdSighO, { |out = 0, amp = 1, dur = 3, deep = 0, warm = 0, vel = 0.85|
		var freqs = \freqs.ir([196, 293.7]);
		var hold = dur.max(0.5);
		var env = EnvGen.ar(Env([0, 1, 0.7, 0], [hold * 0.35, hold * 0.35, (hold * 0.3) + 0.4], [2, 0, -2]), doneAction: 2);
		var m = Line.kr(0, 1, hold), fall = 1 - (0.02 * m.squared);
		var src = Mix(freqs.collect { |f, j|
			Mix(3.collect { |c|
				var ff = f * fall * (1 + (LFNoise2.kr(0.8 + (0.12 * ((j * 3) + c))) * 0.003)) * (1 + (LFNoise1.kr(28) * 0.0025));
				Pan2.ar(LPF.ar(Saw.ar(ff), (f * 4.5).clip(500, 2200)), [-0.6, 0, 0.6][c]);
			});
		}) * 0.2;
		var x = src + (PinkNoise.ar(1 ! 2) * (0.05 + (0.14 * m.squared)));
		var sig = BPF.ar(x, m.linexp(0, 1, 730, 310), 0.11) - (BPF.ar(x, m.linexp(0, 1, 1180, 780), 0.1) * 0.68)
			+ (BPF.ar(x, m.linexp(0, 1, 2550, 2250), 0.09) * 0.24) + (BPF.ar(x, 3350, 0.08) * 0.1) + (BPF.ar(x, 4200, 0.1) * 0.05);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 200), 200), 4500 * (1 - (deep * 0.4)));
		Out.ar(out, (sig * env * amp * voxLevel[1]).tanh);
	}).add;

	// The vocal chop: the same throat (a saw with its top taken off, a
	// little unsteady), a puff of air on its front as a syllable has, four
	// formants, the second turned over (see the sigh), a little wider on a
	// high note, and a softer cut at both ends. Nothing under 250 Hz.
	SynthDef(\sdVoxO, { |out = 0, freq = 260, amp = 1, dur = 0.15, pan = 0, vowel = 0, scoop = 0.3, deep = 0, crunch = 0,
			warm = 0, vel = 0.85|
		var hold = dur.max(0.04), vw = vowel.round.clip(0, 2), wide = (freq / 260).clip(1, 2).sqrt;
		var env = EnvGen.ar(Env([0, 1, 0.85, 0], [0.008, hold, 0.065], [2, 0, -3]), doneAction: 2);
		var f = freq * (1 - (scoop * 0.12 * EnvGen.kr(Env([1, 0], [0.05], -3)))) * (1 + (LFNoise1.kr(28) * 0.0025));
		var gl = Line.kr(0.94, 1.06, hold);
		var src = LPF.ar(Saw.ar(f), (freq * 4.5).clip(500, 2200)) + (PinkNoise.ar * 0.03);
		var sig = BPF.ar(src, Select.kr(vw, [800, 420, 460]), 0.16 * wide)
			- (BPF.ar(src, Select.kr(vw, [1150, 1900, 820]) * gl, 0.14 * wide) * 0.65)
			+ (BPF.ar(src, Select.kr(vw, [2900, 2600, 2830]), 0.12 * wide) * 0.28) + (BPF.ar(src, 3400, 0.1 * wide) * 0.14);
		sig = sig + (BPF.ar(PinkNoise.ar, 2400, 0.4) * EnvGen.ar(Env.perc(0.001, 0.008)) * 0.18);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 250), 250), 5000 * (1 - (deep * 0.4)));
		sig = warmFn.((sig * env * amp * voxLevel[2]).tanh * 0.6, crunch * 0.5, warm, 4500);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	// The siren: a box of parts. Its sweep is not quite steady (the rate
	// drifts by a few percent) and its corners are rounded; the square and
	// the saw go through a resonant low-pass that follows the pitch and a
	// soft clip that leans to one side; and it is a little quieter at the
	// top of each sweep. Nothing under 150 Hz.
	SynthDef(\sdSirenO, { |out = 0, amp = 1, dur = 2, lo = 520, hi = 1150, rate = 4, shape = 0, fall = 0, warm = 0, vel = 0.85|
		var hold = dur.max(0.2);
		var env = EnvGen.ar(Env.linen(0.01, hold, 0.08), doneAction: 2);
		var r2 = rate * (1 + (LFNoise1.kr(1.7) * 0.035));
		var lfo = Lag.kr(Select.kr(shape.clip(0, 2), [LFTri.kr(r2), LFSaw.kr(r2), (LFPulse.kr(r2, 0, 0.5) * 2) - 1]), 0.004);
		var f = lfo.linexp(-1, 1, lo.clip(200, 3000), hi.clip(200, 4000)) * Line.kr(1, 1 - (fall.clip(0, 1) * 0.5), hold);
		var sig = RLPF.ar(Pulse.ar(f, 0.5) + (Saw.ar(f) * 0.3), (f * 2.4).clip(300, 8000), 0.38);
		sig = LeakDC.ar(((sig * 2.2) + (0.2 * sig.squared)).tanh, 0.9995);
		sig = HPF.ar(HPF.ar(sig, 150), 150) * (1 - (0.18 * ((lfo * 0.5) + 0.5))) * voxLevel[3];
		Out.ar(out, (sig * env * amp) ! 2);
	}).add;

	// The drone: the old one's three pitches, each a pair of tones, with
	// its upper partials no longer at a fixed strength. Each of the two it
	// had, and a third at 4.18 times the pitch, swells and fades on a slow
	// clock of its own (11, 8 and 5 seconds a change), so the colour of
	// the note moves over its length; and the rosin comes and goes.
	// Nothing under 180 Hz.
	SynthDef(\sdDroneO, { |out = 0, amp = 1, dur = 20, deep = 0, warm = 0, vel = 0.85|
		var freqs = \freqs.ir([147, 220, 165]);
		var hold = dur.max(1);
		var env = EnvGen.ar(Env([0, 1, 1, 0], [hold * 0.4, hold * 0.25, (hold * 0.35) + 1.2], [2, 0, -2]), doneAction: 2);
		var sig = Mix(freqs.collect { |f, i|
			var ff = f * (1 + (LFNoise1.kr(0.15 ! 2) * 0.004)) * [1, 1.0035];
			var b = [0.09, 0.13, 0.21].collect { |hz| 1 + (LFNoise2.kr(hz) * 0.8) };
			var tone = SinOsc.ar(ff) + (SinOsc.ar(ff * 2.003) * 0.25 * b[0]) + (SinOsc.ar(ff * 3.011) * 0.1 * b[1]) + (SinOsc.ar(ff * 4.18) * 0.04 * b[2]);
			(tone * [1, 0.8, 0.6][i]) + (BPF.ar(PinkNoise.ar(1 ! 2), f, 0.06) * 2 * (1 + (LFNoise2.kr(0.17) * 0.6)));
		}) * 0.17;
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 180), 180), 3200 * (1 - (0.45 * deep.clip(0, 1))));
		Out.ar(out, sig * env * amp * voxLevel[4]);
	}).add;

	// The keys (NEXT_GEN_SOUNDS.md, batch 3; `x_organic_keys` until the
	// voices before them were removed): the
	// piano, the stab, the skank, the organ (and the pad it plays, which is
	// another instrument here) and the supersaw. The dial works as the
	// visitors' does. Their levels were set by measurement against the old
	// ones (`keysLevel`, the same numbers as `KEYS_LEVEL` in the browser
	// engine): the piano, the stab's saws, its tines, the skank's pulses,
	// its strings, the organ, the pad, the supersaw.
	keysLevel = [1.33, 1.2, 1.26, 0.75, 0.178, 0.9, 1.0, 0.8];

	// The piano: for each note two strings a little apart (as a piano has
	// two or three to a note), each a sine its own pitch bends, hard at
	// the hammer and for 70 ms, then hardly; two partials over them a
	// little sharp, as stiff strings are; a note that dies in two stages,
	// fast and then slow, and sooner the higher it is; the four notes not
	// quite together; a felt hammer's thump in place of the tick; and two
	// resonances of a soundboard. Nothing under 180 Hz.
	SynthDef(\sdPianoO, { |out = 0, amp = 1, decay = 0.4, bright = 0.5, crunch = 0, deep = 0, warm = 0, vel = 0.85|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var dark = 1 - (deep * 0.45), d = decay.max(0.08), v = vel.clip(0.25, 1.3), spread = Rand(0.0004, 0.002);
		var bite = EnvGen.ar(Env.perc(0.001, 0.07, 1, -4)) * (1.2 + (2.2 * bright.clip(0, 1))) * v * dark;
		var sig = Mix(freqs.collect { |f, j|
			var dj = d * ((261.6 / f.max(130)) ** 0.42);
			var env = (EnvGen.ar(Env.perc(0.002, dj * 0.35, 1, -4)) * 0.55) + (EnvGen.ar(Env.perc(0.004, dj * 1.15, 1, -2.5)) * 0.45);
			var str = Mix([1, 1.0011 + (0.0005 * (j % 2))].collect { |r|
				SinOsc.ar(f * r, Rand(0, 2pi) + (SinOsc.ar(f * r) * (bite + 0.25)));
			}) * 0.5;
			var top = (SinOsc.ar(f * 2.004, Rand(0, 2pi)) * 0.3 * EnvGen.ar(Env.perc(0.001, dj * 0.6, 1, -4)))
				+ (SinOsc.ar(f * 3.012, Rand(0, 2pi)) * 0.12 * EnvGen.ar(Env.perc(0.001, dj * 0.4, 1, -4)));
			DelayN.ar(Pan2.ar((str * env) + (top * v), (j - 1.5) * 0.28), 0.01, j * spread);
		}) * 0.16;
		var hammer = ((BPF.ar(PinkNoise.ar, 380, 0.5) * EnvGen.ar(Env.perc(0.0005, 0.011)) * 0.32)
			+ (BPF.ar(PinkNoise.ar, 1750, 0.6) * EnvGen.ar(Env.perc(0.0004, 0.006)) * 0.16)) * v;
		EnvGen.kr(Env.linen(0, 0.02 + (d * 1.6), 0), doneAction: 2);
		sig = sig + hammer;
		sig = sig + ((BPF.ar(sig, 290, 0.6) + BPF.ar(sig, 860, 0.6)) * 0.25);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 180), 180), (9000 * dark).clip(1500, 12000));
		sig = warmFn.(sig * amp * keysLevel[0], crunch, warm, 3600);
		Out.ar(out, sig);
	}).add;

	// The stab. As a synthesizer: the twelve saws no longer start
	// together (each is held back by a part of its own period, another
	// part every note: the old stab's first sample is all twelve at their
	// top), each note is a few cents off in its own way, the four notes
	// are up to 4.5 ms apart, and the sum is driven a little ahead of the
	// filter. As an electric piano (`organic`): the tine goes through a
	// pickup that clips to one side, more the harder it is played, with a
	// felt thump and a ping of the tine at 13.8 times the note that is
	// gone in 18 ms; and the slow wobble in pitch is a third of what it
	// was, with a tremolo from side to side in its place. The metal chord
	// (`fm`) is the old stab's. Nothing under 150 Hz.
	SynthDef(\sdStabO, { |out = 0, amp = 1, cutoff = 1300, res = 0.35, decay = 0.22, detune = 0.006,
			crunch = 0, deep = 0, organic = 0, fm = 0, fmRatio = 2, warm = 0, vel = 0.85|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var dark = 1 - (deep * 0.55), v = vel.clip(0.25, 1.3), spread = Rand(0.0005, 0.0015);
		var env = EnvGen.ar(Env.perc(0.004, decay * (1 + organic), 1, -4));
		var fenv = EnvGen.ar(Env([cutoff * 3.5, cutoff, cutoff * 0.6], [0.05, decay], \exp)) * dark;
		var saws = Mix(freqs.collect { |f, j|
			var fj = f * (1 + Rand(-0.0025, 0.0025));
			var three = [1 - detune, 1 + detune, 1].collect { |r| DelayN.ar(Saw.ar(fj * r), 0.02, ((j * spread) + (Rand(0, 1) / fj)).min(0.02)) };
			[three[0] + (three[2] * 0.5), three[1] + (three[2] * 0.5)];
		});
		var synth = RLPF.ar((saws * 0.18 * 1.35).tanh / 1.35, fenv.clip(100, 12000), res.clip(0.1, 1)) * keysLevel[1];
		var wob = 1 + SinOsc.kr(0.7, Rand(0, 2pi), 0.0012);
		var tine = Mix(freqs.collect { |f, i|
			var mod = SinOsc.ar(f * wob * 7.01) * EnvGen.ar(Env.perc(0.001, 0.05)) * 1.2;
			var body = SinOsc.ar(f * wob * 2) * EnvGen.ar(Env.perc(0.001, 0.3)) * 0.35;
			var ping = SinOsc.ar((f * 13.8).min(SampleRate.ir * 0.4)) * EnvGen.ar(Env.perc(0.0005, 0.018)) * 0.16 * v;
			Pan2.ar(SinOsc.ar(f * wob, mod + body) + ping, (i - 1.5) * 0.3);
		}) * 0.22;
		var g = 1 + (1.5 * v), fmx = fm.clip(0, 1), idx = fmx * 3.2 * EnvGen.ar(Env.perc(0.001, 0.09, 1, -5));
		var metal = HPF.ar(Mix(freqs.collect { |f| SinOsc.ar(f * [0.996, 1.004], SinOsc.ar(f * fmRatio) * idx) }), 150)
			* EnvGen.ar(Env.perc(0.001, (decay * 0.7).max(0.06), 1, -5)) * 0.2;
		var breath = BPF.ar(WhiteNoise.ar, (cutoff * 1.4).clip(200, 9000), 0.45) * EnvGen.ar(Env.perc(0.002, 0.055)) * 0.28;
		var sig;
		tine = LeakDC.ar(((tine * g) + (0.24 * (tine * g).squared)).tanh, 0.9995) / g;
		tine = tine + (BPF.ar(PinkNoise.ar, 450, 0.5) * EnvGen.ar(Env.perc(0.0005, 0.008)) * 0.06 * v);
		tine = LPF.ar(tine, (2400 * dark).clip(200, 12000)) * (1 + (0.22 * SinOsc.kr(2.8, [0, pi]))) * keysLevel[2];
		sig = synth + ((tine - synth) * organic);
		sig = sig + (((metal + breath) - sig) * fmx * 0.85);
		EnvGen.kr(Env.linen(0, 0.03 + (decay * (1 + organic)), 0), doneAction: 2);
		sig = warmFn.(HPF.ar(HPF.ar(sig, 150), 150) * env * amp, crunch, warm, 3200);
		Out.ar(out, sig);
	}).add;

	// The skank. As strings (`organic`): each chop is strummed up or
	// down, at 3.5 to 8.5 ms a string, more or less damped, each another
	// every time; a string is plucked by its shape as the pick lets go (a
	// triangle with its corner a part of the way along) and a little
	// noise, as the kora is; it sounds through a hollow body (bands at 260
	// and 580 Hz, and some of 1.8 kHz); and the four strings are a little
	// apart from side to side. As a synthesizer: the pulses do not start
	// together, and a filter snaps shut over them in 35 ms. The metal
	// chord (`fm`) is the old skank's. Nothing under 300 Hz.
	SynthDef(\sdSkankO, { |out = 0, amp = 1, decay = 0.06, bright = 2600, pan = -0.25,
			crunch = 0, deep = 0, organic = 0, fm = 0, fmRatio = 2, warm = 0, vel = 0.85|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var dark = 1 - (deep * 0.5), v = vel.clip(0.25, 1.3);
		var env = EnvGen.ar(Env.linen(0.002, 0.025 + (organic * 0.04), decay, 1, -4));
		var up = Rand(0, 1) < 0.5, gap = Rand(0.0035, 0.0085), coef = Rand(0.36, 0.54), pos = Rand(0.12, 0.3);
		var synth = Mix(freqs.collect { |f, j|
			Pan2.ar(DelayN.ar(Pulse.ar(f, 0.28) + LFTri.ar(f * 2, 0, 0.4), 0.02, (Rand(0, 1) / f).min(0.02)), (pan + ((j - 1.5) * 0.12)).clip(-1, 1));
		}) * 0.17;
		var pluck = Mix(freqs.collect { |f, i|
			var k = (up * (3 - i)) + ((1 - up) * i);
			var x = (VarSaw.ar(f, 0, pos) * 0.5) + (LPF.ar(PinkNoise.ar, 5000) * (0.1 + (0.3 * v)));
			var str = Pluck.ar(x, DelayN.ar(Impulse.ar(0), 0.03, k * gap), 0.05, f.reciprocal, 0.35, coef);
			Pan2.ar(str, (pan + ((i - 1.5) * 0.12)).clip(-1, 1));
		}) * 0.5;
		var fmx = fm.clip(0, 1), sig;
		var metal = Mix(SinOsc.ar(freqs, SinOsc.ar(freqs * fmRatio) * fmx * 2.4 * EnvGen.ar(Env.perc(0.001, 0.04, 1, -5)))) * 0.12;
		synth = LPF.ar(synth, XLine.ar(3800, 1600, 0.035)) * keysLevel[3];
		pluck = (pluck + (BPF.ar(pluck, 260, 0.5) * 0.5) + (BPF.ar(pluck, 580, 0.5) * 0.4) + (BPF.ar(pluck, 1800, 0.7) * 0.2)) * keysLevel[4];
		sig = synth + ((pluck - synth) * organic);
		sig = sig + ((Pan2.ar(metal, pan) - sig) * fmx * 0.4);
		EnvGen.kr(Env.linen(0, 0.03 + (organic * 0.04) + decay, 0), doneAction: 2);
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 300), 300), (bright * dark).clip(200, 12000));
		sig = warmFn.(sig * env * amp, crunch, warm, 3600);
		Out.ar(out, sig * 2.sqrt);
	}).add;

	// The organ, for the bubble: the old one's drawbars, each wheel
	// turning where it happens to be when the key goes down (the old
	// organ's fifteen sines all start at nought); the third harmonic
	// struck and gone in 35 ms, as a tonewheel organ's percussion is; a
	// click of two bands in place of the hiss; and the upper drawbars
	// through a rotating horn, a tremolo at 5.8 Hz from side to side with
	// a little vibrato. Nothing under 260 Hz.
	SynthDef(\sdOrganO, { |out = 0, amp = 1, dur = 0.08, pan = 0.3, crunch = 0, deep = 0, organic = 0, attack = 0.004, rel = 0.035,
			warm = 0, vel = 0.85|
		var freqs = \freqs.ir([220, 261.6, 329.6]);
		var env = EnvGen.ar(Env.linen(attack.max(0.001), dur.max(0.02), rel.max(0.005), 1, \sine), doneAction: 2);
		var upper = 1 - (organic * 0.85), v = vel.clip(0.25, 1.3);
		var rot = SinOsc.kr(5.8, [0, pi]), vib = 1 + (SinOsc.kr(5.8, 0.5pi) * 0.0015);
		var low = Mix(freqs.collect { |f| Mix(SinOsc.ar(f * [1, 2], { Rand(0, 2pi) } ! 2, [1, 0.55])) });
		var high = Mix(freqs.collect { |f| Mix(SinOsc.ar(f * [3, 4, 6] * vib, { Rand(0, 2pi) } ! 3, [0.4, 0.2, 0.08] * upper)) });
		var perc = Mix(freqs.collect { |f| SinOsc.ar(f * 3, Rand(0, 2pi)) }) * EnvGen.ar(Env.perc(0.001, 0.035, 1, -5)) * 0.35 * v;
		var click = (BPF.ar(PinkNoise.ar, 850, 0.6) + (HPF.ar(WhiteNoise.ar, 2600) * 0.4)) * EnvGen.ar(Env.perc(0.0005, 0.003)) * 0.5 * v;
		var sig = ((low + perc + click) ! 2) + (high * (1 + (0.3 * rot)));
		sig = LPF.ar(HPF.ar(HPF.ar(sig * 0.07, 260), 260), 3200 * (1 - (deep * 0.5)));
		sig = warmFn.(sig * env * amp * keysLevel[5], crunch, warm, 3600);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The pad (`x_pad`), which the old organ plays held: here an
	// instrument of its own. Five harmonics a note, each swelling and
	// fading on a slow clock of its own, so the chord's colour moves while
	// it is held; each note a pair a quarter of a percent apart on the two
	// sides; a bed of air at twice the note; and a low-pass that opens
	// over the front and closes on the way out. `note` asks for it where
	// the organ's front is 0.15 s or more. Nothing under 260 Hz.
	SynthDef(\sdPadO, { |out = 0, amp = 1, dur = 0.08, pan = 0.3, crunch = 0, deep = 0, organic = 0, attack = 0.004, rel = 0.035,
			warm = 0, vel = 0.85|
		var freqs = \freqs.ir([220, 261.6, 329.6]);
		var a = attack.max(0.001), hold = dur.max(0.02), r = rel.max(0.005);
		var env = EnvGen.ar(Env.linen(a, hold, r, 1, \sine), doneAction: 2);
		var upper = 1 - (organic * 0.6);
		var open = EnvGen.kr(Env([900, 2600, 2600, 1100], [a, hold, r], [2, 0, -2])) * (1 - (deep * 0.5));
		var sig = Mix(freqs.collect { |f, j|
			var ff = f * [0.9975, 1.0025];
			var tone = Mix(5.collect { |k|
				SinOsc.ar(ff * (k + 1), { Rand(0, 2pi) } ! 2) * [1, 0.5, 0.34 * upper, 0.2 * upper, 0.12 * upper][k]
					* (1 + (LFNoise2.kr([0.11, 0.15, 0.19, 0.23, 0.27][k]) * [0.25, 0.6, 0.8, 0.8, 0.8][k]));
			});
			tone + (BPF.ar(PinkNoise.ar(1 ! 2), (f * 2).clip(300, 6000), 0.25) * 0.06);
		}) * 0.07;
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 260), 260), open.clip(300, 8000));
		sig = warmFn.(sig * env * amp * keysLevel[6], crunch, warm, 3600);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The supersaw: the old one, with each saw held back by another part
	// of its period every note (the old one's 28 start in the same pattern
	// every time, so every pluck of an arpeggio has the same front), each
	// note's pitch drifting by a cent or two while a pad is held, and the
	// sum driven a little ahead of the filter. Nothing under 180 Hz.
	SynthDef(\sdSuperO, { |out = 0, amp = 1, attack = 0.004, dur = 0, rel = 0.3, cutoff = 2400, cutTo = 2400,
			pluck = 0, detune = 1, pan = 0, crunch = 0, deep = 0, warm = 0, vel = 0.85|
		var freqs = \freqs.ir([220, 261.6, 329.6, 392]);
		var dark = 1 - (deep * 0.5), a = attack.max(0.002), hold = dur.max(0), r = rel.max(0.02);
		var env = EnvGen.ar(Env([0, 1, 1, 0], [a, hold, r], [\sin, \lin, -3]), doneAction: 2);
		var fEnv = EnvGen.ar(Env.perc(0.002, (r * 0.5).clip(0.04, 0.4), 1, -4));
		var offs = [-1, -0.57, -0.18, 0, 0.18, 0.57, 1], pans = [-0.9, 0.6, -0.3, 0, 0.3, -0.6, 0.9], less = [1, 0.86, 0.72, 0.93];
		var held = hold > 0.5;
		var sig = Mix(freqs.collect { |f, j|
			var drift = 1 + (LFNoise1.kr(0.4) * 0.0015 * held);
			Mix(7.collect { |k|
				var fk = f * (1 + (offs[k] * 0.0175 * detune * less[j]));
				var g = (pans[k] + 1) * 0.25pi;
				DelayN.ar(Saw.ar(fk * drift), 0.02, (Rand(0, 1) / fk).min(0.02)) * [g.cos, g.sin];
			});
		});
		var cut = (XLine.kr(cutoff.max(100), cutTo.max(100), a + hold) * (1 + (pluck.clip(0, 1) * 3 * fEnv)) * dark).clip(150, 14000);
		sig = RLPF.ar((sig * 0.13).tanh / 0.13, cut, 0.6);
		sig = HPF.ar(HPF.ar(sig, 180), 180);
		sig = warmFn.(sig * env * amp * 0.1 * keysLevel[7], crunch, warm, 3600);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan));
	}).add;

	// The drums (NEXT_GEN_SOUNDS.md, batch 4; `x_organic_drums` until the
	// dial was removed): the
	// snare, the hat, the clap, the hand drums and the crash. The kick is
	// not among them. The dial works as the visitors' does, and less of it
	// reaches a drum the more that drum is a machine's (`x_kit`): a drum
	// machine is the same every time, and is meant to be. Their levels
	// were set by measurement against the old ones (`drumLevel`, the same
	// numbers as `DRUM_LEVEL` in the browser engine): the snare, its
	// wires, the hat's squares and bronze, the clap, the hand drum, the shaker, the crash.
	drumLevel = [1, 1, 0.72, 1, 1, 1.41, 0.4];

	// The snare: the old one struck at another place every time (its four
	// rim modes up to 1.5% off and weighted by where the stick lands), a
	// body that starts higher the harder it is hit, and in place of a band
	// of noise the wires under the drum: they answer 2.5 ms after the
	// stick, snap and settle, a band at 1.9 kHz and a sizzle over 5.2 kHz
	// that buzzes at 180 Hz for its first 25 ms, a little wider than the
	// drum. Its `tone` is the old one's.
	SynthDef(\sdSnareO, { |out = 0, amp = 1, tone = 0, decay = 0.13, crunch = 0, deep = 0, pitch = 1, machine = 0, warm = 0, vel = 0.85|
		var pt = pitch.clip(0.5, 2.5), tune = (1 - (deep * 0.3)) * pt, dk = (1 - (deep * 0.45)) * pt.sqrt;
		var hard = ((vel - 0.5) * 2).clip(0, 1), pos = Rand(0.15, 0.45), d = decay * (1 + (deep * 0.6));
		var hit = EnvGen.ar(Env.perc(0.0003, 0.004));
		var rim = Mix(4.collect { |j|
			Ringz.ar(hit * WhiteNoise.ar, [437, 911, 1733, 2690][j] * tune * (1 + Rand(-0.015, 0.015)), [0.035, 0.028, 0.018, 0.01][j],
				[0.5, 0.35, 0.25, 0.12][j] * (0.55 + (0.45 * ((j + 1) * pi * pos).sin.abs)));
		}) * 0.25;
		var body = SinOsc.ar(XLine.ar(235 + (35 * hard), 178, 0.045) * tune) * EnvGen.ar(Env.perc(0.001, 0.09)) * 0.5;
		// (The wires fall to a fifth and are gone in 0.85 of the decay: they
		// fell to a third over 1.2 of it until 2026-12-30, and Eli heard "a
		// burst of bright noise". As long as the old snare's band of noise.)
		var wenv = EnvGen.ar(Env([0, 0, 1, 0.2, 0], [0.0025, 0.004, d * 0.25, d * 0.6], [0, 2, -2, -4]));
		var n0 = WhiteNoise.ar, n1 = WhiteNoise.ar * 0.12, buzz = 1 + (SinOsc.ar(180) * EnvGen.ar(Env.perc(0, 0.025)) * 0.5);
		var wires = [n0 + n1, n0 - n1].collect { |n| (BPF.ar(n, 1900 * dk, 0.45) * 1.2) + (HPF.ar(n, (5200 * dk).min(SampleRate.ir * 0.45)) * 0.35 * buzz) } * wenv * drumLevel[1];
		var sig = (rim * (1 - (tone * 0.6))) + ((body + wires) * tone);
		DetectSilence.ar(Mix(sig) + EnvGen.ar(Env.perc(0, 0.4)), 0.0001, 0.05, 2);
		sig = crunchFn.((sig * amp * 0.9 * drumLevel[0]).tanh, crunch, 3600);
		Out.ar(out, sig);
	}).add;

	// The hat: the old one's six squares, no longer starting together (a
	// run of sixteenths was the same hit sixteen times), each hit up to 7%
	// longer or shorter and 1% sharp or flat; three pairs of sines, one
	// bending the other's phase, under them for bronze (hard at the stick,
	// less as it rings); brighter the harder it is hit; and on a ride
	// (`ring`) the ping of its bell and the stick's tip. The shaker
	// (`organic`) and the phaser are the old hat's.
	SynthDef(\sdHatO, { |out = 0, amp = 1, decay = 0.035, pan = 0.25, crunch = 0, deep = 0, organic = 0,
			phaser = 0, phHz = 4000, ring = 0, tune = 1, machine = 0, warm = 0, vel = 0.85|
		var v = vel.clip(0.25, 1.3), d = decay * Rand(0.93, 1.07);
		var env = EnvGen.ar(Env.perc(0.0008 + (organic * 0.004), d, 1, -6), doneAction: 2);
		var rg = ring.clip(0, 1), tn = tune.clip(0.25, 4) * Rand(0.99, 1.01), ts = tn.sqrt, top = SampleRate.ir * 0.45;
		var sq = Mix(6.collect { |j|
			var f = [205.3, 304.4, 369.6, 522.7, 540, 800][j] * 2.1 * tn * (1 + (rg * [0, 0.11, -0.06, 0.17, 0.29, -0.09][j]));
			DelayN.ar(Pulse.ar(f, 0.5), 0.01, (Rand(0, 1) / f).min(0.01));
		}) / 6;
		var idx = 0.9 + (1.9 * EnvGen.ar(Env.perc(0, 0.02)));
		var bronze = Mix(3.collect { |j| SinOsc.ar([587, 1140, 2310][j] * 2 * tn, SinOsc.ar([830, 1974, 3765][j] * 2 * tn) * idx) }) / 3;
		var metal = HPF.ar(BPF.ar((sq + (bronze * 0.25)) * drumLevel[2], (9200 * ts * (1 - (0.4 * rg))).min(top), 0.7 + (0.5 * rg)), (6500 * ts * (1 - (0.45 * rg))).min(top))
			+ (HPF.ar(WhiteNoise.ar, (8000 * ts).min(top)) * 0.12);
		var shake = BPF.ar(WhiteNoise.ar, 5200, 0.6) * 0.35;
		var ride = ((SinOsc.ar((2950 * tn).min(top)) * EnvGen.ar(Env.perc(0.001, 0.09)) * 0.012)
			+ (BPF.ar(WhiteNoise.ar, 4200, 0.3) * EnvGen.ar(Env.perc(0.0003, 0.003)) * 0.05)) * (rg > 0.3) * v;
		var sig = metal + ((shake - metal) * organic);
		sig = LPF.ar(sig, (deep.linexp(0, 1, 16000, 3800) * (0.7 + (0.45 * v))).min(18000)) + ride;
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

	// The clap: four pairs of hands, each landing 5 to 11 ms after the one
	// before (another gap every time: the old clap's three bursts are 8 ms
	// apart, always), each in a band of its own and a place of its own
	// from side to side; a thump of cupped palms at 680 Hz; and the old
	// clap's room after the last of them. Nothing under 400 Hz.
	SynthDef(\sdClapO, { |out = 0, amp = 1, decay = 0.15, pan = 0, crunch = 0, deep = 0, pitch = 1, warm = 0, vel = 0.85|
		var dark = (1 - (deep * 0.3)) * pitch.clip(0.5, 2.5), d = decay.max(0.03);
		var t2 = Rand(0.006, 0.011), t3 = t2 + Rand(0.006, 0.011), t4 = t3 + Rand(0.005, 0.01), at = [0, t2, t3, t4];
		var hands = Mix(4.collect { |k|
			var b = if(k == 0) { EnvGen.ar(Env.perc(0.0005, 0.008)) } { EnvGen.ar(Env([0, 0, 1, 0], [at[k], 0.0005, 0.008], [0, 0, -4])) };
			Pan2.ar(BPF.ar(WhiteNoise.ar, [1050, 1320, 1580, 1220][k] * dark, 0.55) * b * 1.6, [-0.3, 0.25, -0.1, 0.35][k]);
		});
		var tail = EnvGen.ar(Env([0, 0, 1, 0], [t4 + 0.003, 0.0005, d], [0, 0, -5]));
		var n = WhiteNoise.ar(1 ! 2);
		var room = ((BPF.ar(n, 1250 * dark, 0.55) * 1.6) + (BPF.ar(n, 2600 * dark, 0.9) * 0.35)) * tail;
		var palm = BPF.ar(PinkNoise.ar, 680 * dark, 0.6) * EnvGen.ar(Env.perc(0.001, 0.016)) * 0.28;
		var sig = HPF.ar((hands * 2.sqrt) + room + palm, 400);
		EnvGen.kr(Env.linen(0, 0.045 + d, 0.01), doneAction: 2);
		sig = crunchFn.((sig * amp * 0.9 * drumLevel[3]).tanh, crunch, 4200);
		Out.ar(out, Balance2.ar(sig[0], sig[1], pan, 2.sqrt));
	}).add;

	// The hand drum: the old skin, bent further the harder it is hit and
	// struck at another place every time, in a wooden shell (a band of the
	// hit's own noise at 245 Hz, and a tone a little over the skin's that
	// is gone sooner). And the shaker (`shake`): four grains 7 to 9 ms
	// apart, each in a band of its own, as beads fall, where the old one
	// is a single puff. The clicks and taps (`mode`) are not its: `note`
	// keeps those on the old voice. Nothing under 140 Hz.
	SynthDef(\sdPercO, { |out = 0, freq = 190, amp = 1, decay = 0.18, pan = 0, slap = 0.2, shake = 0, deep = 0, crunch = 0,
			mode = 0, warm = 0, vel = 0.85|
		var hard = ((vel - 0.5) * 2).clip(0, 1), pos = Rand(0.15, 0.45);
		var hit = EnvGen.ar(Env.perc(0.0005, 0.006)), pn = PinkNoise.ar;
		var f = freq * (1 - (deep * 0.2));
		var skin = SinOsc.ar(f * (1 + (EnvGen.ar(Env.perc(0, 0.03)) * (0.25 + (0.27 * hard))))) * EnvGen.ar(Env.perc(0.001, decay, 1, -5));
		var modes = Mix(3.collect { |j|
			Ringz.ar(hit * pn, f * [1.59, 2.14, 2.65][j], decay * [0.5, 0.35, 0.25][j], [0.3, 0.2, 0.12][j] * (0.55 + (0.45 * ((j + 1) * pi * pos).sin.abs)));
		}) * 0.2;
		var shell = (BPF.ar(hit * pn, 245 * (1 - (deep * 0.2)), 0.18) * 1.5)
			+ (SinOsc.ar(f * 1.18, 0.5pi) * EnvGen.ar(Env.perc(0.001, decay * 0.5, 1, -6.908)) * 0.12);
		var sl = HPF.ar(WhiteNoise.ar, 2200) * EnvGen.ar(Env.perc(0.0005, 0.02)) * slap;
		var sh = Mix(4.collect { |k|
			var at = ([0, 0.007, 0.015, 0.024][k] + if(k == 0) { 0 } { Rand(-0.002, 0.002) });
			BPF.ar(WhiteNoise.ar, [4800, 6200, 7400, 5600][k], 0.5) * EnvGen.ar(Env([0, 0, 1, 0], [at, 0.003, Rand(0.018, 0.026)], [0, 0, -4]));
		}) * 0.55 * shake * drumLevel[5];
		var sig = ((skin + modes + shell + sl) * (1 - shake.clip(0, 1)) * drumLevel[4]) + sh;
		EnvGen.kr(Env.linen(0, decay + 0.3, 0.05), doneAction: 2);
		sig = HPF.ar(HPF.ar(sig, 140), 140);
		sig = crunchFn.((sig * amp * 0.5).tanh, crunch, 4000);
		Out.ar(out, Pan2.ar(sig, pan));
	}).add;

	// The crash (the sweep with `fall` and `impact`, on a drop): the old
	// one is noise over 4.5 kHz. This is a layer under it, played with it
	// and not in its place: four tones of a cymbal (1.42, 2.18, 3.49 and
	// 5.32 kHz, none a harmonic of another), each bent by a sine that is
	// no harmonic of it, hard at first, dying over 0.45 to 0.85 s, spread
	// from side to side. Nothing under 600 Hz.
	SynthDef(\sdCrashO, { |out = 0, amp = 1, dur = 4, fall = 0, lo = 500, hi = 9000,
			pitchMix = 0, rootHz = 220, octaves = 1, noiseMix = 1, impact = 0, warm = 0, vel = 0.85|
		var idx = 0.9 + (1.9 * EnvGen.ar(Env.perc(0, 0.05)));
		var sig = Mix(4.collect { |k|
			var f = [1420, 2180, 3490, 5320][k];
			Pan2.ar(SinOsc.ar(f, SinOsc.ar(f * 1.414) * idx) * EnvGen.ar(Env.perc(0.001, [0.85, 0.7, 0.55, 0.45][k], 1, -4)), [-0.5, 0.4, -0.2, 0.6][k]);
		});
		EnvGen.kr(Env.linen(0, 0.9, 0.01), doneAction: 2);
		Out.ar(out, HPF.ar(HPF.ar(sig, 600), 600) * impact.clip(0, 1) * amp * drumLevel[6]);
	}).add;
	// The voices of this section that play a voice of the band: all of a
	// visitor's, a key's or a clap's notes (the voices they took over from
	// were removed on 2026-12-30, Eli: "just remove the old ones").
	orgDefs = (horn: \sdHornO, sigh: \sdSighO, vox: \sdVoxO, siren: \sdSirenO, drone: \sdDroneO,
		snare: \sdSnareO, hat: \sdHatO, clap: \sdClapO, perc: \sdPercO,
		piano: \sdPianoO, stab: \sdStabO, skank: \sdSkankO, organ: \sdOrganO,
		super: \sdSuperO, superPad: \sdSuperO);

	// How hard a note is played, for the newer voices: its level over the
	// band's trim.
	velOf = { |args|
		var i = args.indexOf(\amp);
		((if(i.isNil) { 1 } { args[i + 1] }) / ((ctx[\deskGet] !? { |g| g.(\band_trim) }) ? -8).dbamp.max(0.01)).clip(0.25, 1.3);
	};
	// An argument of a note, or what it is when it is not given.
	argOf = { |args, key, rest| var i = args.indexOf(key); if(i.isNil) { rest } { args[i + 1] } };
	// A note's arguments without the phrasing's glide.
	noGlide = { |args|
		if(args.includes(\slur)) { args.clump(2).reject { |kv| [\from, \slide, \slur].includes(kv[0]) }.flatten(1) } { args };
	};
	// A note's arguments at `g` times its level.
	withAmp = { |args, g|
		var i = args.indexOf(\amp), a = args.copy;
		if(i.isNil) { a ++ [\amp, g] } { a[i + 1] = a[i + 1] * g; a };
	};

	(
		names: names,
		lowest: lowest,

		// Raise a frequency by octaves until the sub is allowed to play it.
		safeHz: { |self, hz|
			while { hz < (lowest * 0.995) } { hz = hz * 2 };
			hz;
		},

		// What a note is played on: a list of [SynthDef, arguments]. (The
		// desk's dials choose, not the sequencer's: the note is the same
		// note.)
		plan: { |self, voice, args|
			var warm = ctx[\ngWarm] ? 0, lead = ctx[\ngLead] ? 0, synth = ctx[\ngLeadSynth] ? 0, weird = ctx[\ngLeadWeird] ? 0, def = defs[voice];
			// A snare or a hat is this section's by as much as it is not a
			// machine's (`x_kit`), with the machine's drum under it; the
			// clicks and taps are the old hand drum's.
			var org = orgDefs[voice], o = if(org.isNil) { 0 } {
				(1 - argOf.(args, \machine, 0).clip(0, 1)) * if(argOf.(args, \mode, 0) > 0.5) { 0 } { 1 } };
			// (The crash is a layer under the sweep, not in its place.)
			var crash = (voice == \sweep) and: { argOf.(args, \fall, 0) > 0.5 } and: { argOf.(args, \impact, 0) > 0 }
				and: { argOf.(args, \bell, 1) > 0 };
			// The band's own voice (its melodica has no glide: the phrasing's
			// three arguments are not its).
			var own = { |a|
				if(voice == \melodica) { a = noGlide.(a) };
				if((warm > 0) and: { tonalNames.includes(def) }) { [(def ++ "W").asSymbol, a ++ [\warm, warm]] } { [def, a] };
			};
			// (The melodica mellowed is the desk's dial too, `x_melodica_mellow`.)
			if(voice == \melodica) { args = args ++ [\mellow, ctx[\melodicaMellow] ? 0] };
			// (A synth lead, `x_lead_synth`, over the Lead instrument when it is up.)
			if((voice == \melodica) and: { (lead > 0) or: { synth > 0 } or: { weird > 0 } }) {
				// (And a weird one, `x_lead_weird`, over that. Under a lead
				// style, `x_lead_style`, the rough three have no vibrato.)
				[[leadDefs[if(weird > 0) { 9 + (weird * 6).ceil.asInteger.clip(1, 6) } { if(synth > 0) { 3 + (synth * 6).ceil.asInteger.clip(1, 6) } { (lead * 4).ceil.asInteger.clip(1, 4) - 1 } }],
					args ++ [\warm, warm, \vel, velOf.(args)] ++ if((synth > 0) or: { weird > 0 }) { [\rough, ctx[\ngLeadRough] ? 0] } { [] }
						++ if((weird <= 0) and: { synth > 0.5 } and: { (ctx[\deskGet].(\x_lead_style) ? 0) >= 0.125 }) { [\still, 1] } { [] }]];
			} {
				if(o > 0) {
					// (The organ held, `x_pad`, is the pad.)
					var at = args.indexOf(\attack), pad = (voice == \organ) and: { at.notNil } and: { args[at + 1] >= 0.15 };
					var new = [if(pad) { \sdPadO } { org }, withAmp.(args, o.sqrt) ++ [\warm, warm, \vel, velOf.(args)]];
					if(o < 1) { [own.(withAmp.(args, (1 - o).sqrt)), new] } { [new] };
				} {
					if(crash) { [own.(args), [\sdCrashO, args]] } { [own.(args)] };
				};
			};
		},

		// note.(voice, when, args): args is a flat [\name, value, ...] list.
		// `when` is seconds from now; the server starts the note on time
		// whatever the language's own timing is doing.
		note: { |self, voice, when, args|
			var strip = stripOf[voice] ? voice;
			var bus = ctx[\inBus][strip];
			if(bus.notNil) {
				self.plan(voice, args).do { |pl|
					s.sendBundle(when.max(0.01), Synth.basicNew(pl[0], s)
						.newMsg(ctx[\srcGroup], [\out, bus.index] ++ pl[1], \addToHead));
				};
			};
		}
	);
}
