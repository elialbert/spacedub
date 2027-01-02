// spacedub sequencer: plays a riddim on the band, in step with the clock.
//
// Where the music is, is a function of the time and nothing else. A bar
// number is (now - the riddim's start) / the length of a bar, so starting
// the band joins the riddim wherever it has got to. Notes are sent to the
// server a little ahead, stamped with the moment they should sound, so the
// language's own timing does not matter.
//
// The band is stopped when the engine starts.
{ |ctx|
	var band = ctx[\band], panelAddr = ctx[\panelAddr];
	var running = false, riddim, riddimStart = 0, stepDur = 0.1, nextStep = 0;
	// Time ("New ground", batch 8, in spec.md). `baseDur` is a sixteenth at
	// the riddim's tempo, and with the two dials of time at rest every step
	// is that long, as it always was. Slowing into the wash (`x_rit`) and
	// the tempo lift (`x_lift`) bend the map from a step to its time: see
	// `warpFor`. `stepDur` is then the length of the step being played.
	var baseDur = 0.1, warp = nil, warpKey = nil, warpMade = nil, warpFor, timeOf, stepAt, barNow;
	var wall0 = 0, logical0 = 0, lastBass = nil, offset = 0, slideNext = false;
	var wallNow, setRiddim, playStep, tick, start, stop, sendBand, chordHz, at;
	var lookahead = 0.15, noteNames = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
	var hooks = List.new, json, sendRiddim, sentKey = nil, drift, blockAt, character, persons, personKeys, lastMid = nil;
	var sentNow = nil;
	// The visualizer's clock (VISUALIZER_SPEC.md, section 11; made in
	// `begin`): one small message to the panel wherever the band is
	// reported.
	var vizClock = nil;
	// Key change (`x_key`; the conductor's `keyAt` says which key a bar is
	// in): see `playStep`.
	var keyed = nil, tunedKey = 0, keyAtBar, playStepIn;
	// Major keys (`x_major`, the generator's): what the sequencer builds on
	// the scale. For the three minor modes each is what it was.
	//   pentaOf  the five notes the hooks, the chops, the pings and the
	//            creatures are made of: the major pentatonic in a major key
	//   scaleOf  the seven, for the ninths and the diatonic chord riffs
	var isMajor = { |mode| (mode == \ionian) or: { mode == \mixolydian } };
	var pentaOf = { |mode| if(mode == \phrygian) { [0, 1, 5, 7, 10] } { if(isMajor.(mode)) { [0, 2, 4, 7, 9] } { [0, 3, 5, 7, 10] } } };
	var scaleOf = { |mode| switch(mode, \phrygian, { [0, 1, 3, 5, 7, 8, 10] }, \dorian, { [0, 2, 3, 5, 7, 9, 10] },
		\ionian, { [0, 2, 4, 5, 7, 9, 11] }, \mixolydian, { [0, 2, 4, 5, 7, 9, 10] }, { [0, 2, 3, 5, 7, 8, 10] }) };
	// Every note of the band goes through `note`. In the breath before a
	// drop (`x_drop_gap`) nothing is played but the one sound that has it
	// to itself: a note begun there on a cut strip would ring on over the
	// drop when the strip opened.
	// (The voice as a synth, `x_mic_synth`: the dial is the share of
	// thirty-two-bar stretches in which the lead's notes are played by a
	// loop of a recording, where there is one, and not by the band: in the
	// others the lead is the preset's own. It was every stretch at any
	// value over 0, so a preset with this and a lead of its own never
	// played that lead where there were recordings. Over a half the pad's
	// chords have a quiet layer of it, three notes of each, spread, none
	// under 220 Hz. Which recording, which place of it and whose turn it
	// is, is the sequencer's, new every thirty-two bars.)
	// (The flip, `x_plot_twist`: with the drums at half the pace a hat off
	// the beat and a snare or a clap off beat three are not played.)
	var flipMode = 0, stepNow = 0, ghostUntil = 0, sideOf = ();
	// (Just intonation, `x_just`: the sigh's notes and the swarm's are
	// moved off the piano's tuning toward the pure intervals over the
	// riddim's root, by this share of the way: the major third 14 cents
	// down, the minor third 16 up, the fifth 2 up. The drone's three
	// notes are pure already. `held` and `bloomTo`: a relay's waiting
	// part (`x_relay_wide`), and the step a choir's bloom is over by.)
	var justRoot = 0, held = 0, bloomTo = 0, justHz = { |hz, x|
		if(hz > 20) {
			var pc = ((hz.cpsmidi.round - justRoot) % 12).asInteger;
			hz * (2 ** ([0, 11.73, 3.91, 15.64, -13.69, -1.96, -9.78, 1.96, 13.69, -15.64, 17.6, -11.73][pc] * x / 1200));
		} { hz };
	};
	var micSynthAt = [0, 0, 0], argOf = { |args, key, else| var i = args.indexOf(key); if(i.notNil) { args[i + 1] } { else } };
	var hush = false, note = { |voice, when, args|
		if(hush.not and: { ((flipMode == 1) and: { ((voice == \hat) and: { (stepNow % 4) != 0 }) or: { [\snare, \clap].includes(voice) and: { stepNow != 8 } } }).not }) {
			var xs = if(tracing) { 0 } { (ctx[\deskGet] !? { |g| g.(\x_mic_synth) }) ? 0 };
			// (Quieter clap, `x_clap_quiet`: every clap down by up to 12 dB.
			// Eli, 2026-12-31, of club 128's machine clap: "b but quieter".)
			var cq = if(voice == \clap) { (ctx[\deskGet] !? { |g| g.(\x_clap_quiet) }) ? 0 } { 0 };
			var xj = if(tracing or: { [\sigh, \melodica].includes(voice).not }) { 0 } { (ctx[\deskGet] !? { |g| g.(\x_just) }) ? 0 };
			if((xj > 0) and: { (voice == \sigh) or: { ((ctx[\deskGet] !? { |g| g.(\x_lead_weird) }) ? 0) > (5 / 6) } }) {
				args = args.copy;
				[\freq, \from].do { |k| var i = args.indexOf(k); if(i.notNil) { args[i + 1] = justHz.(args[i + 1], xj) } };
				{ var i = args.indexOf(\freqs); if(i.notNil) { args[i + 1] = args[i + 1].collect { |f| justHz.(f, xj) } } }.value;
			};
			if(cq > 0) {
				var i = args.indexOf(\amp);
				if(i.notNil) { args = args.copy; args[i + 1] = args[i + 1] * (0.25 ** cq) };
			};
			// (A relay's two voices, `x_relay_sides`: each to its side.)
			if(sideOf[voice].notNil) {
				var i = args.indexOf(\pan);
				args = args.copy;
				if(i.notNil) { args[i + 1] = sideOf[voice] } { args = args ++ [\pan, sideOf[voice]] };
			};
			if((xs > 0) and: { micSynthAt[2] < xs } and: { voice == \melodica } and: { (ctx[\micSynth] !? { |f| f.(micSynthAt[0], micSynthAt[1], argOf.(args, \freq, 440), argOf.(args, \dur, 0.5),
					(argOf.(args, \amp, 0.4) * 2.5).min(1.3), argOf.(args, \pan, 0), when) }) ? false }) { } { band.note(voice, when, args) };
			if((xs > 0.5) and: { voice == \organ } and: { argOf.(args, \attack, 0) >= 0.15 }) {
				argOf.(args, \freqs, []).keep(3).do { |f, i|
					while { f < 220 } { f = f * 2 };
					ctx[\micSynth] !? { |g| g.(micSynthAt[0], micSynthAt[1], f, argOf.(args, \dur, 1) + argOf.(args, \attack, 0),
						(argOf.(args, \amp, 0.2) * 2.5 * 0.5).min(1), [-0.7, 0, 0.7][i], when) };
				};
			};
		};
	};
	var noStory = (on: false, trip: false, tripFirst: false, intro: false, outro: false);
	var noBi = (main: false, small: false, active: false, xd: 0, inThrow: false, throwSpring: false, inBreak: false, inBuild: false, inGap: false, inPeak: false, breakProg: 0, buildProg: 0,
		buildBars: 4, buildStep: 0, gapSteps: 0, gapStep: 0, cueKind: 0, dropNow: false, riserStart: 0, isFloor: false,
		manual: false, voices: [], flavor: 0, sinceDrop: 0, hb: 0, xs: 0, xf: 0, xp: 0, xg: 0, xi: 0);
	// How many steps in a row the bass has been out (cut, in the airlock,
	// or with an empty bar), and whether its next note is a return.
	var bassQuiet = 0, bassArmed = true;
	// Every note is sent `latency` ahead of its step; a step up to `late`
	// past can still sound on time (a note is given 20 ms to get there).
	var latency = 0.05, late = 0.03;
	// /sd/dev/perf: the steps are played into the log and not the server.
	var tracing = false;
	var personWeights;
	// The visitors (see band.scd): reveals asked for by hand, and what
	// each plays while it is let in.
	var manual = List.new, visit, motifOf, hash, hashM, answerOf, kickVar, kickFor, leadPhrase, stepUp, swingOdd = 0;
	var palOf, worldFig, fiveOf, scaleSnap, mutOf, hopPan, leadStyle;
	// The break ("Jungle and drum and bass" in spec.md; see playStep).
	//   breaks  [slot of 32, voice, weight, level]: the six breaks, from the
	//           plainest to the busiest. A voice is 0 the kick, 1 the snare,
	//           2 a ghost (the snare, soft and dull), 3 a closed hat, 4 the
	//           ride, 5 an open hat. A hit plays when its weight is at least
	//           1 less the dial. Written from the shape of the styles and
	//           from no record.
	var breakKind, breakBar, breakMode, nextBreak;
	// The second set (`x_break_set`; "New ground", batch 4): six more that
	// the same dial picks from with the switch on. Two more voices: 7 a
	// clap, and 8 to 10 the low, the middle and the high tom of the
	// machine percussion. A slot may be a part of one: the footwork in
	// threes is written in twenty-four slots and stretched over the
	// thirty-two. Written from the shape of the styles and from no record,
	// as the first six were.
	// The boom bap's kick goes with the bass (Eli, 2026-12-29, of its first
	// form, whose off kicks were written late: "bass hits and drums aren't
	// lining up. it needs more cohesion and more syncopation"). In a bar
	// where the bass phrase has a note off the one and off the backbeat,
	// the table's own kicks off the one stand down and the kick plays
	// where those notes begin (see playStep), so the syncopation is the
	// bassline's. Where the bass has only the one and the backbeat, each
	// of its notes is on a drum already and the table's kicks, before
	// three and after it, are the syncopation. Every hit is on the
	// riddim's grid and leans with its swing, as the bass does.
	var breakNames = ["halftime", "two-step", "roller", "shuffle", "funk break", "tearout",
		"boom bap", "electro", "dembow", "grime", "footwork", "footwork in threes"];
	var breaks2, threes;
	var breaks = [
		// halftime
		[[0, 0, 1, 1], [0, 3, 0.6, 0.5], [2, 3, 0.5, 0.38], [4, 3, 0.6, 0.5], [6, 0, 0.6, 0.6], [6, 3, 0.5, 0.38], [8, 1, 1, 1], [8, 3, 0.6, 0.5], [10, 3, 0.5, 0.38], [12, 3, 0.6, 0.5], [14, 2, 0.5, 0.34], [14, 3, 0.5, 0.38], [16, 0, 1, 1], [16, 3, 0.6, 0.5], [18, 3, 0.5, 0.38], [19, 0, 0.6, 0.6], [20, 3, 0.6, 0.5], [22, 3, 0.5, 0.38], [24, 1, 1, 1], [24, 3, 0.6, 0.5], [26, 3, 0.5, 0.38], [28, 5, 0.5, 0.55], [30, 2, 0.4, 0.26], [30, 3, 0.5, 0.38]],
		// two-step
		[[0, 0, 1, 1], [0, 3, 0.5, 0.34], [2, 3, 0.6, 0.58], [4, 1, 1, 1], [4, 3, 0.5, 0.34], [6, 3, 0.6, 0.58], [8, 3, 0.5, 0.34], [10, 0, 0.8, 0.85], [10, 3, 0.6, 0.58], [12, 1, 1, 1], [12, 3, 0.5, 0.34], [14, 3, 0.6, 0.58], [15, 2, 0.5, 0.34], [16, 0, 1, 1], [16, 3, 0.5, 0.34], [18, 3, 0.6, 0.58], [20, 1, 1, 1], [20, 3, 0.5, 0.34], [22, 3, 0.6, 0.58], [24, 3, 0.5, 0.34], [26, 0, 0.8, 0.85], [26, 3, 0.6, 0.58], [28, 1, 1, 1], [28, 3, 0.5, 0.34], [30, 3, 0.6, 0.58], [31, 2, 0.4, 0.26]],
		// roller
		[[0, 0, 1, 1], [0, 3, 0.6, 0.5], [1, 3, 0.4, 0.26], [2, 3, 0.6, 0.5], [3, 3, 0.4, 0.26], [4, 1, 1, 1], [4, 3, 0.6, 0.5], [5, 3, 0.4, 0.26], [6, 3, 0.6, 0.5], [7, 2, 0.5, 0.34], [7, 3, 0.4, 0.26], [8, 3, 0.6, 0.5], [9, 3, 0.4, 0.26], [10, 0, 0.8, 0.85], [10, 3, 0.6, 0.5], [11, 3, 0.4, 0.26], [12, 1, 1, 1], [12, 3, 0.6, 0.5], [13, 3, 0.4, 0.26], [14, 2, 0.4, 0.26], [14, 3, 0.6, 0.5], [15, 3, 0.4, 0.26], [16, 0, 1, 1], [16, 3, 0.6, 0.5], [17, 3, 0.4, 0.26], [18, 3, 0.6, 0.5], [19, 3, 0.4, 0.26], [20, 1, 1, 1], [20, 3, 0.6, 0.5], [21, 3, 0.4, 0.26], [22, 0, 0.8, 0.85], [22, 3, 0.6, 0.5], [23, 2, 0.3, 0.3], [23, 3, 0.4, 0.26], [24, 3, 0.6, 0.5], [25, 3, 0.4, 0.26], [26, 0, 0.7, 0.85], [26, 3, 0.6, 0.5], [27, 3, 0.4, 0.26], [28, 1, 1, 1], [28, 3, 0.6, 0.5], [29, 3, 0.4, 0.26], [30, 2, 0.5, 0.34], [30, 3, 0.6, 0.5], [31, 3, 0.4, 0.26]],
		// shuffle
		[[0, 0, 1, 1], [0, 3, 0.45, 0.26], [1, 3, 0.6, 0.5], [2, 3, 0.45, 0.26], [3, 3, 0.6, 0.5], [4, 1, 1, 1], [4, 3, 0.45, 0.26], [5, 3, 0.6, 0.5], [6, 3, 0.45, 0.26], [7, 3, 0.6, 0.5], [8, 3, 0.45, 0.26], [9, 3, 0.6, 0.5], [10, 0, 0.8, 0.85], [10, 3, 0.45, 0.26], [11, 3, 0.6, 0.5], [12, 1, 1, 1], [12, 3, 0.45, 0.26], [13, 2, 0.5, 0.34], [13, 3, 0.6, 0.5], [14, 3, 0.45, 0.26], [15, 3, 0.6, 0.5], [16, 0, 1, 1], [16, 3, 0.45, 0.26], [17, 3, 0.6, 0.5], [18, 3, 0.45, 0.26], [19, 0, 0.8, 0.85], [19, 3, 0.6, 0.5], [20, 1, 1, 1], [20, 3, 0.45, 0.26], [21, 3, 0.6, 0.5], [22, 3, 0.45, 0.26], [23, 3, 0.6, 0.5], [24, 3, 0.45, 0.26], [25, 3, 0.6, 0.5], [26, 0, 0.7, 0.85], [26, 3, 0.45, 0.26], [27, 3, 0.6, 0.5], [28, 1, 1, 1], [28, 3, 0.45, 0.26], [29, 2, 0.4, 0.26], [29, 3, 0.6, 0.5], [30, 3, 0.45, 0.26], [31, 3, 0.6, 0.5]],
		// funk break
		[[0, 0, 1, 1], [0, 4, 0.6, 0.46], [2, 0, 0.8, 0.85], [2, 4, 0.5, 0.36], [4, 1, 1, 1], [4, 4, 0.6, 0.46], [6, 4, 0.5, 0.36], [7, 2, 0.5, 0.34], [8, 4, 0.6, 0.46], [9, 2, 0.4, 0.26], [10, 0, 0.7, 0.85], [10, 4, 0.5, 0.36], [11, 0, 0.8, 0.85], [12, 1, 1, 1], [12, 4, 0.6, 0.46], [14, 4, 0.5, 0.36], [15, 2, 0.3, 0.3], [16, 0, 1, 1], [16, 4, 0.6, 0.46], [18, 0, 0.8, 0.85], [18, 4, 0.5, 0.36], [20, 1, 1, 1], [20, 4, 0.6, 0.46], [22, 4, 0.5, 0.36], [23, 2, 0.5, 0.34], [24, 4, 0.6, 0.46], [25, 2, 0.4, 0.26], [26, 0, 0.7, 0.85], [26, 4, 0.5, 0.36], [28, 2, 0.3, 0.3], [28, 4, 0.6, 0.46], [30, 1, 1, 1], [30, 4, 0.5, 0.36]],
		// tearout
		[[0, 0, 1, 1], [0, 4, 0.6, 0.46], [2, 4, 0.5, 0.36], [4, 1, 1, 1], [4, 4, 0.6, 0.46], [6, 0, 0.8, 0.85], [6, 4, 0.5, 0.36], [7, 2, 0.5, 0.34], [8, 4, 0.6, 0.46], [9, 2, 0.4, 0.26], [10, 0, 0.7, 0.85], [10, 4, 0.5, 0.36], [12, 1, 1, 1], [12, 4, 0.6, 0.46], [14, 5, 0.5, 0.55], [15, 1, 0.7, 0.8], [16, 0, 1, 1], [16, 4, 0.6, 0.46], [18, 4, 0.5, 0.36], [20, 1, 1, 1], [20, 4, 0.6, 0.46], [22, 0, 0.7, 0.85], [22, 4, 0.5, 0.36], [23, 2, 0.3, 0.3], [24, 4, 0.6, 0.46], [25, 2, 0.5, 0.34], [26, 4, 0.5, 0.36], [27, 0, 0.8, 0.85], [28, 1, 1, 1], [28, 4, 0.6, 0.46], [30, 5, 0.5, 0.55], [31, 1, 0.7, 0.8]]
	];
	// House (the Lab's House section; see playStep). Each table is of
	// figures two bars long, the step counted 0 to 31.
	//   congaPats   [step, drum, level]: 0 the low conga, 1 the high one,
	//               2 a slap, 3 a tom
	//   houseRiffs  [step, length in steps, weight, which shift]: the chord
	//               riffs, from the barest to the busiest; a hit plays when
	//               its weight is at least 1 less the dial
	//   voxPats     [step, length, note of the pentatonic, vowel]
	//   mpercPats   [step, sound, level] (`x_machine_perc`): 0 the cowbell,
	//               1 the clave, 2 to 4 the low, the middle and the high tom
	var mpercPats = [
		[[2, 0, 0.8], [6, 0, 0.6], [10, 0, 0.8], [13, 0, 0.5], [18, 0, 0.8], [22, 0, 0.6], [26, 0, 0.8], [28, 4, 0.7], [29, 3, 0.8], [30, 2, 0.9]],
		[[0, 1, 0.9], [6, 1, 0.8], [12, 1, 0.9], [14, 0, 0.5], [20, 1, 0.8], [24, 1, 0.9], [30, 0, 0.6]],
		[[4, 0, 0.7], [12, 0, 0.7], [20, 0, 0.7], [24, 4, 0.8], [26, 4, 0.6], [27, 3, 0.8], [29, 3, 0.6], [30, 2, 0.9]],
		[[0, 1, 0.9], [3, 1, 0.7], [7, 1, 0.8], [10, 1, 0.7], [12, 1, 0.9], [16, 2, 0.7], [19, 3, 0.6], [22, 1, 0.8], [26, 0, 0.7], [28, 1, 0.8]]
	];
	// Their pitches, lengths and places, and each one's level, set by
	// measurement against the congas.
	var mpercHz = [540, 2500, 200, 265, 350], mpercDecay = [0.25, 0.03, 0.28, 0.22, 0.17], mpercPan = [0.28, -0.35, -0.3, 0, 0.3];
	var mpercLevel = [1.25, 0.77, 0.8, 0.72, 0.62];
	var congaPats = [
		[[3, 1, 0.8], [6, 0, 0.7], [10, 1, 0.9], [11, 1, 0.5], [14, 0, 0.8], [19, 1, 0.8], [22, 0, 0.7], [25, 2, 0.6], [27, 1, 0.9], [30, 0, 0.8]],
		[[2, 0, 0.7], [5, 1, 0.8], [7, 1, 0.5], [10, 0, 0.8], [13, 1, 0.9], [15, 2, 0.5], [18, 0, 0.7], [21, 1, 0.8], [26, 0, 0.8], [29, 1, 0.9], [31, 1, 0.5]],
		[[6, 1, 0.9], [7, 1, 0.5], [11, 0, 0.8], [14, 1, 0.7], [22, 1, 0.9], [23, 1, 0.5], [26, 3, 0.9], [29, 3, 0.7], [30, 0, 0.8]],
		[[1, 2, 0.5], [3, 1, 0.9], [6, 0, 0.8], [9, 1, 0.6], [11, 1, 0.9], [14, 0, 0.7], [17, 2, 0.5], [19, 1, 0.9], [22, 0, 0.8], [27, 3, 0.8], [30, 3, 0.9]]
	];
	var houseRiffs = [
		[[6, 2, 1, 0], [22, 2, 1, 0], [30, 1.5, 0.5, 1]],
		[[3, 5, 1, 0], [11, 4, 0.8, 1], [19, 5, 1, 0], [27, 3, 0.7, 2]],
		[[0, 2.5, 1, 0], [3, 2.5, 1, 0], [6, 2, 0.8, 0], [16, 2.5, 1, 1], [19, 2.5, 1, 1], [22, 2, 0.8, 2], [27, 1.5, 0.5, 0]],
		[[2, 1.5, 1, 0], [6, 1.5, 0.7, 0], [10, 1.5, 1, 0], [14, 1.5, 0.6, 1], [18, 1.5, 1, 0], [22, 1.5, 0.7, 0], [26, 1.5, 1, 2], [30, 1.5, 0.5, 1]],
		[[0, 2, 1, 0], [3, 2, 0.8, 0], [6, 2, 1, 0], [9, 2, 0.6, 0], [12, 2, 0.9, 1], [16, 2, 1, 0], [19, 2, 0.8, 0], [22, 2, 1, 2], [25, 2, 0.6, 2], [28, 2, 0.9, 1]],
		[[0, 2, 1, 0], [2, 1.5, 0.7, 0], [5, 2, 1, 0], [7, 2, 0.8, 0], [10, 2, 1, 1], [12, 3, 0.9, 1], [16, 2, 1, 0], [18, 1.5, 0.7, 0], [21, 2, 1, 0], [23, 2, 0.8, 2], [26, 2, 1, 2], [28, 3, 0.9, 1]],
		// The rave stabs (`x_rave`): three stabs and a rest, and stabs in pairs.
		[[0, 1.5, 1, 0], [3, 1.5, 1, 0], [6, 1.5, 1, 1], [12, 1.5, 0.6, 0], [16, 1.5, 1, 0], [19, 1.5, 1, 0], [22, 1.5, 1, 2], [28, 1.5, 0.6, 1], [30, 1.2, 0.5, 0]],
		[[2, 1, 1, 0], [3, 1, 0.8, 0], [10, 1, 1, 1], [11, 1, 0.8, 1], [18, 1, 1, 0], [19, 1, 0.8, 0], [26, 1, 1, 2], [27, 1, 0.8, 2], [30, 1, 0.5, 1], [31, 1, 0.5, 1]]
	];
	var riffNames = ["a single stab", "long chords", "three-three-two", "offbeat stabs", "dotted", "piano riff", "rave stabs", "stabs in pairs"];
	// The pad's level at full: set by measurement against the skank.
	var padLevel = 0.3;
	// The supersaw's levels (`x_super`), each set by measurement against
	// what it takes over from: the stab, the organ's pad, and for the
	// arpeggio's pluck the acid voice.
	var superLevel = 2.2, superPadLevel = 0.34, superPluckLevel = 1.65;
	var voxPats = [
		[[3, 1.5, 0, 0], [6, 1, 0, 0], [19, 1.5, 0, 0], [22, 2, 2, 1]],
		[[10, 1, 0, 0], [11, 1, 0, 2], [14, 2, 1, 0], [30, 1.5, 0, 1]],
		[[2, 1, 2, 0], [5, 1, 0, 0], [8, 2, 0, 1], [26, 1, 0, 0], [27, 1, 0, 2]],
		[[7, 1, 0, 0], [15, 1, 0, 0], [23, 1, 0, 0], [30, 1, 2, 1], [31, 1, 0, 0]]
	];
	breaks2 = [
		// boom bap
		[[0, 0, 1, 1], [0, 3, 0.6, 0.5], [2, 3, 0.5, 0.36], [4, 1, 1, 1], [4, 3, 0.6, 0.5], [6, 3, 0.5, 0.36], [7, 0, 0.8, 0.85], [7, 2, 0.4, 0.26], [8, 3, 0.6, 0.5], [10, 0, 0.6, 0.7], [10, 3, 0.5, 0.36], [11, 3, 0.4, 0.26], [12, 1, 1, 1], [12, 3, 0.6, 0.5], [14, 3, 0.5, 0.36], [15, 2, 0.4, 0.26], [16, 0, 1, 1], [16, 3, 0.6, 0.5], [18, 3, 0.5, 0.36], [19, 0, 0.6, 0.7], [20, 1, 1, 1], [20, 3, 0.6, 0.5], [22, 3, 0.5, 0.36], [23, 0, 0.8, 0.85], [23, 2, 0.4, 0.26], [24, 3, 0.6, 0.5], [25, 2, 0.4, 0.26], [26, 3, 0.5, 0.36], [28, 1, 1, 1], [28, 3, 0.6, 0.5], [30, 5, 0.5, 0.5]],
		// electro
		[[0, 0, 1, 1], [0, 3, 0.6, 0.5], [1, 3, 0.4, 0.3], [2, 3, 0.6, 0.5], [3, 3, 0.4, 0.3], [4, 1, 1, 1], [4, 3, 0.6, 0.5], [5, 3, 0.4, 0.3], [6, 0, 0.8, 0.85], [6, 3, 0.6, 0.5], [7, 3, 0.4, 0.3], [8, 3, 0.6, 0.5], [9, 3, 0.4, 0.3], [10, 0, 0.8, 0.85], [10, 3, 0.6, 0.5], [11, 3, 0.4, 0.3], [12, 1, 1, 1], [12, 3, 0.6, 0.5], [13, 3, 0.4, 0.3], [14, 5, 0.5, 0.55], [15, 3, 0.4, 0.3], [16, 0, 1, 1], [16, 3, 0.6, 0.5], [17, 3, 0.4, 0.3], [18, 3, 0.6, 0.5], [19, 3, 0.4, 0.3], [20, 1, 1, 1], [20, 3, 0.6, 0.5], [21, 3, 0.4, 0.3], [22, 0, 0.8, 0.85], [22, 3, 0.6, 0.5], [23, 3, 0.4, 0.3], [24, 3, 0.6, 0.5], [25, 3, 0.4, 0.3], [26, 0, 0.8, 0.85], [26, 3, 0.6, 0.5], [27, 3, 0.4, 0.3], [28, 1, 1, 1], [28, 3, 0.6, 0.5], [29, 3, 0.4, 0.3], [30, 5, 0.5, 0.55], [31, 0, 0.6, 0.7]],
		// dembow
		[[0, 0, 1, 1], [0, 3, 0.5, 0.3], [2, 3, 0.5, 0.5], [3, 1, 0.8, 0.85], [4, 0, 0.9, 0.9], [4, 3, 0.5, 0.3], [6, 1, 1, 1], [6, 3, 0.5, 0.5], [8, 0, 1, 1], [8, 3, 0.5, 0.3], [10, 3, 0.5, 0.5], [11, 1, 0.8, 0.85], [12, 0, 0.9, 0.9], [12, 3, 0.5, 0.3], [14, 1, 1, 1], [14, 3, 0.5, 0.5], [15, 3, 0.4, 0.26], [16, 0, 1, 1], [16, 3, 0.5, 0.3], [18, 3, 0.5, 0.5], [19, 1, 0.8, 0.85], [20, 0, 0.9, 0.9], [20, 3, 0.5, 0.3], [22, 1, 1, 1], [22, 3, 0.5, 0.5], [24, 0, 1, 1], [24, 3, 0.5, 0.3], [26, 3, 0.5, 0.5], [27, 1, 0.8, 0.85], [28, 0, 0.9, 0.9], [28, 3, 0.5, 0.3], [30, 1, 1, 1], [30, 3, 0.5, 0.5], [31, 2, 0.4, 0.3]],
		// grime
		[[0, 0, 1, 1], [2, 3, 0.5, 0.4], [3, 0, 0.8, 0.85], [6, 3, 0.5, 0.4], [8, 1, 1, 1], [10, 0, 0.8, 0.85], [13, 7, 0.7, 0.8], [14, 3, 0.5, 0.4], [16, 0, 1, 1], [18, 3, 0.5, 0.4], [19, 0, 0.8, 0.85], [22, 5, 0.5, 0.5], [24, 1, 1, 1], [27, 0, 0.7, 0.8], [28, 7, 0.7, 0.8], [30, 7, 0.6, 0.7]],
		// footwork
		[[0, 0, 1, 1], [2, 3, 0.5, 0.34], [3, 0, 0.8, 0.85], [4, 7, 1, 1], [6, 0, 0.8, 0.85], [8, 3, 0.5, 0.34], [10, 0, 0.8, 0.85], [12, 7, 1, 1], [13, 0, 0.7, 0.8], [14, 3, 0.5, 0.34], [16, 0, 1, 1], [18, 3, 0.5, 0.34], [19, 0, 0.8, 0.85], [20, 7, 1, 1], [22, 0, 0.8, 0.85], [24, 3, 0.5, 0.34], [26, 0, 0.8, 0.85], [27, 10, 0.6, 0.7], [28, 7, 1, 1], [29, 0, 0.7, 0.8], [30, 9, 0.6, 0.75], [31, 8, 0.6, 0.8]]
	];
	// Footwork in threes: [slot of 24, voice, weight, level], twelve to a
	// bar of the break.
	threes = [[0, 0, 1, 1], [1, 3, 0.5, 0.34], [2, 0, 0.8, 0.85], [3, 7, 1, 1], [5, 0, 0.8, 0.85], [7, 3, 0.5, 0.34], [8, 0, 0.8, 0.85], [9, 7, 1, 1], [10, 0, 0.7, 0.8], [12, 0, 1, 1], [13, 3, 0.5, 0.34], [14, 0, 0.8, 0.85], [15, 7, 1, 1], [17, 0, 0.8, 0.85], [18, 10, 0.6, 0.7], [19, 9, 0.6, 0.75], [20, 0, 0.8, 0.85], [21, 7, 1, 1], [22, 0, 0.7, 0.8], [23, 8, 0.6, 0.8]];
	breaks = breaks ++ breaks2 ++ [threes.collect { |e| [e[0] * 4 / 3, e[1], e[2], e[3]] }];
	ctx[\houseRiffs] = houseRiffs;

	// Smooth noise over the bars, 0 to 1: a random value every `period`
	// bars, eased between.
	drift = { |seed, chan, bar, period|
		var k = (bar / period).floor, x = (bar / period) - k;
		var u = { |i| ctx[\rngMake].((seed * 13.0) + (chan * 2003.0) + (i * 6007.0)).value };
		var a = u.(k), b = u.(k + 1);
		x = x * x * (3 - (2 * x));
		a + ((b - a) * x);
	};
	// The plan's entry for a bar (see riddim.scd), or nil for a riddim
	// without a plan.
	blockAt = { |r, bar|
		var plan = r[\plan];
		if(plan.isNil) { nil } { plan[(bar div: 8).clip(0, plan.size - 1)] };
	};

	// The bass's character. It has five personalities, each a setting of
	// the character synth (band.scd), and is always somewhere between
	// them: each has a weight that rises and falls over a minute or three,
	// on a period of its own. The weights are raised to a high power, so
	// whichever is ahead mostly has the bass to itself and the others are
	// heard in the crossings (at the third power it sat in the middle of
	// all five nearly all the time). `x_persona` is the power: 0 is the
	// third, its default (two thirds) the seventh, and from there it
	// climbs steeply to the fortieth at 1, where the one ahead has the
	// bass to itself nearly all the time. The
	// plan can lean it toward one. Wander is how far from the middle of
	// all five it is allowed to go.
	//          level shape open  res   grit  pulse pluck string inharm tremor swell bloom ghost attack glide
	persons = [
		[0.06, 0,    0.1,  0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0.6,  0.3],   // abyssal
		[0.5,  0.25, 0.45, 0.85, 0,    0,    0.1,  0,    0,    0.3,  0.6,  0.2,  0.1,  0.6,  1],     // liquid
		[0.7,  0.8,  0.5,  0.2,  0.9,  0.8,  0,    0,    0,    0.1,  0,    0.7,  0,    0,    0.1],   // mechanical
		[0.6,  0.15, 0.6,  0.2,  0,    0,    0.9,  0.85, 0,    0,    0,    0,    0.3,  0,    0.3],   // organic
		[0.55, 0.3,  0.7,  0.5,  0.1,  0.1,  0,    0,    0.9,  0.7,  0.4,  0.4,  0.9,  0.3,  0.6]    // extraterrestrial
	];
	personKeys = [\level, \shape, \open, \res, \grit, \pulse, \pluck, \string, \inharm, \tremor, \swell, \bloom,
		\ghost, \attack, \glide];
	// How much of the bass each personality has at a bar: five shares
	// that add up to one.
	personWeights = { |r, pos, lean|
		var seed = r[\seed] ? 0;
		var x = (ctx[\deskGet].(\x_persona) ? (2 / 3)).clip(0, 1);
		var power = if(x <= 0.667) { (3 + (6 * x)).round(0.1) } { 7 * ((40 / 7) ** ((x - 0.667) * 3)) };
		var w = persons.collect { |p, i| drift.(seed, 20 + i, pos, [41, 53, 67, 47, 59][i]) };
		// Above the seventh power the weights are measured against the
		// one ahead: raised that high by themselves they would all be
		// too small to divide by.
		w = if(power <= 7) { w ** power } { (w / w.maxItem.max(0.0001)) ** power };
		if(lean >= 0) { w[lean] = w[lean] + 0.5 };
		w / w.sum.max(0.001);
	};
	character = { |r, pos, lean, wander, crunch, deep|
		var mean = persons.sum / persons.size;
		var w = personWeights.(r, pos, lean);
		var v, out = ();
		v = (persons * w).sum;
		v = mean + ((v - mean) * (wander / 0.7).clip(0, 1.5));
		personKeys.do { |k, i| out[k] = v[i].clip(0, 1) };
		// The dials still count: Crunchier is more grit and more of the
		// character, Deeper closes it and pulls it back.
		out[\grit] = (out[\grit] + ((crunch - 0.5) * 0.6)).clip(0, 1);
		out[\open] = (out[\open] - ((deep - 0.65) * 0.4)).clip(0, 1);
		out[\level] = (out[\level] * (0.55 + (crunch * 0.9)) * (1.25 - (deep * 0.4))).clip(0, 1.2);
		out[\args] = [\shape, \open, \res, \grit, \pulse, \pluck, \string, \inharm, \tremor, \swell, \bloom]
			.collect { |k| [k, out[k]] }.flatten;
		out;
	};

	// A number from 0 to 1 that depends only on what it is given.
	hash = { |seed, a, b = 0| ctx[\rngMake].((seed * 3.0) + (a * 7919.0) + (b * 104729.0) + 31).value };
	// A number that goes with no other. `hash` is a straight line in its
	// salt and in what it is given: two of its numbers a fixed step of
	// salt apart are a fixed distance apart, so where the first is under a
	// threshold the second has only part of its range (the wandering clap
	// at 0.3 was never taken away; a glitch catch was in two of its four
	// ways; an evolving cell never flipped a note to the flat second), and
	// a share drawn bar by bar comes in a cycle of three. This mixes the
	// three first (`seedMix`, the product of two halves). For a second
	// number beside a `hash`, and for shares by bar.
	hashM = { |seed, a, b = 0| ctx[\rngMake].(ctx[\seedMix].(ctx[\seedMix].(seed, a), b)).value };
	// Beatless (`x_beatless`; "New ground", batch 7, in spec.md): a share of
	// the lines of sixteen bars equal to the dial have no drums: the kick,
	// the snare, the hats, the break, the hand drums and the clicks and taps
	// on their strip (`x_micro`) sit out, and the
	// bass, the chords, the visitors, the effects and the conductor go on.
	// At 1 there are no drums at all. (For the conductor too, which does not
	// throw a drum that is out.)
	ctx[\beatlessAt] = { |r, bar|
		var x = ctx[\deskGet].(\x_beatless) ? 0;
		(x > 0) and: { (x >= 1) or: { ((hash.(r[\seed] ? 0, bar div: 16, 359) * 29.3) % 1) < x } };
	};

	// Which of the six breaks a riddim plays: the dial picks a neighbouring
	// pair and the seed one of the two (a fifth of the dial apart they are
	// one table each).
	// (With `x_break_set` on, the same choice from the second six: 6 to 11.)
	breakKind = { |seed, dial| ((dial * 5) + 0.01 + (hash.(seed, 0, 283) * 0.98)).floor.asInteger.clip(0, 5)
		+ if((ctx[\deskGet].(\x_break_set) ? 0) > 0.5) { 6 } { 0 } };
	// One cycle of the break as it is played, after the chop: each hit is
	// [slot (a half slot after a stutter or a rush), voice, level, weight,
	// semitones]. Voice 6 is the crash. A cycle is thirty-two slots: one
	// bar at double time, two otherwise. `mode` is the builds': 0 as the
	// dials say, 1 clean and whole (after a drop), 2 cut by the dial's own
	// odds (the end of a build), 3 the same with no hole (a breath
	// follows). It depends on nothing but what it is given: the sequencer
	// plays it and the conductor aims throws by it.
	breakBar = { |seed, cycle, kind, x, chop, mode = 0|
		var least = if(mode == 1) { 0 } { 1 - x };
		var hits = breaks[kind.clip(0, 11)].select { |e| (e[2] + 0.001) >= least }.collect { |e| [e[0], e[1], e[3], e[2], 0] };
		var h, odds, first, cuts, src, nn;
		// (The funk break and the tearout have a crash on the one of every
		// eighth cycle.)
		if((kind >= 4) and: { kind <= 5 } and: { (cycle % 8) == 0 } and: { (mode == 1) or: { x >= 0.4 } }) { hits = hits ++ [[0, 6, 1, 0.6, 0]] };
		if((chop > 0) and: { mode != 1 }) {
			// One number a cycle says whether it is cut and how. Never the
			// first of four; the fourth more often and the eighth nearly
			// always.
			h = hash.(seed, cycle, 281);
			odds = if(mode >= 2) { chop } {
				if((cycle % 4) == 0) { 0 } { if((cycle % 8) == 7) { chop * 0.9 } { if((cycle % 4) == 3) { chop * 0.5 } { chop * 0.15 } } } };
			if(h < odds) {
				first = (((h * 61.7) % 1) * 7).floor.min(6).asInteger;
				cuts = [first];
				// (Over 60% of the dial two cuts may share a cycle.)
				if((chop > 0.6) and: { ((h * 113.9) % 1) < ((chop - 0.6) * 1.5) }) {
					cuts = cuts ++ [(first + 1 + (((h * 271.3) % 1) * 6).floor.min(5).asInteger) % 7];
				};
				cuts.do { |c|
					switch(c,
						// Echo: the second half replays the first.
						0, {
							hits = hits.select { |e| (e[1] == 6) or: { e[0] < 16 } };
							hits = hits ++ hits.select { |e| (e[1] != 6) and: { e[0] < 16 } }.collect { |e| [e[0] + 16, e[1], e[2], e[3], e[4]] };
						},
						// Turn: the third and the seventh beats change places.
						1, {
							hits = hits.collect { |e|
								if(e[1] == 6) { e } {
									if((e[0] >= 8) and: { e[0] < 12 }) { [e[0] + 16, e[1], e[2], e[3], e[4]] } {
										if((e[0] >= 24) and: { e[0] < 28 }) { [e[0] - 16, e[1], e[2], e[3], e[4]] } { e } } };
							};
						},
						// Back: the last four beats in the order 8, 7, 6, 5.
						2, {
							hits = hits.collect { |e|
								if((e[1] != 6) and: { e[0] >= 16 }) { [e[0] + ((11 - (2 * (e[0] / 4).floor)) * 4), e[1], e[2], e[3], e[4]] } { e };
							};
						},
						// Stutter: the last two beats are the first, four
						// times at half its length.
						3, {
							hits = hits.select { |e| (e[1] == 6) or: { e[0] < 24 } };
							src = hits.select { |e| (e[1] != 6) and: { e[0] < 4 } };
							4.do { |k| src.do { |e| hits = hits ++ [[24 + (2 * k) + (e[0] * 0.5), e[1], e[2], e[3], e[4]]] } };
						},
						// Rush: the last beat is four snare hits (eight over
						// 60% of the dial), each a semitone lower than the
						// one before.
						4, {
							hits = hits.reject { |e| (e[0] >= 28) and: { e[1] < 3 } };
							nn = if(chop > 0.6) { 8 } { 4 };
							nn.do { |i| hits = hits ++ [[28 + (i * 4 / nn), 1, 0.55 + (0.45 * i / (nn - 1)), 1, i.neg]] };
						},
						// Hole: the last two beats are silent.
						5, { if(mode != 3) { hits = hits.select { |e| (e[1] == 6) or: { e[0] < 24 } } } },
						// Dip: the last two beats one and three semitones down.
						{
							hits = hits.collect { |e|
								if(e[1] == 6) { e } {
									if(e[0] >= 28) { [e[0], e[1], e[2], e[3], e[4] - 3] } {
										if(e[0] >= 24) { [e[0], e[1], e[2], e[3], e[4] - 1] } { e } } };
							};
						});
				};
			};
		};
		hits;
	};
	// (Switch-up: the next of its six while the second phrase plays.)
	nextBreak = { |kind, sw| if(sw) { ((kind + 1) % 6) + ((kind div: 6) * 6) } { kind } };
	ctx[\breakKind] = breakKind;
	ctx[\breakBar] = breakBar;
	// How the builds have the break cut in the cycle `bar` is in (see
	// breakBar): clean around a drop, and by the dial's own odds over the
	// last two bars of a build.
	breakMode = { |r, bar, double|
		var b0 = if(double) { bar } { bar - (bar % 2) };
		var ret = { |b| (ctx[\dropInfo] !? { |f| f.(b)[\retNow] }) ? false };
		var bi = (ctx[\buildInfo] !? { |f| f.(r, b0 * 16) }) ? noBi;
		if(ret.(b0) or: { ret.(if(double) { b0 - 1 } { b0 + 1 }) } or: { bi[\active] and: { bi[\inPeak] } and: { bi[\sinceDrop] < 32 } }) { 1 } {
			if(bi[\active] and: { bi[\inBuild] } and: { ((bi[\buildStep] div: 16) + 2) >= bi[\buildBars] }) {
				if(bi[\gapSteps] > 0) { 3 } { 2 } } { 0 };
		};
	};

	// The melodica's hook for one reveal: two bars of [step 0 to 31,
	// semitones above the key's root, length in steps, level]. Three to
	// five notes of the minor pentatonic (with the flat second when the
	// riddim is phrygian), mostly falling, ending on the root or the fifth.
	motifOf = { |r, a|
		var rn = ctx[\rngMake].(ctx[\seedMix].(r[\seed] ? 0, (a * 999983).floor + 5));
		var penta = fiveOf.(r, nil);
		var steps = [[0, 6, 12, 20, 24], [2, 8, 14, 16, 26], [0, 3, 6, 16, 22], [4, 10, 12, 22, 28], [0, 8, 11, 14, 24],
			[2, 6, 16, 19, 22]][(rn.value * 6).floor.asInteger.min(5)];
		var k = 3 + (rn.value * 3).floor.asInteger.min(2), idx = 2 + (rn.value * 3).floor.asInteger.min(2);
		steps = steps.keep(k);
		steps.collect { |st, i|
			var last = i == (k - 1), len = if(last) { 7 } { ((steps[i + 1] - st) - 0.5).min(6) };
			var semi;
			if(i > 0) { idx = (idx + [-2, -1, -1, 1, 1, -1][(rn.value * 6).floor.asInteger.min(5)]).clip(0, 6) };
			// (The fifth where these five have it: on the two exotic
			// scales, `x_exotic_scale`, the fourth place is the fourth or
			// the raised fourth, and a third of the hooks ended on it,
			// held for seven sixteenths.)
			if(last) { idx = [0, penta.indexOf(7) ? 3, 5][(rn.value * 3).floor.asInteger.min(2)] };
			semi = penta[idx % 5] + (12 * (idx div: 5));
			[st, semi, len, if(i == 0) { 1 } { 0.75 + (rn.value * 0.2) }];
		};
	};

	// The horn's answer to that hook (`x_horn`): one to three notes an
	// octave under it, [step, semitones above the key's root, length in
	// steps, level]. It starts as the hook reaches its last note and has
	// the rest of the two bars: the fewer steps are left, the fewer notes.
	// The hook mostly falls, so the answer climbs, and it ends on whichever
	// of the root and the fifth the hook did not.
	answerOf = { |r, a, motif|
		var rn = ctx[\rngMake].(ctx[\seedMix].(r[\seed] ? 0, (a * 999983).floor + 6));
		var penta = pentaOf.(r[\mode]);
		var start = ((motif.last[0] + 2) / 2).ceil.asInteger * 2, space = 32 - start;
		var k = if(space >= 12) { 3 } { if(space >= 6) { 2 } { 1 } };
		var v1 = rn.value, v2 = rn.value, v3 = rn.value;
		var offs = if(k == 3) { [[0, 3, 6], [0, 4, 6], [0, 2, 6], [0, 3, 8]][(v1 * 4).floor.asInteger.min(3)] } {
			if(k == 2) { [[0, 3], [0, 4], [0, 2]][(v1 * 3).floor.asInteger.min(2)] } { [0] } };
		// Up to the fifth, or up to the octave.
		var target = if((motif.last[1] % 12) == 0) { 3 } { 5 };
		k.collect { |i|
			var last = i == (k - 1), st = start + offs[i];
			var idx = (target - (k - 1 - i) - if((i == 0) and: { k > 1 } and: { v2 < 0.4 }) { 1 } { 0 }).max(0);
			var len = if(last) { (space - offs[i] + 2).clip(2, 7) } { (offs[i + 1] - offs[i]) - 0.5 };
			[st, penta[idx % 5] + (12 * (idx div: 5)), len, if(last) { 1 } { 0.8 + (v3 * 0.15) }];
		};
	};

	// The lead's phrasing (`x_lead_feel`; NEXT_GEN_SOUNDS.md, 1C): how the
	// notes of a hook (or of the horn's answer) are played as a phrase,
	// one entry a note. At 0 the sequencer does not ask, and every note is
	// the note it was. It has a generator of its own, four numbers a note
	// whatever comes of them, so it moves nothing else.
	//   gain   the phrase swells and falls away: 0.82, 1.05, 0.92 and 0.72
	//          of the level over its length, by as much as the dial is up
	//   slur   the note is joined to the one before, where that is within
	//          a fourth and a quarter note: at odds of 65% of the dial. It
	//          glides from that note over `slide` (45 to 85 ms at full),
	//          and the one before is held 0.35 of a sixteenth longer
	//   late   every note but the first is up to 24 ms behind the beat
	//   grace  the middle note, where it is not slurred, has at odds of a
	//          quarter of the dial a soft note of the scale's next step up
	//          ahead of it by `lead` (45 to 65 ms), and glides out of it
	// The slur and the glide are heard on the four newer lead instruments
	// and on the newer horn; the melodica and the horn as they were have
	// no glide, and get the rest.
	leadPhrase = { |r, a, notes, salt, feel|
		var rn = ctx[\rngMake].(ctx[\seedMix].(r[\seed] ? 0, (a * 999983).floor + salt));
		var k = notes.size, arch = [0.82, 1.05, 0.92, 0.72];
		notes.collect { |e, i|
			var u1 = rn.value, u2 = rn.value, u3 = rn.value, u4 = rn.value;
			var x = if(k > 1) { i / (k - 1) * 3 } { 1 }, j = x.floor.asInteger.min(2);
			var arc = arch[j] + ((arch[j + 1] - arch[j]) * (x - j));
			var near = (i > 0) and: { (e[1] - notes[(i - 1).max(0)][1]).abs <= 5 } and: { (e[0] - notes[(i - 1).max(0)][0]) <= 4 };
			var slur = near and: { u1 < (0.65 * feel) };
			(gain: 1 + ((arc - 1) * feel), slur: slur, slide: (0.045 + (0.04 * u2)) * feel, late: if(i == 0) { 0 } { u3 * 0.024 * feel },
				grace: (i > 0) and: { i == (k div: 2) } and: { slur.not } and: { u4 < (0.25 * feel) }, lead: 0.045 + (0.02 * u2));
		};
	};
	// The next note up of the riddim's five, for a grace note.
	// (`five`: the five the phrase is written on where they are not the
	// riddim's own, `x_exotic_scale`. A note that was not in the riddim's
	// five was answered with the second note of the bottom octave: a
	// grace note from an octave under.)
	stepUp = { |r, semi, five|
		var penta = five ? pentaOf.(r[\mode]), deg = 20.collect { |j| penta[j % 5] + (12 * (j div: 5)) };
		deg[(deg.indexOf(semi.round.asInteger) ? 0) + 1];
	};

	// MORE_CREATIVE_SOUNDS.md, batch 6 and 3B: what the lead's styles and
	// the voice share. Each is as before with its dial at 0.

	// Which groove palette (`x_world_rhythm`): 0 the figures there were;
	// then by fifths Brazil's, West Africa's bells, a Gnawa lope, broken
	// beat, and Euclid's that turn.
	palOf = { var w = ctx[\deskGet].(\x_world_rhythm) ? 0; if(w < 0.1) { 0 } { (w * 5).round.asInteger.clip(1, 5) } };
	// Figure `i` of four of a palette: the sixteenths of a bar that sound.
	// The last palette's are five, seven and nine hits spread as evenly
	// as sixteen steps allow, begun one step later every eight bars.
	worldFig = { |pal, i, bar|
		if(pal >= 5) {
			var k = [5, 7, 9, 7][i % 4], rot = (bar div: 8) + (i % 4);
			k.collect { |j| (((j * 16) div: k) + rot) % 16 };
		} {
			[
				[[0, 3, 6, 8, 11, 14], [0, 3, 6, 10, 12], [0, 3, 6, 9, 12, 14], [0, 3, 7, 10, 14]],
				[[0, 3, 6, 10, 13], [0, 2, 5, 7, 9, 12, 14], [0, 3, 5, 7, 10, 12, 14], [0, 2, 4, 7, 9, 11, 14]],
				[[0, 3, 5, 7, 9, 12, 15], [0, 3, 6, 7, 10, 13, 15], [0, 2, 5, 7, 10, 12, 15], [0, 3, 5, 8, 10, 13]],
				[[0, 3, 5, 8, 11, 14], [0, 3, 5, 8, 11, 13], [0, 2, 5, 8, 11, 14], [0, 3, 6, 8, 11, 14]],
				[[0, 3, 6, 10, 13, 15], [0, 3, 6, 9, 12], [0, 3, 7, 10, 13], [0, 2, 5, 8, 11, 15]]
			][pal][i % 4];
		};
	};
	// The five notes the leads and the voice are made of
	// (`x_exotic_scale`): the riddim's own; from a sixth, the Hijaz's
	// first five (a flat second under a major third); from a half, the
	// double harmonic's (a raised fourth); and at the top the riddim's
	// own but for the four bars before a drop, which are in whole tones.
	// (`n` nil: no drop is looked for, for a hook written once.)
	fiveOf = { |r, n|
		var x = ctx[\deskGet].(\x_exotic_scale) ? 0;
		if(x < 0.17) { pentaOf.(r[\mode]) } {
			if(x < 0.5) { [0, 1, 4, 5, 7] } {
				if(x < 0.84) { [0, 2, 3, 6, 7] } {
					var bi = if(n.notNil) { (ctx[\buildInfo] !? { |f| f.(r, n) }) } { nil };
					if(bi.notNil and: { bi[\active] } and: { bi[\inBuild] } and: { ((bi[\buildBars] * 16) - bi[\buildStep]) <= 64 }) { [0, 2, 4, 6, 8] } { pentaOf.(r[\mode]) };
				};
			};
		};
	};
	// The scale for the arpeggio and for what the singing drums and the
	// vocoder are tuned to (`x_exotic_scale` with `x_scale_wide` up): a
	// note of the chord that is not in the Hijaz's seven notes, or the
	// double harmonic's, is moved a semitone to one that is (up, where
	// that is one; else down). So a minor chord's third is the Hijaz's
	// major third in these parts as it is in the lead. With the riddim's
	// own scale, or the whole tones before a drop, nothing moves.
	scaleSnap = { |hz, r|
		var x = ctx[\deskGet].(\x_exotic_scale) ? 0;
		var seven = if((x < 0.17) or: { x >= 0.84 } or: { (ctx[\deskGet].(\x_scale_wide) ? 1) <= 0.5 }) { nil } { if(x < 0.5) { [0, 1, 4, 5, 7, 8, 10] } { [0, 2, 3, 6, 7, 8, 11] } };
		if(seven.isNil) { hz } {
			var pc = (hz.cpsmidi.round - r[\root]).asInteger % 12;
			if(seven.includes(pc)) { hz } { hz * (2 ** (if(seven.includes((pc + 1) % 12)) { 1 } { -1 } / 12)) };
		};
	};
	// The evolving cell (`x_mutate`): what becomes of place `pos` of a
	// figure in bar `bar`, which sounds as written if `hit`. The first
	// four bars of every sixteen are the figure as written (home); in the
	// next eight a hit may be left out (12% at full), a place between
	// hits may sound softly (6%), a note may be moved to the flat second,
	// the ninth or the octave (15%), or be played twice, a thirty-second
	// apart (10%); in the last four all of that is 1.8 times as likely.
	// What happens is the same for the four bars. Never the one.
	mutOf = { |seed, bar, pos, hit|
		var x = ctx[\deskGet].(\x_mutate) ? 0, ph = bar % 16;
		var amt = x * if(ph < 4) { 0 } { if(ph >= 12) { 1.8 } { 1 } }, key = ((bar div: 4) * 64) + pos;
		if((amt <= 0) or: { pos == 0 }) { (play: hit, flip: nil, ratchet: false, soft: false) } {
			if(hit) {
				if(hash.(seed, key, 5507) < (0.12 * amt)) { (play: false, flip: nil, ratchet: false, soft: false) } {
					(play: true, flip: if(hash.(seed, key, 5511) < (0.15 * amt)) { [1, 14, 12][(hashM.(seed, key, 5512) * 3).floor.asInteger.min(2)] } { nil },
						ratchet: hashM.(seed, key, 5513) < (0.1 * amt), soft: false);
				};
			} {
				(play: hash.(seed, key, 5509) < (0.06 * amt), flip: nil, ratchet: false, soft: true);
			};
		};
	};
	// Hit by hit across the speakers (`x_stereo_move`): where the `k`th
	// note of a lead or of the voice is put, one of five places in turn,
	// as far as the dial (and half of that with Spread at 0). Nil at 0.
	hopPan = { |k|
		var mv = ctx[\deskGet].(\x_stereo_move) ? 0;
		if(mv <= 0) { nil } { [-0.75, 0.65, -0.25, 0.85, 0][k % 5] * mv * (0.5 + (0.5 * (ctx[\deskGet].(\x_spread) ? 0))) };
	};
	// The lead's other ways of playing (`x_lead_style`; MORE_CREATIVE_
	// SOUNDS.md, 2B), in place of the two-bar hook, wherever the story
	// has let the lead in:
	//   from an eighth   an ostinato. One note, the root, and now and then
	//          one other (the flat second or the fifth, one for the
	//          visit), on a cell of five, seven or sixteen sixteenths that
	//          goes round against the bar (with a groove palette up, a
	//          figure of that); how hard each place of the cell is played
	//          is its own, from 0.35 to 1.25, the cell's first place the
	//          hardest, and its length from half a sixteenth to 1.7
	//   from four tenths   fog calls. One long note every four bars, six
	//          to fourteen sixteenths, and at six in ten a second two bars
	//          on that glides up or down from the first over a quarter to
	//          six tenths of a second; the root, the fifth, the third or
	//          the flat seventh
	//   from seven tenths   sparks. In six bars of ten, two to four quick
	//          sixteenths that end the bar, up or down the five notes,
	//          to the right
	leadStyle = { |vz, n, when, r, trim, tone|
		var style = ctx[\deskGet].(\x_lead_style) ? 0, rel = n - vz[\from], bar = n div: 16, step = n % 16, seed = r[\seed] ? 0;
		var ka = ((vz[\a] ? 0.5) * 1000).floor, base = r[\root] + 36, pal = palOf.value;
		var hop = { |k, else| var p = hopPan.(k); if(p.notNil) { [\pan, p] } { else ? [] } };
		case
		{ style < 0.4 } {
			var len = if(pal > 0) { 16 } { [5, 7, 16][(hash.(seed, ka, 5601) * 3).floor.asInteger.min(2)] };
			var pos = rel % len;
			var cell = if(len == 5) { [0, 2, 3] } { if(len == 7) { [0, 2, 4, 5] } {
				worldFig.(pal, (hashM.(seed, ka, 5602) * 4).floor.asInteger.min(3) + (bar % 2), bar) } };
			var mu = mutOf.(seed, bar, pos, cell.includes(pos));
			if(mu[\play]) {
				var h = hash.(seed, ka + pos, 5603), h2 = hashM.(seed, ka + pos, 5604);
				var alt = [1, 7][(hashM.(seed, ka, 5605) * 2).floor.asInteger.min(1)];
				var semi = mu[\flip] ? if(h2 < 0.25) { alt } { 0 };
				var vel = if(mu[\soft]) { 0.35 } { if(pos == 0) { 1.25 } { 0.35 + (0.75 * h) } };
				note.(\melodica, when, [\freq, (base + semi).midicps, \dur, stepDur * (0.5 + (1.2 * h2)), \amp, vel * 0.8 * trim] ++ tone ++ hop.(pos));
				if(mu[\ratchet]) {
					note.(\melodica, when + (stepDur * 0.5), [\freq, (base + semi).midicps, \dur, stepDur * 0.4, \amp, vel * 0.5 * trim] ++ tone ++ hop.(pos + 1));
				};
			};
		}
		{ style < 0.7 } {
			var q = rel % 64, blk = rel div: 64, set = [0, 7, if(isMajor.(r[\mode])) { 4 } { 3 }, 10];
			var pick = { |j| set[(hashM.(seed, ka + (blk * 2) + j, 5611) * 4).floor.asInteger.min(3)] };
			if((q == 0) and: { (vz[\to] - n) >= 16 }) {
				note.(\melodica, when, [\freq, (base + pick.(0)).midicps, \dur, (6 + (hash.(seed, ka + blk, 5612) * 8).floor) * stepDur,
					\amp, 0.9 * trim] ++ tone ++ hop.(blk * 2));
			};
			if((q == 32) and: { (vz[\to] - n) >= 16 } and: { hashM.(seed, ka + blk, 5613) < 0.6 }) {
				note.(\melodica, when, [\freq, (base + pick.(1)).midicps, \dur, (6 + (hashM.(seed, ka + blk, 5614) * 8).floor) * stepDur,
					\amp, 0.8 * trim, \from, (base + pick.(0)).midicps, \slide, 0.25 + (0.35 * hashM.(seed, ka + blk, 5615)), \slur, 1] ++ tone ++ hop.((blk * 2) + 1));
			};
		}
		{
			if(hashM.(seed, ka + bar, 5621) < 0.6) {
				var k = 2 + (hashM.(seed, ka + bar, 5622) * 3).floor.asInteger.min(2);
				var s0 = (16 - k) - [0, 1, 2, 0][(hashM.(seed, ka + bar, 5623) * 4).floor.asInteger.min(3)], i = step - s0;
				if((i >= 0) and: { i < k }) {
					var five = fiveOf.(r, n), dir = if(hashM.(seed, ka + bar, 5625) < 0.5) { 1 } { -1 };
					var idx = ((hashM.(seed, ka + bar, 5624) * 3).floor.asInteger.min(2) + 2 + (i * dir)).clip(0, 6);
					note.(\melodica, when, [\freq, (base + five[idx % 5] + (12 * (idx div: 5))).midicps, \dur, stepDur * 0.45,
						\amp, (0.7 + (0.3 * hash.(seed, ka + n, 5626))) * trim] ++ tone ++ hop.(i, [\pan, 0.45]));
				};
			};
		};
	};

	// The kick by version (`x_kick_ver`). A riddim's three thirds are its
	// versions (see the conductor). The first has the kick as the riddim
	// was written. For each of the other two the dial is the odds that the
	// kick is played another way, one of four for its skeleton, a bar or
	// two bars long: a pickup into the next bar, a soft hit before the
	// drop, or the skeleton next to it (a one-drop that gains its downbeat,
	// a steppers that halves). The loudest hit stays where it was, since
	// that is the one the conductor throws.
	kickVar = (
		onedrop: [
			[[[8, 1], [14, 0.55]]],
			[[[8, 1]], [[8, 1], [11, 0.5]]],
			[[[0, 0.8], [8, 1]]],
			[[[8, 1], [10, 0.6]], [[8, 1]]]
		],
		rockers: [
			[[[0, 1], [8, 0.95], [14, 0.55]]],
			[[[0, 1], [6, 0.5], [8, 0.95]]],
			[[[0, 1], [8, 0.95]], [[0, 1], [3, 0.5], [8, 0.95], [11, 0.5]]],
			[[[0, 1], [4, 0.8], [8, 0.95], [12, 0.8]]]
		],
		steppers: [
			[[[0, 1], [8, 1]]],
			[[[0, 1], [4, 0.9], [8, 1], [12, 0.9], [14, 0.55]]],
			[[[0, 1], [4, 0.9], [8, 1], [12, 0.9]], [[0, 1], [4, 0.9], [8, 1], [11, 0.55], [12, 0.9]]],
			[[[0, 1], [4, 0.9], [7, 0.5], [8, 1], [12, 0.9]]]
		]
	);
	// The kick's pattern at a bar, or nil where it is the riddim's own.
	kickFor = { |r, bar|
		var x = ctx[\deskGet].(\x_kick_ver) ? 0, total = (r[\bars] - (r[\airlock] ? 0)).max(1);
		var ver = ((bar * 3) div: total).clip(0, 2), list = kickVar[r[\skeleton]], seed = r[\seed] ? 0;
		// Four on the floor and dancehall keep their four kicks: the
		// version that halves the steppers is not theirs. Nor is it with
		// Steppers (`x_steppers`) at full, where four kicks are the point.
		if(list.notNil and: { r[\feel].notNil } and: { (r[\feel][9] > 0.5) or: { r[\feel][11] > 0.5 } or: { (r[\feel][17] ? 0) >= 0.99 } }) { list = list.drop(1) };
		if((x <= 0) or: { ver == 0 } or: { list.isNil } or: { hash.(seed, ver, 91) >= x }) { nil } {
			// (`hashM`: with `hash` this draw went with the one above, and
			// the middle third was one variation on nearly every track.)
			var i = (hashM.(seed, 1, 92) * list.size).floor.asInteger.min(list.size - 1);
			// The last third never has the middle third's.
			if(ver == 2) { i = (i + 1 + (hashM.(seed, 2, 92) * (list.size - 1)).floor.asInteger.min(list.size - 2)) % list.size };
			list[i];
		};
	};
	ctx[\kickFor] = kickFor;

	// What one visitor plays on step n. `vz` is a reveal: (voice, from, to,
	// a), in sixteenths from the riddim's start, `from` on a bar line.
	visit = { |vz, n, when, r, chord, trim, tone|
		var rel = n - vz[\from], bar = n div: 16, step = n % 16, seed = r[\seed] ? 0, a = vz[\a] ? 0.5;
		switch(vz[\voice],
			\melodica, { if((ctx[\deskGet].(\x_lead_style) ? 0) >= 0.125) { leadStyle.(vz, n, when, r, trim, tone) } {
				var feel = ctx[\deskGet].(\x_lead_feel) ? 0, ph, mo;
				// (Hit by hit across the speakers, `x_stereo_move`.)
				var hop = { |k| var p = hopPan.(k); if(p.notNil) { [\pan, p] } { [] } };
				if(vz[\motif].isNil) { vz[\motif] = motifOf.(r, a) };
				mo = vz[\motif];
				if(feel > 0) { ph = leadPhrase.(r, a, mo, 3719, feel) };
				mo.do { |e, i|
					// The last time round, only its first two notes: it trails off.
					var lastLap = (vz[\to] - n) <= 32;
					if((e[0] == (rel % 32)) and: { lastLap.not or: { e[0] < 14 } }) {
						if(ph.isNil) {
							note.(\melodica, when, [\freq, (r[\root] + 36 + e[1]).midicps, \dur, e[2] * stepDur,
								\amp, e[3] * trim] ++ tone ++ hop.(i));
						} {
							// As a phrase (`leadPhrase`).
							var p = ph[i], nx = ph[i + 1];
							var joined = nx.notNil and: { nx[\slur] } and: { lastLap.not or: { mo[i + 1][0] < 14 } };
							var more = if(p[\slur]) { [\from, (r[\root] + 36 + mo[i - 1][1]).midicps, \slide, p[\slide], \slur, 1] } {
								if(p[\grace]) { [\from, (r[\root] + 36 + stepUp.(r, e[1], fiveOf.(r, nil))).midicps, \slide, 0.03, \slur, 1] } { [] } };
							note.(\melodica, when + p[\late], [\freq, (r[\root] + 36 + e[1]).midicps,
								\dur, (e[2] + if(joined) { 0.35 } { 0 }) * stepDur, \amp, e[3] * p[\gain] * trim] ++ tone ++ more ++ hop.(i));
						};
					};
					// A grace note is sent a step ahead of the note it leads to.
					if(ph.notNil and: { ph[i][\grace] } and: { e[0] == ((rel + 1) % 32) } and: { (n + 1) < vz[\to] }
							and: { ((vz[\to] - (n + 1)) > 32) or: { e[0] < 14 } }) {
						var p = ph[i], at = when - (if(n.odd) { swingOdd } { 0 }) + stepDur + (if(n.even) { swingOdd } { 0 }) + p[\late] - p[\lead];
						note.(\melodica, at, [\freq, (r[\root] + 36 + stepUp.(r, e[1], fiveOf.(r, nil))).midicps, \dur, p[\lead],
							\amp, e[3] * p[\gain] * 0.5 * trim] ++ tone ++ hop.(i));
					};
				};
			} },
			\perc, {
				// The heartbeat, low: one-two, one-two. Over it a higher
				// drum that talks, different in each pair of bars, and a
				// shaker on the offbeats.
				var low = (r[\root] + 24).midicps, h = hash.(seed, (a * 1000).floor + (bar % 2), step);
				// (With a groove palette up, `x_world_rhythm`, the drum that
				// talks is on a figure of the palette, but for the places
				// the heartbeat has.)
				var pal = palOf.value;
				var talks = if(pal > 0) { worldFig.(pal, (a * 1000).floor.asInteger + (bar % 2), bar).includes(step) and: { [0, 2, 8, 10].includes(step).not } }
					{ [3, 5, 6, 7, 11, 13, 14, 15].includes(step) and: { h < 0.35 } };
				[[0, 1], [2, 0.6], [8, 0.9], [10, 0.55]].do { |e|
					if(e[0] == step) { note.(\perc, when, [\freq, low, \amp, e[1] * trim, \decay, 0.2, \slap, 0.1, \pan, -0.2] ++ tone) };
				};
				if(talks) {
					note.(\perc, when, [\freq, (r[\root] + 36 + [0, if(isMajor.(r[\mode])) { 4 } { 3 }, 7, 5][(h * 11.43).floor.asInteger.min(3)]).midicps,
						\amp, (0.5 + (h * 0.8)) * trim, \decay, 0.1, \slap, 0.35, \pan, 0.3] ++ tone);
				};
				if([2, 6, 10, 14].includes(step)) {
					note.(\perc, when, [\amp, 0.3 * trim, \shake, 1, \pan, 0.1] ++ tone);
				};
			},
			\sigh, {
				if(((rel % 32) == 0) and: { (vz[\to] - n) >= 16 }) {
					var hz = chordHz.(chord, 60, 4);
					note.(\sigh, when, [\freqs, [hz[0], hz[2 % hz.size]], \dur, (vz[\to] - n).min(32) * stepDur * 0.9,
						\amp, trim, \deep, tone[3]]);
				};
			},
			\horn, {
				// Its last time round the horn has the last word: one note,
				// held, that falls off at its end.
				var lastLap = (vz[\to] - n) <= 32;
				var feel = ctx[\deskGet].(\x_lead_feel) ? 0, ph, an;
				if(vz[\answer].isNil) { vz[\answer] = answerOf.(r, a, motifOf.(r, a)) };
				an = vz[\answer];
				if(feel > 0) { ph = leadPhrase.(r, a, an, 3720, feel) };
				an.do { |e, i|
					var final = i == (an.size - 1);
					if((e[0] == (rel % 32)) and: { lastLap.not or: { final } }) {
						if(ph.isNil) {
							note.(\horn, when, [\freq, (r[\root] + 24 + e[1]).midicps,
								\dur, e[2] * stepDur * if(lastLap) { 1.4 } { 1 }, \amp, e[3] * trim,
								\fall, if(lastLap) { 1 } { 0 }] ++ tone);
						} {
							// As a phrase (`leadPhrase`). The last word, alone,
							// is joined to nothing.
							var p = ph[i], nx = ph[i + 1], joined = lastLap.not and: { nx.notNil } and: { nx[\slur] };
							var more = if(lastLap) { [] } { if(p[\slur]) { [\from, (r[\root] + 24 + an[i - 1][1]).midicps, \slide, p[\slide], \slur, 1] } {
								if(p[\grace]) { [\from, (r[\root] + 24 + stepUp.(r, e[1])).midicps, \slide, 0.03, \slur, 1] } { [] } } };
							note.(\horn, when + p[\late], [\freq, (r[\root] + 24 + e[1]).midicps,
								\dur, ((e[2] * if(lastLap) { 1.4 } { 1 }) + if(joined) { 0.35 } { 0 }) * stepDur, \amp, e[3] * p[\gain] * trim,
								\fall, if(lastLap) { 1 } { 0 }] ++ tone ++ more);
						};
					};
					if(ph.notNil and: { ph[i][\grace] } and: { e[0] == ((rel + 1) % 32) } and: { (vz[\to] - (n + 1)) > 32 }) {
						var p = ph[i], at = when - (if(n.odd) { swingOdd } { 0 }) + stepDur + (if(n.even) { swingOdd } { 0 }) + p[\late] - p[\lead];
						note.(\horn, at, [\freq, (r[\root] + 24 + stepUp.(r, e[1])).midicps, \dur, p[\lead],
							\amp, e[3] * p[\gain] * 0.5 * trim, \fall, 0] ++ tone);
					};
				};
			},
			\drone, {
				// One note for the whole visit, on the root two octaves up,
				// its fifth, and the ninth (the flat second in Phrygian).
				// (A key change inside the visit ends the note, and it
				// begins again in the new key.)
				var kb = { |b| keyAtBar.(r, b) };
				if((rel == 0) or: { (step == 0) and: { kb.(bar) != kb.(bar - 1) } }) {
					var hz = r[\root].midicps * 4, end = vz[\to], b = bar + 1;
					while { (b * 16) < end } { if(kb.(b) != kb.(b - 1)) { end = b * 16 } { b = b + 1 } };
					note.(\drone, when, [\freqs, [hz, hz * 1.5, hz * if(r[\mode] == \phrygian) { 16 / 15 } { 9 / 8 }],
						\dur, (end - n) * stepDur, \amp, trim, \deep, tone[3]]);
				};
			},
			\siren, {
				if(rel == 0) {
					var lo = 450 + (a * 250);
					note.(\siren, when, [\dur, (vz[\to] - vz[\from]) * stepDur, \lo, lo, \hi, lo * (1.6 + (((a * 7) % 1) * 0.8)),
						\rate, [0.5, 1, 1, 2][(((a * 17) % 1) * 4).floor.asInteger.min(3)] / (stepDur * 4),
						\shape, (((a * 13) % 1) * 3).floor.min(2), \fall, if(((a * 29) % 1) < 0.4) { 1 } { 0 }, \amp, trim]);
				};
			}
		);
	};

	// A clock that follows the language's logical time exactly, set from
	// the wall clock when the band starts, so notes keep sample-exact
	// spacing. `offset` shifts it, for rendering another moment.
	// (It is set against the real clock, `Main.elapsedTime`, and not the
	// logical one: when the language has been held up, logical time is
	// behind, and a clock set by it would send its first notes late.)
	wallNow = { wall0 + (thisThread.seconds - logical0) + offset };

	// The map from a step to its time, where a dial of time is up; nil with
	// both at rest, and then a step's time is the step times `baseDur` and
	// nothing here is read.
	//   The tempo lift (`x_lift`): the track is a little slower before the
	// main drop (the conductor's to name: `mainAt`) and a little faster
	// after it, by up to 3% at full on the shorter side and by so much less
	// on the longer that the band ends when it did: M steps at the slow
	// tempo and the rest at the fast take the time they all took. With no
	// main drop (or the conductor off) there is no lift.
	//   Slowing into the wash (`x_rit`): the last two bars before the wash
	// has every voice out slow down, to 70% of the tempo at full, by the
	// square of the way. The time that adds (a beat, about, at full) is
	// taken out of the airlock, whose steps are that much shorter, so the
	// riddim ends when it did and the timetable does not move; never more
	// than half the airlock, and with no airlock there is no slowing. The
	// echo's time stays: through the wash it is the conductor's.
	//   Answers [[step, seconds] ..., a sixteenth at the riddim's tempo, the
	// main drop or nil, a sixteenth before it and after]: straight lines
	// between the points, and the riddim's tempo after the last.
	warpFor = { |r, start|
		var xL = ctx[\deskGet].(\x_lift) ? 0, xR = ctx[\deskGet].(\x_rit) ? 0;
		// Mix (`x_mix`): the tempo glides to the next track's over the last
		// bars of this one, a straight line from step to step, and the
		// track is as much longer or shorter as that makes it
		// (`riddimSeconds` in clock.scd, which the timetable is laid by).
		var glide = r !? { r[\mixOut] };
		if(glide.notNil and: { glide[\glide].not or: { (r[\airlock] ? 0) != 0 } }) { glide = nil };
		if(r.isNil or: { (xL <= 0) and: { xR <= 0 } and: { glide.isNil } }) { nil } {
			var base = 60 / r[\bpm] / 4, all = r[\bars] * 16, end = (r[\bars] - (r[\airlock] ? 0)) * 16;
			var gap = (ctx[\deskGet].(\feel_gap) ? 1).clip(0, 1), main = nil, key;
			// (The wash is the conductor's. With it off nothing goes out
			// before the airlock, and the slowing runs into that: ending
			// where the wash would have gone quiet, the whole band was
			// back at tempo for a bar or two before the end.)
			var auto = (ctx[\deskGet].(\cond_auto) ? 0) > 0.5;
			if(xL > 0) {
				ctx[\condEnsure] !? { |f| f.(r, start) };
				main = ctx[\mainAt] !? { |f| f.(r) };
				if(main.notNil and: { (main <= 0) or: { main >= end } }) { main = nil };
			};
			key = [r[\seed], r[\bpm], r[\bars], r[\airlock], xL, xR, main, gap, auto, glide !? { glide[\bpm] }, glide !? { glide[\bars] }];
			if(key != warpKey) {
				var d1 = base, d = base, pts = List[[0, 0.0]], tNow = 0.0, nNow = 0;
				var go = { |n, dur| if(n > nNow) { tNow = tNow + ((n - nNow) * dur); nNow = n; pts.add([n, tNow]) } };
				var total = end div: 16, washLen = 8.min(total div: 4) * 16, glideFrom = nil;
				var quiet = if(auto) { ((end - washLen) + ((1 - (0.25 * gap)) * washLen)).ceil.asInteger } { end }, r0 = quiet - 32;
				if(main.notNil) {
					var e = 0.03 * xL, a, b;
					if(main >= (end - main)) { b = e; a = e * (end - main) / main } { a = e; b = e * main / (end - main) };
					d1 = base * (1 + a);
					d = base * (1 - b);
					go.(main, d1);
				};
				if((xR > 0) and: { all > end } and: { r0 > nNow } and: { quiet <= end }) {
					var slow = { |x, i| 1 / (1 - (0.3 * x * ((i + 1) / 32).squared)) };
					var x = xR, extra = 32.collect { |i| d * (slow.(xR, i) - 1) }.sum, cap = 0.5 * (all - end) * base;
					if(extra > cap) { x = xR * cap / extra };
					go.(r0, d);
					32.do { |i| go.(r0 + i + 1, d * slow.(x, i)) };
				};
				if(glide.notNil) {
					// (From this part of the track's sixteenth to the next
					// track's, less what the lift has this part off by:
					// the bars of the glide last what the timetable says.)
					var n = (glide[\bars] * 16).min(end - nNow), to = d + (15 / glide[\bpm]) - base;
					glideFrom = end - n;
					go.(end - n, d);
					n.do { |i| go.(end - n + i + 1, d + ((to - d) * (i + 0.5) / n)) };
				};
				go.(end, d);
				if(all > end) { pts.add([all, all * base]) };
				warpMade = [pts.asArray, base, main, d1, d, glideFrom];
				warpKey = key;
			};
			warpMade;
		};
	};
	// The time of a step, in seconds from the riddim's start, and the step
	// at a time. With `warp` nil these are the old arithmetic exactly.
	timeOf = { |n|
		if(warp.isNil) { n * baseDur } {
			var pts = warp[0], last = pts.last;
			if(n >= last[0]) { last[1] + ((n - last[0]) * warp[1]) } {
				if(n <= 0) { n * warp[1] } {
					var i = pts.detectIndex { |pt| pt[0] > n }, a = pts[i - 1], b = pts[i];
					a[1] + ((n - a[0]) * (b[1] - a[1]) / (b[0] - a[0]));
				};
			};
		};
	};
	stepAt = { |t|
		if(warp.isNil) { t / baseDur } {
			var pts = warp[0], last = pts.last;
			if(t >= last[1]) { last[0] + ((t - last[1]) / warp[1]) } {
				if(t <= 0) { t / warp[1] } {
					var i = pts.detectIndex { |pt| pt[1] > t }, a = pts[i - 1], b = pts[i];
					a[0] + ((t - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
				};
			};
		};
	};
	// The bar the clock is in.
	barNow = {
		if(warp.isNil) { ((wallNow.() - riddimStart) / (baseDur * 16)).floor.asInteger } { (stepAt.(wallNow.() - riddimStart) / 16).floor.asInteger };
	};

	// The key a bar of a riddim is in, in semitones from its own: 0 with
	// `x_key` at rest, with the conductor off, and before any drop.
	keyAtBar = { |r, bar| (ctx[\keyAt] !? { |f| f.(r, bar) }) ? 0 };

	chordHz = { |chord, lowMidi, count, shift = 0|
		// Each chord note, moved into the octave starting at lowMidi.
		var notes = chord.collect { |semi|
			var m = riddim[\root] + semi + shift;
			while { m < lowMidi } { m = m + 12 };
			while { m >= (lowMidi + 12) } { m = m - 12 };
			m;
		}.sort;
		notes.keep(count).collect(_.midicps);
	};

	// The chord sounding now, for anything outside the band that wants to
	// be in key (the vocoder).
	ctx[\chordNow] = { |lowMidi = 55, count = 4|
		if(riddim.isNil) { [110, 130.8, 164.8, 196] } {
			var bar = barNow.().max(0);
			chordHz.(riddim[\chords][riddim[\chordBars][bar % riddim[\chordBars].size]], lowMidi, count, keyAtBar.(riddim, bar));
		};
	};
	ctx[\chordHz] = { |chord, lowMidi, count| chordHz.(chord, lowMidi, count) };

	at = { |pattern, bar| if(pattern.isNil or: { pattern.isEmpty }) { [] } { pattern[bar % pattern.size] } };

	// A riddim record as JSON, for the panel's marks.
	json = { |x|
		case
		{ x.isKindOf(Dictionary) } {
			"{" ++ x.keys.asArray.sort.collect { |k| k.asString.quote ++ ":" ++ json.(x[k]) }.join(",") ++ "}"
		}
		{ x.isKindOf(String) or: { x.isKindOf(Symbol) } } { x.asString.quote }
		{ x.isKindOf(SequenceableCollection) } { "[" ++ x.collect { |y| json.(y) }.join(",") ++ "]" }
		{ x.isNumber } { if(x.isInteger) { x.asString } { x.round(0.0001).asString } }
		{ "null" };
	};
	// The plan and its phrases are left out: they are long, and the seed
	// and the dials (`feel`) give them back.
	sendRiddim = {
		if(riddim.notNil) {
			var r = riddim.copy, bar = barNow.().max(0);
			var blk = blockAt.(riddim, bar);
			// With a plan, the bass plays the phrase of the block it is
			// in, and not the riddim's first sketch: a mark should hold
			// what was heard.
			if(blk.notNil and: { riddim[\bassPhrases].notNil }) {
				r[\patterns] = r[\patterns].copy;
				r[\patterns][\bass] = riddim[\bassPhrases][blk[\bass]];
				r[\block] = blk[\label].asString;
			};
			sentKey = [riddim[\seed], riddim[\feel], riddim[\bars], bar div: 8];
			[\plan, \bassPhrases, \midPhrases, \switches].do { |k| r.removeAt(k) };
			panelAddr.sendMsg('/sd/riddim', json.(r));
		};
	};

	setRiddim = { |r, startTime, force = false|
		// A riddim written again under a character dial keeps its tempo:
		// then the echo time is left alone, in case a hand has moved it.
		var moved = force or: { riddim.isNil } or: { riddim[\seed] != r[\seed] } or: { riddim[\bpm] != r[\bpm] };
		var changed = riddim.isNil or: { riddim[\seed] != r[\seed] } or: { riddim[\bars] != r[\bars] }
			or: { riddim[\feel] != r[\feel] };
		riddim = r;
		riddimStart = startTime;
		baseDur = 60 / r[\bpm] / 4;
		stepDur = baseDur;
		warp = warpFor.(r, startTime);
		lastBass = nil;
		lastMid = nil;
		slideNext = false;
		// The first bass note of a riddim is a return.
		if(moved) { bassQuiet = 0; bassArmed = true };
		if(changed) { manual = List.new };
		// The tunnel is tuned to the riddim's key.
		ctx[\tunnelRoot] !? { |f| f.(r[\root].midicps) };
		// The flanger (`x_chorus_kind`) sweeps over eight bars of it.
		ctx[\chorusBar] !? { |f| f.(stepDur * 16) };
		tunedKey = 0;
		// The echo is in time with the riddim: three sixteenths.
		if(moved) {
			ctx[\deskSet].(\tape_bpm, r[\bpm]);
			ctx[\deskSet].('echo.time', stepDur * 3);
		};
		if(changed) { sendRiddim.() };
	};

	// Schedule everything that happens on one step. n counts sixteenths
	// from the start of the riddim; `when` is seconds from now.
	//
	// Key change (`x_key`): where the conductor has the band in another key,
	// the step is played from a copy of the riddim with its root moved, so
	// that every voice that finds its pitch from the root follows, and the
	// riddim's own record, which the generator, the plan and the clock
	// read, is not touched. With the dial at rest the copy is never made.
	// The tunnel is tuned again where the key changes.
	playStep = { |n, when|
		var home = riddim, k;
		ctx[\condEnsure] !? { |f| f.(riddim, riddimStart) };
		// (Time: the step's own length, where a dial of time is up.)
		warp = warpFor.(riddim, riddimStart);
		stepDur = if(warp.isNil) { baseDur } { timeOf.(n + 1) - timeOf.(n) };
		k = keyAtBar.(home, n div: 16);
		if(k == 0) { playStepIn.(n, when) } {
			if(keyed.isNil or: { keyed[0] !== home } or: { keyed[1] != k }) {
				var c = home.copy;
				c[\homeRoot] = home[\root];
				c[\root] = home[\root] + k;
				keyed = [home, k, c];
			};
			riddim = keyed[2];
			protect { playStepIn.(n, when) } { riddim = home };
		};
		// The tease (`x_mix_tease`): over the last bars of a drum bridge
		// the next track's first hook, from its own record and in its
		// key, as that track will play it from the step the hook begins
		// on. The dial is how loud.
		(ctx[\teaseAt] !? { |f| f.(n) }) !? { |tz|
			var g = tz[0], next = tz[1], at = tz[2], from = (g[\b] ? 0).asInteger, n2 = from + (n - at);
			var chord = next[\chords][next[\chordBars][(n2 div: 16) % next[\chordBars].size]];
			var trim = ctx[\deskGet].(\band_trim).dbamp * (ctx[\deskGet].(\x_mix_tease) ? 0).clip(0, 1);
			visit.((voice: g[\voice], from: from, to: from + (g[\to] - at), a: g[\a] ? 0.5), n2, when + if(n.odd) { swingOdd } { 0 }, next, chord, trim,
				[\crunch, ctx[\deskGet].(\feel_crunch), \deep, ctx[\deskGet].(\feel_deep)]);
		};
		if(tracing.not and: { k != tunedKey }) {
			tunedKey = k;
			ctx[\tunnelRoot] !? { |f| f.((home[\root] + k).midicps) };
		};
	};
	playStepIn = { |n, when|
		var bar = n div: 16, step = n % 16, p = riddim[\patterns];
		var chord = riddim[\chords][riddim[\chordBars][bar % riddim[\chordBars].size]];
		// (`x_shuffle`: the odd sixteenths later still, by up to a fifth of
		// one, whatever the riddim's own swing: with four on the floor that
		// is none.)
		// The break (`x_break`; "Jungle and drum and bass" in spec.md). At 0
		// every note is as it was.
		//   x_break         how much of the break plays, in place of the
		//                   written kick, snare, hats, ghost notes and rolls
		//   x_break_double  a slot is a thirty-second and not a sixteenth:
		//                   the break at twice the riddim's tempo
		//   x_break_kind    which of six breaks
		//   x_break_chop    how often a cycle of it is re-cut, and how hard
		//   x_break_pitch   the three drums tuned together, in semitones
		//   x_break_swing   its odd slots later, up to a third of a slot
		//   x_break_grit    crunch up and decays down, toward a sampler
		//   x_break_squash  the quiet hits lifted toward the loud ones
		// At double time every voice plays straight: the riddim's swing
		// leans what are the break's off eighths, and its lag would drag
		// the break.
		// Half-time drops (`x_half_drop`; "New ground", batch 8; the
		// conductor's `storyAt` says which bars): for the peak after a drop
		// that drew it the drums change pace and the grid stays. A break at
		// double time plays at sixteenths; a break that is not, at double
		// time; and of the written drums the kick keeps every other hit
		// (the first, the third) and the backbeat every other one (the
		// second, the fourth), counted on through the bars, so that a one
		// drop has its kick in one bar and its snare in the next.
		var half = ((ctx[\deskGet].(\x_half_drop) ? 0) > 0) and: {
			ctx[\condEnsure] !? { |f| f.(riddim, riddimStart) };
			(((ctx[\storyAt] !? { |f| f.(riddim, bar) }) ? noStory)[\half]) ? false };
		var beatless = ctx[\beatlessAt].(riddim, bar);
		var xBreak = ctx[\deskGet].(\x_break) ? 0, brk = xBreak > 0, brkDouble = ((ctx[\deskGet].(\x_break_double) ? 0) > 0.5) != (half and: { brk });
		var halfKeep = { |pat, e, odd|
			half.not or: { brk } or: {
				var evs = at.(pat, bar).select { |x| (odd == 0) or: { x[1] >= 0.75 } };
				(((bar * evs.size) + evs.count { |x| x[0] < e[0] }) % 2) == odd;
			};
		};
		var straight = brk and: { brkDouble };
		var swing = if(step.odd) { ((if(straight) { 0 } { riddim[\swing] }) + ((ctx[\deskGet].(\x_shuffle) ? 0) * 0.2)) * stepDur } { 0 };
		// (What an odd step is late by, for a grace note sent a step ahead: `visit`.)
		var swingAll = (swingOdd = ((if(straight) { 0 } { riddim[\swing] }) + ((ctx[\deskGet].(\x_shuffle) ? 0) * 0.2)) * stepDur);
		var trim = ctx[\deskGet].(\band_trim).dbamp;
		var t = when + swing, td = t + if(straight) { 0 } { riddim[\lag] }, tOuter = t;
		// The character dials for the sound, read at every step so that
		// they are heard on the next note.
		var get = ctx[\deskGet], crunch = get.(\feel_crunch) ? 0, deep = get.(\feel_deep) ? 0;
		var organic = ctx[\feelFlip].(get.(\feel_synth) ? 1);
		var tone = [\crunch, crunch, \deep, deep], chordTone = tone ++ [\organic, organic];
		// Synth down: the chord voices also sit further back, to -5 dB.
		var back = trim * (1 - (organic * 0.44));
		// Wander: every voice's tone drifts slowly as the bars go by. Each
		// drift is a function of the seed and the bar, so it is the same
		// on every hearing.
		var wander = get.(\feel_wander) ? 0, seed = riddim[\seed] ? 0, pos = bar + (step / 16);
		var dr = { |chan, period, span| (drift.(seed, chan, pos, period) - 0.5) * 2 * span * wander };
		// The stab's filter, the hat's length and the snare's tone drift by
		// a dial of their own (`x_drift`; they were Wander's at first).
		var xDrift = get.(\x_drift) ? 0.7;
		var dr2 = { |chan, period, span| (drift.(seed, chan, pos, period) - 0.5) * 2 * span * xDrift };
		var mono = (get.(\x_mono_bass) ? 0) > 0.5, phaser = get.(\x_phaser) ? 0;
		// The second batch of experiments (the Lab's "New ideas"). Each at
		// 0 leaves every note as it was.
		//   x_voicing  how many four-bar stretches spread the chord another way
		//   x_ghosts   the drummer's hands: ghost notes, uneven hits, loose time
		//   x_octave   how many eight-bar blocks drop their downbeat an octave
		//   x_tail     the ends of long bass notes bend down
		var xVoic = get.(\x_voicing) ? 0, xGhost = get.(\x_ghosts) ? 0, xOct = get.(\x_octave) ? 0, xTail = get.(\x_tail) ? 0;
		// The contemporary batch ("Contemporary dub" in spec.md). Each at 0
		// leaves every note as it was.
		//   x_chord_fm  the stab, and some of the skank, as a struck metal chord
		//   x_fold      the bass's character folded back on itself
		//   x_micro     clicks and taps in five or seven against the bar
		//   x_stutter   a quick roll of snare hits into every fourth bar's turn
		//   x_ext9      a ninth or an eleventh in place of one note of the chord
		//   x_b2_bass   on Phrygian riddims, the bass's last note before a
		//               new phrase goes up to the flat second and slides home
		var xFm = get.(\x_chord_fm) ? 0, xFold = get.(\x_fold) ? 0, xMicro = get.(\x_micro) ? 0;
		var xStut = get.(\x_stutter) ? 0, xExt = get.(\x_ext9) ? 0, xB2 = get.(\x_b2_bass) ? 0;
		var xDriveHat = get.(\x_drive_hat) ? 0, xSeq = get.(\x_seq) ? 0, xSquelch = get.(\x_squelch) ? 0;
		var xTrip = get.(\x_triplets) ? 0;
		// The shared pocket (`x_pocket`): the upper parts keep a few fixed
		// relationships in time, length and weight, the same in every bar,
		// so that they are heard as players who play together; the kick
		// and the bass are left on the grid. A riddim with swing or lag
		// gets the dub pocket: the rim sits behind, the skank a little
		// ahead, the offbeat hat just behind, and the organ lets go early
		// to leave room for the next hit. A straight one (four on the
		// floor, dancehall) gets the club pocket: the closed hats lead the
		// open ones, the clap sits back, and in every second bar the clap
		// on four is heavier and the hat after it shorter, to show where
		// the bar turns. At full the offsets are 2 to 5 ms. And the eighth
		// bar of some blocks has one small departure, the same kind for
		// sixteen bars: the hats take a breath from beat four, the rim
		// adds a soft pickup, or one hit is missed. At 0 nothing changes.
		var xSubj = get.(\x_subject) ? 0;
		// House (the Lab's House section). Each at 0 leaves every note as it
		// was.
		//   x_kick_punch   the kick shorter and harder (band.scd)
		//   x_clap         the backbeat's snare gives way to a clap
		//   x_shaker       a shaker on every sixteenth, on the hat's strip
		//   x_congas       a two-bar loop of congas and toms on the hand
		//                  drums' strip
		//   x_house_chords the riddim's stab plays a chord riff of two bars
		//                  in place of its one or two hits, some of its
		//                  chords moved whole to another degree
		//   x_riff_busy    which riff, from a single stab to a piano riff
		//   x_piano        how much of that riff the piano plays
		//   x_bass_layer   a keyboard over the bass's body (`x_bass_kind`:
		//                  organ, pluck or reese)
		//   x_riser        noise that climbs into every sixteenth bar and
		//                  some eighth bars, and a crash on the one
		//   x_vox          vocal chops, a figure of two bars
		// Now and then (`x_some_clap`, `x_some_shaker`, `x_some_clave`; Eli,
		// 2026-12-31: a clap "maybe a once in a while thing", "shaker
		// sometimes", "clave sometimes. rarely tho"): the dial is the share
		// of tracks that have it, where the preset itself has none. A
		// track that has it has it all through: the clap and the shaker at
		// 50%, the clave as the main hits of one of the two machine
		// percussion figures that have one, and no cowbell or tom.
		// The machine's clap (`x_clap_machine`): by so much every clap is the
		// drum machine's three bursts of noise and not the four pairs of hands.
		// (A clap that a track has now and then, `x_some_clap`, is the
		// machine's whatever the dial: "realistic claps in general should be
		// used very sparingly".)
		// The clap from track to track (`x_clap_wander`; Eli, 2026-12-31, of
		// tech house's machine clap: "would be cool to wander between
		// tracks", and of grime's: "could wander to C", the snare): the
		// share of tracks whose clap is not the preset's. Of a hundred of
		// those, 45 have it half hands and half machine, 45 have none (the
		// snare plays) and 10 have the hands; and where a break has a clap
		// written in, the snare has its place.
		var cwOn = hash.(seed, 0, 347) < (get.(\x_clap_wander) ? 0), cwPick = hashM.(seed, 0, 349);
		var clapKit = [\machine, if(((get.(\x_clap) ? 0) <= 0) and: { hashM.(seed, 0, 331) < (get.(\x_some_clap) ? 0) }) { 1 }
			{ if(cwOn) { if(cwPick < 0.45) { 0.5 } { 0 } } { get.(\x_clap_machine) ? 0 } }];
		var some = { |v, key, salt| if((v <= 0) and: { hashM.(seed, 0, salt) < (get.(key) ? 0) }) { 0.5 } { v } };
		var xPunch = get.(\x_kick_punch) ? 0, xClap = if(cwOn and: { cwPick >= 0.45 } and: { cwPick < 0.9 } and: { (get.(\x_clap) ? 0) > 0 }) { 0 } { some.(get.(\x_clap) ? 0, \x_some_clap, 331) }, xShaker = some.(get.(\x_shaker) ? 0, \x_some_shaker, 337), xCongas = get.(\x_congas) ? 0;
		var xHC = get.(\x_house_chords) ? 0, xBusy = get.(\x_riff_busy) ? 0, xPiano = get.(\x_piano) ? 0;
		// Supersaw and arpeggiator ("New ground", batch 3, in spec.md). Each
		// at 0 leaves every note as it was.
		//   x_super      how much of the stab and of the pad the supersaw
		//                plays (band.scd), and of the arpeggio's notes
		//   x_arp        the chord's notes one at a time, on the stab's
		//                strip: how loud, and its share of the blocks of
		//                eight bars
		//   x_arp_rate   eighths, sixteenths, or sixteenths in threes
		//   x_arp_shape  up, down, up and down, or an order of the riddim's
		//   x_arp_span   one, two or three octaves
		var xSuper = get.(\x_super) ? 0, xArp = get.(\x_arp) ? 0;
		// (The supersaw's share goes by its root, and what it takes over
		// from by the root of the rest: the two are different sounds, and
		// in a straight line a half of each is 3 dB less than either. So a
		// quarter on the dial is the supersaw 6 dB down beside the other
		// 1.2 dB down.)
		var superIn = xSuper.sqrt, superOut = (1 - xSuper).sqrt;
		// Machine drums, machine percussion and the gated room ("New ground",
		// batch 4, in spec.md). Each at 0 leaves every note as it was.
		//   x_kit           the snare and the hats toward a drum machine's
		//                   (band.scd), the written ones and the break's
		//   x_machine_perc  a cowbell, a clave and three toms on the hand
		//                   drums' strip, a figure of two bars
		//   x_gate          the gated room on the snare's strip (desk.scd):
		//                   the sequencer opens it on a backbeat
		//   x_break_set     the break's dial picks from the second six
		var xKit = get.(\x_kit) ? 0, someClave = ((get.(\x_machine_perc) ? 0) <= 0) and: { hashM.(seed, 0, 353) < (get.(\x_some_clave) ? 0) },
			xMPerc = if(someClave) { 0.4 } { get.(\x_machine_perc) ? 0 }, xGate = get.(\x_gate) ? 0;
		var kit = if(xKit > 0) { [\machine, xKit] } { [] };
		var gateOpen = { |tg| if((xGate > 0) and: { ctx[\mutedAt].(\snare, n).not } and: { tracing.not }) { ctx[\gateOpen] !? { |f| f.(tg) } } };
		// Lighter clap (`x_clap_ease`): the backbeat's clap is quieter by up
		// to 6 dB, the one on two a further 30% under the one on four, its
		// tail a third shorter, and its two bands move up and down four
		// semitones over eight bars, so that no two in a row are the same
		// sound. [level, tail, pitch], each 1 with the dial at 0.
		var xEase = get.(\x_clap_ease) ? 0;
		var ease = [(10 ** (-0.3 * xEase)) * if(step < 8) { 1 - (0.3 * xEase) } { 1 }, 1 - (0.35 * xEase),
			2 ** (xEase * (1 - (4 * (((((bar % 8) * 16) + step) / 128) - 0.5).abs)) / 3)];
		var xLayer = get.(\x_bass_layer) ? 0, xRiser = get.(\x_riser) ? 0, xVox = get.(\x_vox) ? 0;
		// The 808 and the second kind of bass layer ("New ground", batch 5,
		// in spec.md). Each at 0 leaves every note as it was.
		//   x_bass_alt  the layer is a square (under a half) or a log drum,
		//               whatever `x_bass_kind` says
		//   x_808       a share of the bass's notes are a kick whose tail
		//               is the note (band.scd), in place of the body: a
		//               share of the notes equal to the dial, the
		//               downbeats first, the same notes of a four-bar
		//               figure each time round. The kick, the
		//               written one or a break's, stands down on a step
		//               where one plays.
		var xAlt = get.(\x_bass_alt) ? 0, x808 = get.(\x_808) ? 0, eightNow = false;
		var xKind = if(xAlt > 0) { if(xAlt < 0.5) { 3 } { 4 } } { ((get.(\x_bass_kind) ? 0) * 2).round };
		// (Whether a kick is written on this step, the riddim's or the
		// break's: an 808 that takes a kick's place has the kick's weight
		// on its front, and one where there was none a light front. Under
		// the boom bap the kick goes with the bass, by the rule the break
		// has for it below: not on every note, as this once answered, which
		// gave the later notes of a run the kick's weight with no kick
		// written. Nor a kick that a half-time drop has taken out.)
		var kickHere = { |inTrip, bassPat|
			if(p[\kick].isNil) { false } {
				if(brk) {
					var kind = nextBreak.(breakKind.(seed, get.(\x_break_kind) ? 0), story[\sw].notNil);
					var cycle = if(brkDouble) { bar } { bar div: 2 }, base = if(brkDouble) { step * 2 } { ((bar % 2) * 16) + step };
					var span = if(brkDouble) { 2 } { 1 };
					var bassOn = { |st| inTrip.not and: { at.(bassPat, bar).any { |e| e[0] == st } } };
					var takenAt = { |st|
						var b0 = if(brkDouble) { st * 2 } { ((bar % 2) * 16) + st };
						breaks[6].any { |e| (e[0] >= b0) and: { e[0] < (b0 + span) } and: { (e[1] == 1) or: { (e[1] == 0) and: { e[2] >= 1 } } } };
					};
					var lockKick = (kind == 6) and: { inTrip.not } and: { at.(bassPat, bar).any { |e| takenAt.(e[0]).not } };
					breakBar.(seed, cycle, kind, xBreak, get.(\x_break_chop) ? 0, breakMode.(riddim, bar, brkDouble))
						.any { |h| (h[1] == 0) and: { h[0] >= base } and: { h[0] < (base + span) } and: { (lockKick and: { h[3] < 1 }).not } }
						or: { lockKick and: { xBreak >= 0.2 } and: { bassOn.(step) } and: { bassOn.(step - 1).not } and: { takenAt.(step).not } };
				} {
					var kp = p[\kick];
					kickFor.(riddim, bar) !? { |kv| kp = kv };
					at.(kp, bar).any { |e| (e[0] == step) and: { halfKeep.(kp, e, 0) } };
				};
			};
		};
		// (The dial is the share of the notes of the phrase's four bars,
		// the downbeats first: with a quarter of the notes on a downbeat,
		// half of those at 12%, all of them at 25%, and from there the
		// rest.)
		var eightAt = { |st|
			(x808 > 0) and: {
				var b0 = bar - (bar % 4), all = 0, downs = 0, d, h;
				4.do { |k| at.(bassPat, b0 + k).do { |e| all = all + 1; if(e[0].floor == 0) { downs = downs + 1 } } };
				d = downs / all.max(1);
				h = (hash.(riddim[\seed] ? 0, ((bar % 4) * 16) + st.floor, 331) * 29.3) % 1;
				(x808 >= 1) or: { if(st.floor == 0) { (h * d) < x808 } { (d + (h * (1 - d))) < x808 } };
			};
		};
		// The Story dials (`STORY_PLAN.md`; the conductor's `storyAt` says
		// where a bar stands in the track): each at 0 leaves every note as
		// it was.
		//   x_once       a build that is not the main drop's is a small one
		//   x_switch     the bass comes back from a drop with its chapter's
		//                second phrase, and under a break the next break
		//   x_drop_trip  the bars after a drop are in triplets
		//   x_saved      one voice is kept out until the main drop
		var story = {
			ctx[\condEnsure] !? { |f| f.(riddim, riddimStart) };
			(ctx[\storyAt] !? { |f| f.(riddim, bar) }) ? noStory;
		}.value;
		// Saved for the drop (`x_saved`): on a share of the tracks equal to
		// the dial, one voice of those the preset has up is kept out until
		// the main drop, and plays from there on.
		var xPadS = get.(\x_pad) ? 0;
		var saved = {
			var xSaved = get.(\x_saved) ? 0, hs = hash.(riddim[\seed] ? 0, 0, 307), mt = story[\mainTo], which = nil;
			if((xSaved > 0) and: { hs < xSaved } and: { mt.notNil }) {
				var up = [xCongas, xShaker, xPiano, xVox, xPadS, xLayer, xSeq, xDriveHat, xArp, xMPerc].collect { |v, i| if(v > 0.05) { i } { nil } }.reject(_.isNil);
				if(up.notEmpty and: { n < mt }) {
					which = up[(((hs * 61.7) % 1) * up.size).floor.asInteger.min(up.size - 1)];
					switch(which, 0, { xCongas = 0 }, 1, { xShaker = 0 }, 2, { xPiano = 0 }, 3, { xVox = 0 },
						4, { xPadS = 0 }, 5, { xLayer = 0 }, 6, { xSeq = 0 }, 7, { xDriveHat = 0 }, 8, { xArp = 0 }, 9, { xMPerc = 0 });
				};
			};
			which;
		}.value;
		// The arpeggio has a share of the blocks of eight bars, and the dial
		// is the share: one in five at 20%, all of them at full. (It was
		// three in ten with the dial just up, and a preset could not have a
		// little of it.) (After `saved`: an
		// arpeggio kept for the drop has no blocks until then.)
		// (`hash` goes up by 0.67 from one block to the next, so a plain
		// threshold on it repeats every three blocks: one block in three,
		// or two, whatever the dial said. Times 29.3 the step is 0.62, and
		// the blocks under any threshold are spread without a pattern.)
		var arpOn = (xArp > 0) and: { ((hash.(riddim[\seed] ? 0, bar div: 8, 311) * 29.3) % 1) < xArp };
		var punch = if(xPunch > 0) { [\punch, xPunch] } { [] };
		// The reese as it moves (`x_reese_move`): with the bass layer a
		// reese, its filter rides over each note on one of four shapes,
		// another every eight bars: opening, closing, one swell, or a wobble
		// in time (a half, a quarter, an eighth or a triplet eighth). Under
		// the wobble bass (`feel_bass` 16) it is always the wobble.
		var xReese = get.(\x_reese_move) ? 0;
		var reese = if((xLayer > 0) and: { xKind == 2 } and: { xReese > 0 }) {
			var hr = hash.(riddim[\seed] ? 0, n div: 128, 293);
			var shape = if((riddim[\feel] ? [])[3] == 16) { 3 } { (hr * 4).floor.asInteger.min(3) };
			var per = [8, 4, 2, 4 / 3][(((hr * 61.7) % 1) * 4).floor.asInteger.min(3)];
			[\move, xReese, \shape, shape, \rate, 1 / (per * stepDur)];
		} { [] };
		// More bass (MORE_BASS.md). Each at 0 leaves every note as it was.
		//   x_wobble      the reese's filter plays a written figure of two
		//                 bars (band.scd) in place of a shape for the
		//                 note, in a share of the two-bar phrases equal
		//                 to the dial. One figure of three for the
		//                 riddim, so that it is learned. Only where the
		//                 reese moves (`x_reese_move`).
		//   x_wobble_fm   in a share of the blocks of eight bars the
		//                 figure's answers are a second, FM voice's
		//   x_square_art  the square is articulated in a share of the
		//                 two-bar phrases: a short note (under three
		//                 sixteenths) is a stab, cut to 62% of its
		//                 length, and a long one is held and cut hard.
		//                 And the stabs that are not on a downbeat have
		//                 no body under them: the square carries them.
		var xWob = get.(\x_wobble) ? 0, xWobFm = get.(\x_wobble_fm) ? 0, xSqArt = get.(\x_square_art) ? 0;
		var share = { |x, per, salt| (x > 0) and: { (x >= 1) or: { ((hash.(riddim[\seed] ? 0, bar div: per, salt) * 29.3) % 1) < x } } };
		var wobOn = reese.notEmpty and: { share.(xWob, 2, 337) };
		var wobFm = wobOn and: { share.(xWobFm, 8, 347) };
		var wobArgs = if(wobOn) {
			[\move, xReese, \shape, 4, \rate, 1 / stepDur, \fig, (hashM.(riddim[\seed] ? 0, 0, 349) * 3).floor.asInteger.min(2),
				\fm, if(wobFm) { 1 } { 0 }] } { reese };
		var sqArt = (xLayer > 0) and: { xKind == 3 } and: { share.(xSqArt, 2, 353) };
		// Dirt (`x_bass_dirt`): the reese layer's notes are a driven voice
		// that speaks (band.scd), by as much as the dial. Each note draws
		// a gesture of six, a pair of vowels of four and a rate for the
		// gestures that wobble (a quarter, an eighth, or their triplets),
		// from where it is in four bars: so the four bars are a riff and
		// come round again, but for the last bar of every eight, which
		// draws its own. A note under two sixteenths has one of the three
		// gestures that need no time. At 0 every note is as it was.
		var xDirt = if((xLayer > 0) and: { xKind == 2 }) { get.(\x_bass_dirt) ? 0 } { 0 };
		var dirtArgs = { |e|
			if(xDirt <= 0) { [] } {
				var h = hashM.(riddim[\seed] ? 0, (if((bar % 8) == 7) { 7 } { bar % 4 } * 16) + e[0], 367);
				var art = (h * 6).floor.asInteger.min(5);
				if(e[2] < 2) { art = [0, 3, 4][art % 3] };
				[\dirt, xDirt, \dart, art, \dvow, (((h * 61.7) % 1) * 4).floor.asInteger.min(3),
					\drate, 1 / ([4, 2, 8 / 3, 4 / 3][(((h * 377.3) % 1) * 4).floor.asInteger.min(3)] * stepDur)];
			};
		};
		// (Deep space, `feel_bass` 20: the answers have more of their
		// harmonics than the anchor, so that their rhythm is heard on
		// small speakers.)
		var spaceBass = (riddim[\feel] ? [])[3] == 20;
		// (Rave stabs, `x_rave`: one of two riffs of their own, by the seed.)
		var riffIx = if((get.(\x_rave) ? 0) > 0.5) { 6 + (hash.(riddim[\seed] ? 0, 0, 257) * 2).floor.asInteger.min(1) } {
			((xBusy * 4) + (hash.(riddim[\seed] ? 0, 0, 257) * 2)).floor.asInteger.clip(0, 5) };
		var lifeEnd = riddim[\bars] - (riddim[\airlock] ? 0);
		var xPocket = get.(\x_pocket) ? 0, club = (riddim[\swing] == 0) and: { riddim[\lag] == 0 };
		var pk = xPocket * 0.001;
		var pkSnare = if(club) { 2 * pk } { 5 * pk };
		var pkSkank = if(club) { -2 * pk } { if(step < 8) { -4 * pk } { -3 * pk } };
		var pkHat = if((step % 4) == 2) { if(club) { 3 * pk } { 2 * pk } } { if(club) { -3 * pk } { 0 } };
		var pkTurns = club and: { bar.odd };
		var inLock = bar >= (riddim[\bars] - (riddim[\airlock] ? 0));
		// Triplet drop (`x_drop_trip`): the bars after a drop are in
		// triplets, but for the first beat of the drop's own bar, which is
		// the phrase's. Where the kick is four on the floor it is the
		// gallop of the psytrance triplets, on the phrase's notes; else six
		// notes to the bar (below).
		var dropTrip = story[\trip] and: { inLock.not } and: { (story[\tripFirst] and: { step < 4 }).not };
		var tripFour = (get.(\x_four_floor) ? 0) > 0.5, tripGallop = dropTrip and: { tripFour };
		// (The first beat of a drop's own bar is the phrase's here too:
		// in a triplet bar the drop had no note on its downbeat, and no
		// heavy first note, since both are written in the straight bass.)
		var dropBeat = { (step < 4) and: { var b = (ctx[\buildInfo] !? { |f| f.(riddim, n) }) ? noBi;
			b[\inPeak] and: { b[\sinceDrop] < 4 } and: { b[\xi] > 0 } } };
		var inTriplet = tripGallop or: { (xTrip > 0) and: { inLock.not } and: { (xTrip >= 0.99) or: { hash.(seed, bar div: 4, 211) < (xTrip * 0.85) } }
			and: { dropBeat.value.not } }
			// (Not under a line of the catalog, whose rhythm is its own: see `lined`.)
			and: { riddim[\catalog].isNil };
		// (One number for the block, and the kind made out of one for the
		// sixteen bars. Triplet bars are left alone.)
		var turn = if((xPocket > 0) and: { inTriplet.not } and: { (bar % 8) == 7 } and: { hash.(seed, bar div: 8, 227) < xPocket }) {
			(hash.(seed, bar div: 16, 229) * 3).floor.asInteger.min(2) } { -1 };
		// The chord with one note suspended, for four bars at a time: the
		// ninth where the root was (a semitone lower where the scale has
		// no whole tone there), or the eleventh where the third was. The
		// bass still has the root.
		var ext = { |ch|
			// (One number, and a second made out of it: two from this
			// generator with seeds a fixed step apart would move together.)
			var he = hash.(seed, bar div: 4, 173);
			if((xExt <= 0) or: { he >= xExt }) { ch } {
				var c = ch.copy, scale = scaleOf.(riddim[\mode]);
				if(((he * 53.9) % 1) < 0.6) {
					c[0] = c[0] + if(scale.includes((c[0] + 2) % 12)) { 2 } { 1 };
				} { if(c.size > 1) { c[1] = c[0] + 5 } };
				c;
			};
		};
		// The metal chord's colour is one of four, for sixteen bars at a time.
		var fmArgs = if(xFm > 0) { [\fm, xFm, \fmRatio, [2.0, 3.0, 1.414, 2.76][(hash.(seed, bar div: 16, 113) * 4).floor.asInteger.min(3)]] } { [] };
		var kickPat, hatPlay, kickT = nil;
		var voiced = { |freqs|
			if(xVoic <= 0) { freqs } {
				var rv = ctx[\rngMake].((seed * 5.0) + ((bar div: 4) * 4409.0) + 71), a = rv.value, b = rv.value;
				if(a >= xVoic) { freqs } {
					var f = freqs.copy.sort, top = f.size - 1;
					switch((b * 4).floor.asInteger.min(3),
						0, { f[top - 1] = f[top - 1] / 2 },   // drop 2
						1, { f[1] = f[1] * 2 },               // open
						2, { f[0] = f[0] * 2 },               // first inversion
						3, { f[top] = f[top] / 2 }            // the top note underneath
					);
					f.sort;
				};
			};
		};
		// The supersaw's share of a stab (`x_super`): what the piano leaves
		// of it, by the dial. Brighter than the stab it takes over from, and
		// its filter snaps open at the front.
		var superStab = { |when, lvl, decay, fr, cut|
			if((xSuper > 0) and: { xPiano < 1 }) {
				note.(\super, when, [\amp, lvl * back * (1 - xPiano) * superIn * superLevel, \rel, decay, \freqs, fr,
					\cutoff, cut * 1.4, \cutTo, cut * 1.4, \pluck, 0.6] ++ tone);
			};
		};
		// How far the Filter build has the chords' filters open at a step
		// (`cutMul` below is this at the step being played): the supersaw
		// pad's filter goes from where it is now to where it will be at the
		// note's end.
		var cutAt = { |n2|
			var b = (ctx[\buildPeek] !? { |f| f.(riddim, n2) }) ? noBi;
			if(b[\active] and: { b[\xf] > 0 }) {
				var bf = b[\xf], pr = b[\breakProg], oc = pr * pr * (3 - (2 * pr));
				if(b[\inBreak]) { (1 - (0.68 * bf)) + (1.83 * bf * oc) } { if(b[\inPeak]) { 1 + (0.2 * bf) } { 1 } };
			} { 1 };
		};
		// A drum hit's own unevenness: level and lateness.
		var hand = { |salt| if(xGhost <= 0) { [1, 0] } {
			[1 + ((hash.(seed, n, salt) - 0.5) * 0.36 * xGhost), (hash.(seed, n, salt + 0.5) - 0.3) * 0.014 * xGhost] } };
		var bassRet = false, bassOut = false, retBar = false, dInfo;
		var blk = blockAt.(riddim, bar), off = [], bassPat = p[\bass], midPat = nil, dyn = 1;
		var ch = character.(riddim, pos, if(blk.notNil) { blk[\lean] } { -1 }, wander, crunch, deep);
		// Builds and drops ("Builds and drops" in spec.md; the conductor's
		// `buildAt` says where a step stands in a build). Each at 0 leaves
		// every note as it was.
		//   x_breakdown     (the conductor's) the floor goes for a breakdown
		//   x_snare_build   a roll of snare and clap through the build, from
		//                   quarter notes to thirty-seconds, climbing
		//   x_build_filter  the chords open from dark to bright through a
		//                   breakdown (and the conductor opens the room)
		//   x_pitch_riser   a tone that climbs an octave or two into the drop
		//   x_drop_gap      a breath of silence before the drop, and one
		//                   sound alone in it
		//   x_drop_impact   a crash and a heavier kick on the drop, and the
		//                   congas and the top hats held back until it
		var bi = noBi, rollOn = false, holdBack = false, peakVox = 0, cutMul = 1, brightAdd = 0, acidMul = 1, acidRes = 0;
		var riserNew = ((get.(\x_breakdown) ? 0) > 0) or: { (get.(\x_pitch_riser) ? 0) > 0 }, bassEvs = [], lined = false;
		if(blk.notNil) {
			off = blk[\off];
			dyn = blk[\dyn];
			bassPat = riddim[\bassPhrases][blk[\bass]];
			if(blk[\mid] > 0) { midPat = riddim[\midPhrases][blk[\bass]] };
		};
		// Switch-up (`x_switch`): the bass has come back from a drop with
		// its chapter's second phrase.
		if(story[\sw].notNil) { bassPat = riddim[\switches][story[\sw]] };
		// The bass on the echo's rhythm (`x_echo_bass`; "New ground", batch
		// 6; the conductor's `storyAt` says which bars, and the bar the drop
		// fell on): the notes of the phrase's first bar, in order, on the
		// echo's repeats from the one, every three sixteenths: up to six of
		// them in a bar, and with more a figure of two bars and up to
		// eleven. None is longer than the three sixteenths. The pitches are
		// the phrase's, so the key and the sub's rules are as they were.
		// (Whatever reads the bass's phrase from here on reads this: the
		// boom bap's kick goes with these notes.)
		if(story[\eb].notNil and: { bassPat.notNil } and: { bassPat.notEmpty } and: { bassPat[0].notEmpty }) {
			var first = bassPat[0].keep(11), size = if(first.size <= 6) { 1 } { 2 }, cyc = size.collect { List.new };
			first.do { |e, i| var x = e.copy, st = i * 3; x[0] = st % 16; x[2] = e[2].min(3); cyc[st div: 16].add(x) };
			bassPat = size.collect { |i| cyc[(i - story[\eb]) % size].asArray };
		};
		crunch = (crunch + dr.(7, 21, 0.25)).clip(0, 1);
		deep = (deep + dr.(8, 31, 0.2)).clip(0, 1);
		organic = (organic + dr.(9, 27, 0.3)).clip(0, 1);
		tone = [\crunch, crunch, \deep, deep];
		chordTone = tone ++ [\organic, organic];

		if(tracing) { ctx[\condEnsure].(riddim, riddimStart) } { hooks.do { |h| h.(riddim, n, when) } };
		flipMode = (ctx[\flipAt] !? { |f| f.(n) }) ? 0;
		stepNow = step;
		// (The relay's sides, `x_relay_sides`: while the script has two
		// voices trading, the first is 0.35 of the way to the left at full
		// and the second as far to the right.)
		sideOf = ();
		justRoot = riddim[\root];
		held = (ctx[\holdAt] !? { |f| f.(n) }) ? 0;
		{
			var x = get.(\x_relay_sides) ? 1;
			if(x > 0) {
				(ctx[\revealsAt] !? { |f| f.(n) } ? []).do { |g| if(g[\b].notNil) { sideOf[g[\voice]] = 0.35 * x * g[\b] } };
			};
		}.value;
		bi = (ctx[\buildInfo] !? { |f| f.(riddim, n) }) ? noBi;
		hush = false;
		if(bi[\active] and: { inLock.not }) {
			hush = bi[\inGap];
			rollOn = bi[\inBuild] and: { bi[\xs] > 0 };
			holdBack = bi[\inBreak] and: { bi[\xi] > 0.25 };
			riserNew = riserNew or: { bi[\manual] };
			// A breakdown is the chords' moment: where the plan has the stab
			// sitting this block out, it plays all the same.
			if(bi[\inBreak] and: { bi[\isFloor] }) { off = off.reject { |v| v == \stab } };
			// The peak after a drop: nobody sits out, nothing is played
			// under full weight, and the vocal chops come more often.
			if(bi[\inPeak]) {
				off = [];
				dyn = dyn.max(if(bi[\xi] > 0.5) { 1.04 } { 1 });
				peakVox = 0.2 * bi[\xi];
			};
			// Filter build: the stab's filter, the piano's brightness and
			// the acid line's filter start a breakdown closed and are wide
			// open at its end (at full the stab goes from a third of its
			// cutoff to twice it), and stay a little open through the peak.
			if(bi[\xf] > 0) {
				var bf = bi[\xf], pr = bi[\breakProg], oc = pr * pr * (3 - (2 * pr));
				if(bi[\inBreak]) {
					cutMul = (1 - (0.68 * bf)) + (1.83 * bf * oc);
					brightAdd = (0.9 * bf * oc) - (0.45 * bf);
					acidMul = (1 - (0.55 * bf)) + (1.65 * bf * oc);
					acidRes = 0.18 * bf * oc;
				} {
					if(bi[\inPeak]) { cutMul = 1 + (0.2 * bf); brightAdd = 0.1 * bf; acidMul = cutMul };
				};
			};
		};
		// Instruments the plan has sitting this block out.
		if(off.notEmpty) { p = p.copy; off.do { |v| p.removeAt(v) } };
		// Beatless: the drums of this line of sixteen bars are out, and a
		// build is on the chords.
		if(beatless) { p = p.copy; [\kick, \snare, \hat].do { |v| p.removeAt(v) }; rollOn = false };
		// A return is the first bass note that sounds after the bass has
		// been out for half a bar or more: cut by the conductor or by a
		// hand, in the airlock, or through a bar its phrase leaves empty.
		// That note, wherever in the bar it falls, is the one played crisp
		// and at full weight.
		bassOut = inLock or: { ctx[\mutedAt].(\bass, n) } or: { inTriplet.not and: { at.(bassPat, bar).isEmpty } };
		if(bassOut) { bassQuiet = bassQuiet + 1; if(bassQuiet >= 8) { bassArmed = true } } { bassQuiet = 0 };
		retBar = (ctx[\isBassReturn] !? { |f| f.(n) }) ? false;
		dInfo = (ctx[\dropInfo] !? { |f| f.(bar) }) ? (retIn4: false, retIn2: false, retNow: false, inRiser: false, nearDrop: false, auto: false);

		// What this bar is doing, for the panel's "Now playing".
		if(step == 0) {
			var doing = List.new;
			if(inLock) {
				doing.add("airlock: the band is out and the echo carries it");
			} {
				if(off.notEmpty) { doing.add(off.collect(_.asString).join(" and ") ++ " sitting out") };
				if(dropTrip) { doing.add("triplet drop") } { if(inTriplet) { doing.add("triplet bars") } };
				if(beatless) { doing.add("beatless") };
				if(half) { doing.add(if(brk and: { brkDouble }) { "double-time drop" } { "half-time drop" }) };
				((ctx[\story2At] !? { |f| f.(n) }) ? []).do { |nm| doing.add(nm) };
				// (Key change: the copy the step is played from knows home.)
				if(riddim[\homeRoot].notNil) {
					doing.add("in " ++ noteNames[riddim[\root] % 12] ++ ", "
						++ ((2: "up a tone", 3: "up a minor third", 5: "up a fourth", 10: "down a tone", 9: "down a minor third", 7: "down a fourth")[(riddim[\root] - riddim[\homeRoot]) % 12] ? "away")
						++ " from home");
				};
				if(story[\on]) {
					case
					{ story[\intro] } { doing.add("intro") }
					{ story[\outro] } { doing.add("outro") }
					{ story[\mainTo].notNil } {
						var left = (story[\mainTo] - n) div: 16;
						if((left > 0) and: { left <= 16 }) { doing.add("main drop in " ++ left ++ " bar" ++ if(left == 1) { "" } { "s" }) } {
							if(left <= 0) { doing.add("after the main drop") };
						};
					};
					if(story[\sw].notNil) { doing.add("new bass") };
					if(story[\eb].notNil) { doing.add("bass on the echo's rhythm") };
					if(saved.notNil) {
						doing.add(["congas", "shaker", "piano", "vocal chops", "pad", "bass layer", "acid sequence", "driving hats", "arpeggio", "machine percussion"][saved] ++ " saved for the drop");
					};
				};
				if(brk) {
					var kind = nextBreak.(breakKind.(seed, get.(\x_break_kind) ? 0), story[\sw].notNil), cyc = if(brkDouble) { bar } { bar div: 2 };
					var whole = breakBar.(seed, cyc, kind, xBreak, 0, 0);
					var cut = breakBar.(seed, cyc, kind, xBreak, get.(\x_break_chop) ? 0, breakMode.(riddim, bar, brkDouble));
					doing.add("break: " ++ breakNames[kind] ++ if(cut != whole) { ", chopped" } { "" });
				};
				if(xExt > 0) {
					var he = hash.(seed, bar div: 4, 173);
					if(he < xExt) { doing.add(if(((he * 53.9) % 1) < 0.6) { "a ninth in the chord" } { "an eleventh in the chord" }) };
				};
				if(arpOn and: { inTriplet.not }) {
					doing.add("arpeggio " ++ ["up", "down", "up and down", "in an order of its own"][((get.(\x_arp_shape) ? 0) * 4).floor.asInteger.clip(0, 3)]
						++ [", eighths", ", sixteenths", ", in threes"][((get.(\x_arp_rate) ? 0) * 3).floor.asInteger.clip(0, 2)]);
				};
				if((xSeq > 0) and: { (arpOn and: { inTriplet.not }).not }) {
					doing.add("acid sequence in " ++ [7, 9, 11, 13][(hash.(seed, bar div: 16, 191) * 4).floor.asInteger.min(3)]);
				};
				if((xSquelch > 0) and: { hash.(seed, bar div: 2, 197) < (0.25 + (0.65 * xSquelch)) }) { doing.add("squelch burst") };
				if(retBar) { doing.add("the bass returns") };
				if(bi[\inPeak]) { doing.add("drop peak") };
				if(bi[\inBuild]) { doing.add("build") } { if(bi[\inBreak]) { doing.add("breakdown") } };
				if((xHC > 0) and: { off.includes(\stab).not }) { doing.add("chords: " ++ riffNames[riffIx]) };
				if(reese.notEmpty) { doing.add("reese " ++ if(wobOn) { "wobble figure " ++ (wobArgs[7] + 1) ++ if(((bar % 8) >= 6)) { ", turnaround" } { "" }
					++ if(wobFm) { ", FM answer" } { "" } } { ["opening", "closing", "swelling", "wobbling"][reese[3]] }) };
				if(sqArt) { doing.add("square articulated") };
				if((xVox > 0) and: { ctx[\mutedAt].(\stab, n).not } and: { hash.(seed, bar div: 4, 271) < (0.25 + (0.6 * xVox) + peakVox) }) { doing.add("vocal chops") };
				if(riserNew) {
					if(bi[\inBuild] and: { (xRiser > 0) or: { bi[\xp] > 0 } }) { doing.add("riser") };
				} {
				if((xRiser > 0) and: {
					dInfo[\inRiser] or: {
						dInfo[\auto].not and: { ((bar % 16) >= 12) or: { ((bar % 16).inclusivelyBetween(6, 7)) and: { hash.(seed, bar div: 16, 263) < xRiser } } }
					}
				}) { doing.add("riser") };
				};
			};
			doing = doing.asArray.join(", ");
			if(doing != sentNow) { sentNow = doing; panelAddr.sendMsg('/sd/now', doing) };
		};
		// (The breath begins inside a bar.)
		if(hush and: { bi[\gapStep] == 0 }) { sentNow = "pre-drop breath"; panelAddr.sendMsg('/sd/now', sentNow) };

		// The last bars of a riddim are the airlock: the band is silent.
		if(bar >= (riddim[\bars] - (riddim[\airlock] ? 0))) { p = (); bassPat = nil; midPat = nil };

		// The bass is two synths a note: the body, a clean fundamental,
		// and the character, everything above it. They share the pitch
		// and nothing else, and sit on two strips (bass and growl).
		// On psytrance triplet bars (`x_triplets`), the 16th bass pattern is
		// replaced by K-T-T 8th-note triplets (two crisp notes at 1/3 and 2/3
		// of each beat inside 4/4).
		if(inTriplet and: { bassPat.notNil }) {
			if([0, 4, 8, 12].includes(step)) {
				var rootSemi = chord[0] % 12, lowS = band[\lowest].cpsmidi.ceil.asInteger - riddim[\root];
				while { (rootSemi - 12) >= lowS } { rootSemi = rootSemi - 12 };
				[1, 2].do { |ti|
					var ret = bassOut.not and: { bassArmed };
					var b2 = (xB2 > 0) and: { riddim[\mode] == \phrygian } and: { bar.odd } and: { step == 12 } and: { ti == 2 }
						and: { hash.(seed, bar div: 2, 179) < (xB2 * 0.5) };
					// (A triplet drop is on the note the phrase would be
					// holding there.)
					var held = if(tripGallop) {
						var evs = at.(bassPat, bar), st = step + (ti * 4 / 3), sel = evs.select { |e| e[0] <= st };
						if(sel.notEmpty) { sel.last[1] } { if(evs.notEmpty) { evs.first[1] } { nil } };
					} { nil };
					var hz = band.safeHz((riddim[\root] + (held ? if(b2) { (rootSemi - (rootSemi % 12)) + 1 } { rootSemi })).midicps);
					var from = if(slideNext and: { lastBass.notNil }) { lastBass } { hz };
					var slide = if(slideNext) { stepDur * 0.6 } { 0.02 };
					var tt = t + (stepDur * 4 * ti / 3), durT = stepDur * 1.15;
					var lv = if(ti == 2) { 0.98 } { if(ret) { 1 } { 0.9 } } * trim * if(ret) { dyn.max(1) } { dyn };
					bassArmed = bassArmed and: { bassOut };
					note.(\bass, tt, [\freq, hz, \from, from, \slide, slide, \dur, durT, \amp, lv,
						\deep, deep, \attack, 0.004, \pres, get.(\bass_presence) ? 0,
						\tone, 0.2 + (ch[\shape] * 0.5), \shape, ch[\shape] * 0.5, \rel, 0.03, \tail, 0]);
					note.(\growl, tt, [\freq, hz, \from, from, \slide, slide, \dur, durT, \tail, 0,
						\amp, lv * ch[\level], \attack, 0.004, \pulseHz, 1 / stepDur, \ghost, 0]
						++ ch[\args] ++ if(ret) { [\swell, 0] } { [] } ++ if(xFold > 0) { [\fold, xFold] } { [] });
					lastBass = hz;
					slideNext = b2;
				};
			};
		} {
		// The bass on the drop (`x_drop_impact`): where the phrase has no
		// note on the downbeat of the bar a drop lands in (a house roll
		// plays between the kicks), it is given one, on the phrase's lowest
		// note and two and a half steps long, in place of whatever the
		// phrase had before its third step. It is the first note after the
		// drop, so it is the one made heavier below.
		bassEvs = at.(bassPat, bar);
		// Classic basslines (riddim.scd): the track plays a line of the
		// catalog. Whatever would put another note, another moment or
		// another phrase in its place stands down: the triplets, the
		// octave under a downbeat, the flat second, the note a drop is
		// given and its octave, the echo's rhythm and the change of key
		// (those two in conductor.scd).
		lined = riddim[\catalog].notNil;
		// Triplet drop, the broad kind: six notes to the bar, each on the
		// note the phrase would be holding there. In the drop's own bar
		// the first beat is the phrase's.
		if(story[\trip] and: { inLock.not } and: { tripFour.not } and: { bassEvs.notEmpty } and: { lined.not }) {
			var src = bassEvs, first = story[\tripFirst];
			bassEvs = if(first) { src.select { |e| e[0] < 4 } } { [] };
			6.do { |k|
				var st = k * 16 / 6, sel = src.select { |e| e[0] <= st };
				if((first and: { st < 4 }).not) {
					bassEvs = bassEvs ++ [[st, if(sel.notEmpty) { sel.last[1] } { src.first[1] }, 2.2, 0.95, 0]];
				};
			};
		};
		if(bi[\inPeak] and: { bi[\sinceDrop] < 16 } and: { bi[\xi] > 0 } and: { bassEvs.notEmpty } and: { bassEvs.every { |x| x[0] != 0 } } and: { lined.not }) {
			bassEvs = [[0, bassEvs.collect { |x| x[1] }.minItem, 2.5, 1, 0]] ++ bassEvs.select { |x| x[0] >= 3 };
		};
		bassEvs.do { |e|
			if(e[0].floor == step) {
				// (A note between two sixteenths, of the broad triplets: on
				// its own moment, without the swing.)
				var t = if(e[0] > e[0].floor) { when + ((e[0] - e[0].floor) * stepDur) } { tOuter };
				// The flat second (`x_b2_bass`): the last note of a bar, where
				// it is late in the bar, in the octave it was in.
				var b2 = (xB2 > 0) and: { lined.not } and: { riddim[\mode] == \phrygian } and: { e[0] >= 10 }
					and: { bassEvs.every { |x| x[0] <= e[0] } } and: { hash.(seed, bar div: 2, 179) < (xB2 * 0.5) };
				var hz0 = band.safeHz((riddim[\root] + if(b2) { (e[1] - (e[1] % 12)) + 1 } { e[1] }).midicps);
				// The phrase's downbeat an octave down, where the sub is
				// allowed the note (`x_octave`).
				var hz = if((xOct > 0) and: { lined.not } and: { e[0] == 0 } and: { bar.even } and: { (hz0 / 2) >= (band[\lowest] * 0.995) }
					and: { hash.(seed, bar div: 8, 3) < (xOct * 0.6) }) { hz0 / 2 } { hz0 };
				var tail = if(e[2] >= 4) { xTail } { 0 };
				var rn = ctx[\rngMake].((seed * 3.0) + (n * 7919.0) + 17), soft = rn.value < ch[\attack];
				var attack = if(soft) { 0.03 + (rn.value * 0.09) } { 0.004 };
				// (The note after a flat second slides down from it. A slide
				// written in a line of the catalog is played by as much as
				// `x_line_slide` says: at 0 every note of a line is struck.)
				var sl = if(lined) { e[4] * (get.(\x_line_slide) ? 1) } { e[4] };
				var from = if(((sl > 0) or: { slideNext }) and: { lastBass.notNil }) { lastBass } { hz };
				var slide = (sl * stepDur * 0.45 * (0.4 + (ch[\glide] * 2.2))).max(if(slideNext) { stepDur * 0.8 } { 0.03 });
				var dur = e[2] * stepDur, bodyDur = dur, rel = -1;
				var effDyn, effLv, slam = 0, hzS = hz;
				bassRet = bassOut.not and: { bassArmed };
				bassArmed = bassArmed and: { bassOut };
				effDyn = if(bassRet) { dyn.max(1) } { dyn };
				effLv = if(bassRet) { e[3].max(1) } { e[3] };
				// Sub-step rolling/gallop bass notes and drop returns keep a crisp 4 ms attack.
				if((e[2] < 1) or: { bassRet }) { attack = 0.004 };
				// The first bass note after a drop (`x_drop_impact`), by as
				// much as the dial says: up to half as loud again, on the
				// body, the character and the layer; the body deeper, with
				// more of its harmonics on the front, and from half the dial
				// an octave down where the sub is allowed the note.
				if(bassRet and: { bi[\inPeak] } and: { bi[\sinceDrop] < 16 } and: { bi[\xi] > 0 }) {
					slam = bi[\xi];
					effLv = effLv * (1 + (0.5 * slam));
					attack = 0.003;
					if((slam >= 0.5) and: { lined.not } and: { (hz / 2) >= (band[\lowest] * 0.995) }) { hzS = hz / 2 };
				};
				// One bass note at a time (`x_mono_bass`): a note that would
				// still be sounding when the next begins, its release
				// included, is cut to end there instead.
				if(mono) {
					var here = bassEvs.select { |x| x[0] > e[0] }.collect { |x| x[0] };
					// (The next bar may be the next block's phrase.)
					var nb = blockAt.(riddim, bar + 1);
					var nextPat = if(nb.notNil and: { riddim[\bassPhrases].notNil }) { riddim[\bassPhrases][nb[\bass]] } { bassPat };
					var next = at.(nextPat, bar + 1).collect { |x| x[0] + 16 };
					var gap = (((here ++ next).minItem ? 64) - e[0]) * stepDur;
					if((attack + dur + 0.08 + (deep * 0.14)) > gap) {
						rel = 0.03;
						bodyDur = (gap - attack - rel).max(0.02);
					};
				};
				// (The subject: a passing note is first heard in the bass's
				// character alone, and gets its body the block after, when
				// it has grown — never withholding the body on a bass return.)
				// (And under the articulated square a stab off the downbeat
				// is the square's alone.)
				if(((xSubj > 0) and: { e[3] < 0.5 } and: { bassRet.not }).not
						and: { (sqArt and: { e[0].floor > 0 } and: { e[2] < 3 } and: { bassRet.not }).not }) {
					// (The 808 has this note in place of the body, and the
					// kick stands down, unless the bass is cut here.)
					var eight = eightAt.(e[0]);
					if(eight and: { ctx[\mutedAt].(\bass, n).not }) { eightNow = true };
					note.(if(eight) { \eight } { \bass }, t, [\freq, hzS, \from, if(from == hz) { hzS } { from }, \slide, slide, \dur, bodyDur, \amp, effLv * trim * effDyn,
						\deep, (deep + (0.35 * slam)).min(1), \attack, attack,
						\pres, ((get.(\bass_presence) ? 0) + (0.4 * slam) + if(spaceBass and: { e[0] > 0 }) { 0.3 } { 0 }).min(1),
						\tone, 0.2 + (ch[\shape] * 0.5) + (0.3 * slam), \shape, ch[\shape] * 0.5,
						\rel, rel, \tail, tail] ++ if(eight) { [\front, if(kickHere.(inTriplet, bassPat)) { 1 } { 0 }] } { [] });
				};
				note.(\growl, t, [\freq, hz, \from, from, \slide, slide, \dur, dur, \tail, tail,
					\amp, effLv * trim * effDyn * ch[\level], \attack, attack, \pulseHz, 1 / stepDur,
					// A ghost is left behind by about one note in three.
					\ghost, if(rn.value < 0.35) { ch[\ghost] } { 0 }] ++ ch[\args]
					++ if(bassRet) { [\swell, 0] } { [] } ++ if(xFold > 0) { [\fold, xFold] } { [] });
				// The keyboard over it (`x_bass_layer`): transpose the whole
				// line up an octave for low keys (by the riddim's root, not
				// per-note) so octave jumps stay octave jumps, and follow
				// glide and tail with the sub.
				if(xLayer > 0) {
					var mult = if(riddim[\root].midicps < 72) { 2 } { 1 };
					var stab = sqArt and: { e[2] < 3 };
					note.(\houseBass, t, [\freq, hz * mult, \from, from * mult, \slide, slide,
						\dur, if(stab) { (bodyDur * 0.62).max(0.05) } { bodyDur },
						\amp, effLv * trim * effDyn * xLayer, \kind, xKind, \attack, attack.min(0.02), \tail, tail] ++ tone ++ wobArgs
						++ if(wobOn) { [\pos, ((bar % 8) * 16) + e[0]] } { [] } ++ if(sqArt) { [\art, if(stab) { 1 } { 2 }] } { [] } ++ dirtArgs.(e));
				};
				lastBass = hz;
				slideNext = b2;
			};
		};
		};
		// The second bass, when the plan has one: the same character an
		// octave up, with a fundamental of its own and no sub.
		at.(midPat, bar).do { |e|
			if(e[0] == step) {
				var hz = (riddim[\root] + e[1]).midicps;
				note.(\mid, t, [\freq, hz, \from, if((e[4] > 0) and: { lastMid.notNil }) { lastMid } { hz },
					\slide, (e[4] * stepDur * 0.6).max(0.03), \dur, e[2] * stepDur,
					\amp, e[3] * trim * 0.6 * (0.5 + (ch[\level] * 0.5)), \attack, 0.006, \pulseHz, 1 / stepDur,
					\fund, 0.6, \ghost, 0] ++ ch[\args]);
				lastMid = hz;
			};
		};
		// The kick, as written or as this third of the riddim plays it
		// (`x_kick_ver`).
		kickPat = p[\kick];
		if(kickPat.notNil) { kickFor.(riddim, bar) !? { |kv| kickPat = kv } };
		// (Under the break the written kick, snare, ghost notes, pickup,
		// rolls and hats stand down: the break is the drums.)
		at.(kickPat, bar).do { |e|
			if((e[0] == step) and: { brk.not } and: { eightNow.not } and: { halfKeep.(kickPat, e, 0) }) {
				kickT = td;
				// (Drop impact, `x_drop_impact`: the kick on the drop itself is
				// longer, falls from higher and has a thump in it. The same
				// drum on the same note: see band.scd.)
				note.(\kick, td, [\amp, e[1] * trim * hand.(1)[0]] ++ tone ++ punch
					++ if(bi[\dropNow] and: { bi[\xi] > 0.15 }) {
						[\decay, 0.26 * (1 + (0.45 * bi[\xi])), \sweep, 3.5 * (1 + (0.25 * bi[\xi])), \impact, bi[\xi]] } { [] });
				// The kick ducks the bass (`duck_db`), the space
				// (`x_space_duck`), the chords (`x_pump`) and the kick rumble
				// (`x_rumble`), unless it
				// is cut where this hit lands. (Not the soft hits a version
				// adds: every written hit is louder.)
				if((((get.(\duck_db) ? 0) > 0) or: { (get.(\x_space_duck) ? 0) > 0 } or: { (get.(\x_rumble) ? 0) > 0 } or: { (get.(\x_pump) ? 0) > 0 }) and: { ctx[\mutedAt].(\kick, n).not }
						and: { e[1] >= 0.75 } and: { tracing.not }) { ctx[\duck].(td) };
			};
		};
		// (The clap, `x_clap`: the written hits of the backbeat, not the
		// fills, go over to a clap by as much as the dial says, and the
		// drum under it is left at 15% when it is full.)
		at.(p[\snare], bar).do { |e| if((e[0] == step) and: { rollOn.not } and: { brk.not } and: { (e[1] < 0.75) or: { halfKeep.(p[\snare], e, 1) } }) {
			var h = hand.(2), clapped = (xClap > 0) and: { e[1] >= 0.75 };
			var lv = e[1] * trim * h[0] * if(pkTurns and: { step >= 12 }) { 1 + (0.12 * xPocket) } { 1 };
			note.(\snare, td + h[1] + pkSnare, [\amp, lv * if(clapped) { 1 - (0.85 * xClap) } { 1 },
				\tone, (e[2] + dr2.(13, 29, 0.3)).clip(0, 1)] ++ tone ++ kit);
			// (The gated room opens on the written hits of the backbeat.)
			if(e[1] >= 0.75) { gateOpen.(td + h[1] + pkSnare) };
			if(clapped) {
				note.(\clap, td + h[1] + pkSnare, [\amp, lv * xClap * ease[0], \decay, 0.15 * (1 + dr2.(14, 27, 0.3)) * ease[1]]
					++ if(xEase > 0) { [\pitch, ease[2]] } { [] } ++ tone ++ clapKit);
			} } };
		// Ghost notes (`x_ghosts`): quiet rim taps on the sixteenths between,
		// a pattern of four bars that changes every sixteen, and from the
		// riddim's second third a soft kick on the "and" of four going
		// into every fourth bar.
		if((xGhost > 0) and: { inLock.not } and: { brk.not }) {
			var g = hash.(seed, ((bar div: 16) * 37) + (bar % 4), step + 40);
			if([3, 6, 7, 10, 11, 13, 15].includes(step) and: { p[\snare].notNil } and: { rollOn.not } and: { g < (xGhost * 0.3) }
					and: { at.(p[\snare], bar).every { |e| e[0] != step } }) {
				note.(\snare, td + hand.(3)[1] + pkSnare, [\amp, (0.1 + (g * 0.5)) * trim, \tone, 0.15] ++ tone ++ kit);
			};
			if((step == 14) and: { (bar % 4) == 3 } and: { p[\kick].notNil } and: { (bar * 3) >= riddim[\bars] }
					and: { hash.(seed, bar div: 16, 77) < (xGhost * 0.7) }
					// (Not on top of a hit this version's kick has there.)
					and: { at.(kickPat, bar).every { |e| e[0] != 14 } } and: { eightNow.not }) {
				kickT = td;
				note.(\kick, td, [\amp, 0.45 * trim] ++ tone ++ punch);
			};
		};
		// The pocket's soft pickup: one rim tap on the last sixteenth.
		if((turn == 1) and: { step == 15 } and: { p[\snare].notNil } and: { rollOn.not } and: { brk.not } and: { at.(p[\snare], bar).every { |e| e[0] != 15 } }) {
			note.(\snare, td + pkSnare, [\amp, 0.22 * trim, \tone, 0.15] ++ tone ++ kit);
		};
		// Rolls (`x_stutter`): into the turn of some fourth bars, a run of
		// snare or rim hits that gets louder: four thirty-second notes from
		// the "and" of four, or five that close up from beat four. (The
		// conductor throws about half of them into the echo.)
		if((xStut > 0) and: { inLock.not } and: { brk.not } and: { (bar % 4) == 3 } and: { p[\snare].notNil } and: { rollOn.not }
				and: { hash.(seed, bar, 163) < (xStut * 0.45) }) {
			var hs = hash.(seed, bar, 163), first = if(((hs * 37.3) % 1) < 0.5) { 12 } { 14 };
			if(step == first) {
				var offs = if(first == 12) { [0, 1.25, 2.25, 3, 3.5] } { [0, 0.5, 1, 1.5] };
				var tn = if(((hs * 113.9) % 1) < 0.5) { 0.15 } { 0.8 };
				offs.do { |o, i|
					note.(\snare, td + (o * stepDur), [\amp, (0.35 + (0.5 * i / (offs.size - 1))) * trim, \tone, tn] ++ tone ++ kit);
				};
			};
		};
		// The build roll (`x_snare_build`): through a build the snare, and
		// the clap with it by as much as `x_clap` says, play a roll that
		// doubles: over four bars a bar each of quarter notes, eighths and
		// sixteenths, and a last bar of sixteenths whose second half is
		// thirty-seconds from 45% of the dial up; over eight bars two of
		// half notes, two of quarters, two of eighths and then the same two.
		// From 70% up three builds in ten end in triplets, three to a beat,
		// over the last two beats. Each hit is louder, shorter, brighter
		// and higher than the one before (up to 75% higher: a major sixth).
		// The written snare, the ghost notes and the rolls into the echo
		// stand down while it plays, and it stops at the breath.
		if(rollOn) {
			var bLen = bi[\buildBars], k = bi[\buildStep], st = k % 16, span = bLen * 16, xs = bi[\xs];
			var last = (k div: 16) == (bLen - 1);
			// (Under a break at double time the roll is one step faster,
			// eighths to thirty-seconds of the riddim, which are the
			// break's quarters to sixteenths; and it is tuned with the
			// break. A rate of 0 is two hits a step.)
			var rates = if(straight) { if(bLen >= 8) { [4, 4, 2, 2, 1, 1, 0, 0] } { [2, 1, 0, 0] } } { if(bLen >= 8) { [8, 8, 4, 4, 2, 2, 1, 1] } { [4, 2, 1, 1] } };
			var rollTune = if(straight) { 2 ** ((get.(\x_break_pitch) ? 0) / 12) } { 1 };
			var every = rates[(k div: 16).min(rates.size - 1)];
			// (The dub hand, `x_dub_build`: from half way the roll ends in
			// triplets six times in ten and never in thirty-seconds, and
			// it climbs in pitch by so much less.)
			var xd = bi[\xd] ? 0, ht = (bi[\hb] * 53.9) % 1;
			// (A small build, `x_once`: no ending, and half the climb.)
			var small = bi[\small] ? false;
			var trip = last and: { small.not } and: { ((xs >= 0.7) and: { ht < 0.3 }) or: { (xd >= 0.5) and: { ht < 0.6 } } };
			var offs = if(last and: { st >= 8 }) {
				if(trip) { if((st % 4) == 0) { [0, 4 / 3, 8 / 3] } { [] } } { if(((xs >= 0.45) and: { xd < 0.5 } and: { small.not }) or: { straight }) { [0, 0.5] } { [0] } };
			} { if(every == 0) { [0, 0.5] } { if((st % every) == 0) { [0] } { [] } } };
			offs.do { |o|
				if((k + o) < (span - bi[\gapSteps])) {
					var pr = (k + o) / span;
					var vel = (0.3 + (0.7 * (pr ** 1.35))) * (0.45 + (0.55 * xs)) * trim * if((o == 0) and: { (st % 4) == 0 }) { 1.12 } { 1 };
					var pitch = (1 + (pr * pr * 0.75 * xs * (1 - xd) * if(small) { 0.5 } { 1 })) * rollTune;
					note.(\snare, td + (o * stepDur), [\amp, vel * if(xClap > 0) { 1 - (0.75 * xClap) } { 1 }, \tone, 0.45 + (0.5 * pr),
						\decay, 0.14 - (0.095 * pr), \pitch, pitch] ++ tone ++ kit);
					if(xClap > 0) {
						note.(\clap, td + (o * stepDur), [\amp, vel * xClap, \decay, 0.15 - (0.09 * pr), \pitch, pitch,
							\pan, 0.12 * pr * if((k + if(o > 0) { 1 } { 0 }).odd) { 1 } { -1 }] ++ tone ++ clapKit);
					};
				};
			};
		};
		// The break: thirty-two slots a cycle, two to a step at double time
		// and one otherwise, on the kick's, the snare's and the hat's voices
		// and strips, so mutes, throws, the duck and the builds act on it
		// as on the written drums. Where the plan has a drum sitting out
		// the break's is out too, and its snares stand down under the
		// build's roll. The kick is shorter and a fourth higher than the
		// riddim's (there are several to a bar; the voice keeps it over the
		// lowest note the sub is allowed). The crash is the sweep's cymbal
		// splash, on the sigh's strip. Grit is more crunch, which is more
		// level, so each drum comes down by what was measured (3.4, 1.9 and
		// 1 dB at full) and peaks where it did.
		if(brk) {
			// (Switch-up: the next of the six while the second phrase plays.)
			var kind = nextBreak.(breakKind.(seed, get.(\x_break_kind) ? 0), story[\sw].notNil), bPitch = 2 ** ((get.(\x_break_pitch) ? 0) / 12);
			// (The footwork in threes has no odd slots to lean.)
			var bSwing = if(kind == 11) { 0 } { get.(\x_break_swing) ? 0 }, grit = get.(\x_break_grit) ? 0;
			var bTone = [\crunch, (crunch + (0.5 * grit)).clip(0, 1), \deep, deep];
			// (The boom bap's kick goes with the bass: where the bar's phrase
			// has a note off the one, the kick plays on the bass's notes and
			// the table's own kicks off the one stand down. Not on a step
			// the backbeat or the one has, and on the first only of notes a
			// sixteenth apart.)
			var bassOn = { |st| inTriplet.not and: { at.(bassPat, bar).any { |e| e[0] == st } } };
			// (A step is taken where the table has its backbeat or a kick at
			// full weight. A bass phrase with no note anywhere else leaves
			// the table its own kicks: every bass note is then on a drum.)
			var takenAt = { |st|
				var b0 = if(brkDouble) { st * 2 } { ((bar % 2) * 16) + st }, sp = if(brkDouble) { 2 } { 1 };
				breaks[6].any { |e| (e[0] >= b0) and: { e[0] < (b0 + sp) } and: { (e[1] == 1) or: { (e[1] == 0) and: { e[2] >= 1 } } } };
			};
			var lockKick = (kind == 6) and: { inTriplet.not } and: { at.(bassPat, bar).any { |e| takenAt.(e[0]).not } };
			// (Squash, `x_break_squash`: the quiet hits are lifted toward the
			// loud ones, as a break is that has been through a compressor: a
			// hit at a third of the level is at seven tenths at full. The
			// ghost notes have more of the drum in them with it.)
			var xSquash = get.(\x_break_squash) ? 0, squash = 1 - (0.7 * xSquash);
			var cycle = if(brkDouble) { bar } { bar div: 2 }, base = if(brkDouble) { step * 2 } { ((bar % 2) * 16) + step };
			var span = if(brkDouble) { 2 } { 1 }, slotDur = stepDur / span;
			var phHz = 2200 * (2 ** (1.1 + (1.1 * (pos * 2pi / 6).sin)));
			breakBar.(seed, cycle, kind, xBreak, get.(\x_break_chop) ? 0, breakMode.(riddim, bar, brkDouble)).do { |h0|
				// (Not the kick: its softer hits lifted are more under the
				// bass, and that is the sub's to carry.)
				var h = [h0[0], h0[1], if(h0[1] >= 1) { h0[2] ** squash } { h0[2] }, h0[3], h0[4]];
				if((h[0] >= base) and: { h[0] < (base + span) }) {
					// (An odd slot is later by the break's own swing, up to
					// a third of a slot.)
					var tb = td + ((h[0] - base) * slotDur) + if(h[0].floor.asInteger.odd) { bSwing * slotDur / 3 } { 0 };
					var pr = bPitch * (2 ** (h[4] / 12)), v = h[1].asInteger;
					case
					{ v == 0 } {
						if(p[\kick].notNil and: { (lockKick and: { h[3] < 1 }).not } and: { eightNow.not }) {
							if(h[0] == base) { kickT = kickT ? tb };
							note.(\kick, tb, [\amp, h[2] * trim * (1 - (0.32 * grit)), \freq, 56 * (4 / 3) * pr] ++ bTone ++ punch
								++ if(bi[\dropNow] and: { bi[\xi] > 0.15 } and: { h[0] == base }) {
									[\decay, 0.26 * (1 + (0.45 * bi[\xi])), \sweep, 3.5 * (1 + (0.25 * bi[\xi])), \impact, bi[\xi]] } {
									[\decay, 0.156 / pr * (1 - (0.3 * grit))] });
							if((((get.(\duck_db) ? 0) > 0) or: { (get.(\x_space_duck) ? 0) > 0 } or: { (get.(\x_rumble) ? 0) > 0 } or: { (get.(\x_pump) ? 0) > 0 })
									and: { ctx[\mutedAt].(\kick, n).not } and: { h[3] >= 0.75 } and: { tracing.not }) { ctx[\duck].(tb) };
						};
					}
					{ v <= 2 } {
						if(p[\snare].notNil and: { rollOn.not }) {
							var ghost = v == 2, clapped = (xClap > 0) and: { ghost.not }, lv = h[2] * trim * (1 - (0.2 * grit));
							note.(\snare, tb, [\amp, lv * if(clapped) { 1 - (0.85 * xClap) } { 1 }, \tone, if(ghost) { 0.2 + (0.3 * xSquash) } { 0.85 },
								\decay, if(ghost) { 0.07 } { 0.13 } / pr * (1 - (0.35 * grit)), \pitch, pr] ++ bTone ++ kit);
								// (The gated room opens on the break's backbeat.)
								if(ghost.not and: { h[3] >= 0.75 }) { gateOpen.(tb) };
							if(clapped) {
								note.(\clap, tb, [\amp, lv * xClap * ease[0], \decay, 0.15 / pr * (1 - (0.35 * grit)) * ease[1], \pitch, pr * ease[2]] ++ bTone ++ clapKit);
							};
						};
					}
					{ v <= 5 } {
						if(p[\hat].notNil) {
							note.(\hat, tb, [\amp, h[2] * trim * (1 - (0.1 * grit)), \decay, [0.03, 0.4, 0.16][v - 3] / pr * (1 - (0.3 * grit)),
								\pan, [0.25, -0.2, 0.32][v - 3], \ring, [0, 0.85, 0][v - 3], \tune, pr,
								\phaser, phaser, \phHz, phHz] ++ bTone ++ [\organic, organic] ++ kit);
						};
					}
					// (The second set's clap, on the snare's strip and out with
					// it, and its toms, on the hand drums' and out as the congas
					// are.)
					{ v == 7 } {
						// (`x_break_clap`: how loud that clap is, and at 0 it is not
						// played. Eli, 2026-12-31, of grime's two at the end of every
						// phrase: "clap clap... sounds cheesy". At 1 as it was.)
						// (`x_break_clap_snare`: the snare has the clap's place, the
						// machine's by as much as the drums are a machine: "the hits
						// currently sound a lot like an actual clap right".)
						if(p[\snare].notNil and: { rollOn.not } and: { (get.(\x_break_clap) ? 1) > 0 }) {
							if(((get.(\x_break_clap_snare) ? 0) >= 0.5) or: { cwOn }) {
								note.(\snare, tb, [\amp, h[2] * trim * (1 - (0.2 * grit)) * (get.(\x_break_clap) ? 1), \tone, 0.85,
									\decay, 0.13 / pr * (1 - (0.35 * grit)), \pitch, pr] ++ bTone ++ kit);
							} {
								note.(\clap, tb, [\amp, h[2] * trim * (1 - (0.2 * grit)) * ease[0] * (get.(\x_break_clap) ? 1), \decay, 0.15 / pr * (1 - (0.35 * grit)) * ease[1],
									\pitch, pr * ease[2]] ++ bTone ++ clapKit);
							};
							if(h[3] >= 0.75) { gateOpen.(tb) };
						};
					}
					{ v >= 8 } {
						if(ctx[\mutedAt].(\snare, n).not and: { holdBack.not } and: { beatless.not }) {
							note.(\mperc, tb, [\kind, 2, \freq, mpercHz[v - 6] * pr, \amp, h[2] * 0.6 * mpercLevel[v - 6] * trim,
								\decay, mpercDecay[v - 6] / pr, \pan, mpercPan[v - 6]] ++ bTone);
						};
					}
					{
						if(p[\hat].notNil) {
							note.(\sweep, tb, [\dur, 8 * stepDur, \amp, 0.5 * trim, \fall, 1, \lo, 500, \hi, 11000, \impact, 0.6]);
						};
					};
				};
			};
			if(lockKick and: { p[\kick].notNil } and: { xBreak >= 0.2 } and: { bassOn.(step) } and: { bassOn.(step - 1).not }
					and: { takenAt.(step).not } and: { eightNow.not }) {
				kickT = td;
				note.(\kick, td, [\amp, 0.85 * trim * (1 - (0.32 * grit)), \freq, 56 * (4 / 3) * bPitch, \decay, 0.156 / bPitch * (1 - (0.3 * grit))] ++ bTone ++ punch);
				if((((get.(\duck_db) ? 0) > 0) or: { (get.(\x_space_duck) ? 0) > 0 } or: { (get.(\x_rumble) ? 0) > 0 } or: { (get.(\x_pump) ? 0) > 0 })
						and: { ctx[\mutedAt].(\kick, n).not } and: { tracing.not }) { ctx[\duck].(td) };
			};
		};
		// The hat's phaser (`x_phaser`): its notches move over six bars,
		// against the eight of everything else. With `x_drive_hat` up, offbeats
		// become a driving open hi-hat and a 16th-note top-loop fills the gaps.
		// On psytrance triplet bars (`x_triplets`), hats lock onto the 3-per-beat
		// triplet grid so 16ths and triplets never clash.
		hatPlay = if(brk) { nil } { p[\hat] };
		if(inTriplet and: { hatPlay.notNil }) {
			if([0, 4, 8, 12].includes(step)) {
				var phHz = 2200 * (2 ** (1.1 + (1.1 * (pos * 2pi / 6).sin)));
				var h = hand.(4);
				note.(\hat, td + (stepDur * 4 / 3) + h[1], [
					\amp, (0.68 + (0.25 * xDriveHat)) * trim * h[0],
					\decay, (0.075 + (0.04 * xDriveHat)) * (1 + dr2.(12, 23, 0.3)),
					\pan, -0.22, \phaser, phaser, \phHz, phHz
				] ++ chordTone ++ kit);
				note.(\hat, td + (stepDur * 8 / 3) + h[1], [
					\amp, (0.48 + (0.2 * xDriveHat)) * trim * h[0],
					\decay, 0.025, \pan, 0.26, \phaser, phaser, \phHz, phHz
				] ++ chordTone ++ kit);
			};
		} {
		at.(hatPlay, bar).do { |e|
			if((e[0] == step) and: { (xDriveHat <= 0) or: { [2, 6, 10, 14].includes(step).not } }
					// (The pocket's breath, or in the club pocket its missed hit.)
					and: { ((turn == 0) and: { step >= 12 }).not } and: { ((turn == 2) and: { club } and: { step == 14 }).not }) {
				var h = hand.(4);
				note.(\hat, td + h[1] + pkHat, [\amp, e[1] * trim * h[0],
					\decay, e[2] * (1 + dr2.(12, 23, 0.5)) * if(pkTurns and: { step == 14 }) { 1 - (0.4 * xPocket) } { 1 },
					\phaser, phaser, \phHz, 2200 * (2 ** (1.1 + (1.1 * (pos * 2pi / 6).sin)))] ++ chordTone ++ kit);
			};
		};
		if((xDriveHat > 0) and: { inLock.not } and: { hatPlay.notNil } and: { ((turn == 0) and: { step >= 12 }).not }) {
			var phHz = 2200 * (2 ** (1.1 + (1.1 * (pos * 2pi / 6).sin)));
			if([2, 6, 10, 14].includes(step)) {
				var h = hand.(4);
				if(((turn == 2) and: { club } and: { step == 14 }).not) { note.(\hat, td + h[1] + pkHat, [
					\amp, (0.78 + (0.34 * xDriveHat)) * trim * h[0],
					\decay, (0.10 + (0.09 * xDriveHat)) * (1 + dr2.(12, 23, 0.35)) * if(pkTurns and: { step == 14 }) { 1 - (0.4 * xPocket) } { 1 },
					\pan, [-0.18, 0.22, -0.14, 0.26][(step - 2) div: 4],
					\phaser, phaser, \phHz, phHz
				] ++ chordTone ++ kit) };
			};
			// (Held back through a breakdown when `x_drop_impact` is up.)
			if(step.odd and: { xDriveHat > 0.25 } and: { holdBack.not } and: { at.(p[\hat], bar).every { |e| e[0] != step } }) {
				var h = hand.(4), lv16 = ((xDriveHat - 0.25) / 0.75).clip(0, 1);
				note.(\hat, td + h[1] + pkHat, [
					\amp, [0.28, 0.46, 0.32, 0.52][(step div: 2) % 4] * lv16 * trim * h[0],
					\decay, 0.018 + if((step % 4) == 3) { 0.01 } { 0.0 },
					\pan, if((step div: 2).odd) { -0.32 } { 0.32 },
					\phaser, phaser, \phHz, phHz
				] ++ chordTone ++ kit);
			};
		};
		};
		// The shaker (`x_shaker`): every sixteenth, on the hat's strip and
		// out when the hat is (including the pocket's breath and missed hit),
		// locked to the hat's pocket timing.
		if((xShaker > 0) and: { inLock.not } and: { inTriplet.not } and: { p[\hat].notNil }
				and: { ((turn == 0) and: { step >= 12 }).not } and: { ((turn == 2) and: { club } and: { step == 14 }).not }) {
			var h = hand.(5);
			note.(\hat, td + h[1] + pkHat, [\amp, [0.34, 0.2, 0.42, 0.24][step % 4] * xShaker * trim * h[0],
				\decay, if((step % 4) == 2) { 0.05 } { 0.03 }, \pan, -0.38] ++ tone ++ [\organic, 1]);
		};
		// Congas (`x_congas`): a loop of two bars on the hand drums' strip,
		// one of four, another every sixteen bars. Below half the dial only
		// the main hits play. Sits out when the conductor drops drums, in
		// triplet bars, and on the pocket's bar-8 beat-4 breath.
		if((xCongas > 0) and: { inLock.not } and: { inTriplet.not } and: { ctx[\mutedAt].(\snare, n).not }
				and: { ((turn == 0) and: { step >= 12 }).not } and: { holdBack.not } and: { beatless.not }) {
			var pat = congaPats[(hash.(seed, bar div: 16, 241) * 4).floor.asInteger.min(3)], rel = ((bar % 2) * 16) + step;
			pat.do { |e|
				if((e[0] == rel) and: { (e[2] >= 0.7) or: { xCongas > 0.5 } }) {
					var k = e[1], h = hand.(6);
					note.(\perc, t + h[1], [\freq, (riddim[\root] + [24, 31, 31, 19][k]).midicps,
						\amp, e[2] * (0.3 + (0.35 * xCongas)) * trim * h[0], \decay, [0.2, 0.14, 0.06, 0.3][k],
						\slap, [0.08, 0.15, 0.7, 0.03][k], \pan, [-0.3, 0.3, 0.45, 0][k]] ++ tone);
				};
			};
		};
		// Machine percussion (`x_machine_perc`): a cowbell, a clave and three
		// toms on the hand drums' strip, a figure of two bars, one of four,
		// another every sixteen bars. Below half the dial only the main hits
		// play. It sits out where the congas do.
		if((xMPerc > 0) and: { inLock.not } and: { inTriplet.not } and: { ctx[\mutedAt].(\snare, n).not }
				and: { ((turn == 0) and: { step >= 12 }).not } and: { holdBack.not } and: { beatless.not }) {
			var which = (hash.(seed, bar div: 16, 313) * 4).floor.asInteger.min(3);
			var pat = mpercPats[if(someClave) { [1, 1, 3, 3][which] } { which }], rel = ((bar % 2) * 16) + step;
			pat.do { |e|
				if((e[0] == rel) and: { (e[2] >= 0.7) or: { xMPerc > 0.5 } } and: { someClave.not or: { e[1] == 1 } }) {
					var k = e[1], h = hand.(7);
					note.(\mperc, t + h[1], [\kind, k.min(2), \freq, mpercHz[k],
						\amp, e[2] * (0.3 + (0.35 * xMPerc)) * mpercLevel[k] * trim * h[0], \decay, mpercDecay[k],
						\pan, mpercPan[k]] ++ tone);
				};
			};
		};
		if(xHC > 0) {
			// The house chords (`x_house_chords`): the stab plays a riff of
			// two bars, the same one for the whole riddim. With piano high
			// (`x_piano > 0.4`) shifted chords are built diatonically in the
			// riddim's scale; on synth/deep stabs they plane parallel from
			// the tonic chord (`chords[0]`) so bar 2 never double-transposes.
			// When the plan has the stab sitting out, the riff sits out.
			if(p[\stab].notNil) {
				var hs = hash.(seed, bar div: 16, 259), rel = ((bar % 2) * 16) + step;
				var pick5 = (hs * 5).floor.asInteger.min(4);
				var sh = [[-2, 3], [5, 3], [-2, -5], [3, 5], [7, 5]][pick5];
				var degs = [[5, 6], [3, 6], [2, 3], [6, 5], [4, 3]][pick5];
				var scale = scaleOf.(riddim[\mode]);
				// (In a major key the chord on the seventh degree is diminished:
				// the second's is played in its place.)
				var diaChord = { |d0| var d = if((riddim[\mode] == \ionian) and: { d0 == 6 }) { 1 } { d0 };
					4.collect { |i| var ix = d + (i * 2); scale[ix % 7] + (12 * (ix div: 7)) } };
				houseRiffs[riffIx].do { |e|
					if((e[0] == rel) and: { e[2] >= (1 - xHC) }) {
						var fr = if(e[3] == 0) {
							voiced.(chordHz.(ext.(chord), 55, 4));
						} {
							if(xPiano > 0.4) {
								voiced.(chordHz.(ext.(diaChord.(degs[e[3] - 1])), 55, 4));
							} {
								voiced.(chordHz.(ext.(riddim[\chords][0]), 55, 4)) * (2 ** (sh[e[3] - 1] / 12));
							};
						};
						var wt = 0.7 + (0.3 * e[2]);
						if((xPiano < 1) and: { xSuper < 1 }) {
							note.(\stab, t + pkSkank, [\amp, wt * back * (1 - xPiano) * superOut, \decay, e[1] * stepDur * 1.2, \freqs, fr,
								\cutoff, 1300 * (2 ** dr2.(11, 32, 1.1)) * cutMul] ++ chordTone ++ fmArgs);
						};
						superStab.(t + pkSkank, wt, e[1] * stepDur * 1.2, fr, 1300 * (2 ** dr2.(11, 32, 1.1)) * cutMul);
						if(xPiano > 0) {
							note.(\piano, t + pkSkank, [\amp, wt * trim * xPiano, \decay, (e[1] * stepDur * 1.6) + 0.12, \freqs, fr,
								\bright, (0.5 + dr2.(15, 26, 0.4) + brightAdd).clip(0, 1)] ++ tone);
						};
					};
				};
			};
		} {
		at.(p[\stab], bar).do { |e|
			if(e[0] == step) {
				var fr = voiced.(chordHz.(ext.(chord), 55, 4));
				// The stab's filter opens and closes over some thirty bars.
				if((xPiano < 1) and: { xSuper < 1 }) {
					note.(\stab, t, [\amp, e[1] * back * (1 - xPiano) * superOut, \decay, e[2] * stepDur * 1.2, \freqs, fr,
						\cutoff, 1300 * (2 ** dr2.(11, 32, 1.1)) * cutMul] ++ chordTone ++ fmArgs);
				};
				superStab.(t, e[1], e[2] * stepDur * 1.2, fr, 1300 * (2 ** dr2.(11, 32, 1.1)) * cutMul);
				if(xPiano > 0) {
					note.(\piano, t, [\amp, e[1] * trim * xPiano, \decay, (e[2] * stepDur * 1.6) + 0.12, \freqs, fr,
						\bright, (0.5 + dr2.(15, 26, 0.4) + brightAdd).clip(0, 1)] ++ tone);
				};
			};
		};
		};
		at.(p[\skank], bar).do { |e|
			// (The dub pocket's missed hit: the skank's last chop.)
			if((e[0] == step) and: { ((turn == 2) and: { club.not } and: { step >= 12 }).not }) {
				// (Where a kick plays on this step the chop goes with it, at
				// the drums' time and without the pocket: ahead of a kick by
				// the riddim's lag and the pocket it was heard as a click on
				// the kick's front. Eli's mark of 2026-12-29, on a steppers.)
				note.(\skank, if(kickT.notNil and: { ctx[\mutedAt].(\kick, n).not }) { kickT } { t + pkSkank }, [\amp, e[1] * back, \freqs, voiced.(chordHz.(ext.(chord), 60, 4))] ++ chordTone ++ fmArgs) };
		};
		at.(p[\organ], bar).do { |e|
			if(e[0] == step) {
				note.(\organ, t, [\amp, e[1] * back * if(club.not and: { step.odd }) { 1 - (0.12 * xPocket) } { 1 },
					\dur, e[2] * stepDur * 0.6 * if(club) { 1 } { 1 - (0.25 * xPocket) }, \freqs, voiced.(chordHz.(ext.(chord), 53, 3))] ++ chordTone);
			};
		};
		// The pad (`x_pad`): the chord held on the organ's voice, with a slow
		// front, from every fourth bar line or the chord's change to the
		// next: one voice on each side, the right one an octave up and half
		// as loud. The front is half a bar to two bars, the same for eight
		// bars, and never over six tenths of the note. It plays where the
		// plan has the chords sitting out (it is what is left then), and
		// not in the airlock.
		// (`xPadS`: the dial, or 0 where the pad is the voice saved for
		// the drop. The dial itself was once asked here, and the saved
		// pad was then played at no level.)
		if((xPadS > 0) and: { step == 0 } and: { inLock.not }) {
			var xPad = xPadS, cbs = riddim[\chordBars], cb = { |b| cbs[b % cbs.size] };
			// (A key change ends the held chord: it begins again in the new
			// key.)
			var kb = { |b| keyAtBar.(riddim, b) };
			if(((bar % 4) == 0) or: { cb.(bar) != cb.(bar - 1) } or: { kb.(bar) != kb.(bar - 1) }) {
				var held = 1, hold, front, fr;
				while { (held < 4) and: { ((bar + held) % 4) != 0 } and: { cb.(bar + held) == cb.(bar + held - 1) }
						and: { kb.(bar + held) == kb.(bar + held - 1) } } { held = held + 1 };
				hold = held * 16 * stepDur;
				front = ([8, 16, 24, 32][(hash.(seed, bar div: 8, 307) * 4).floor.asInteger.min(3)] * stepDur).min(hold * 0.6);
				fr = chordHz.(ext.(chord), 53, 3);
				if(xSuper < 1) {
					[[-0.45, 1, 1], [0.45, 2, 0.5]].do { |v|
						note.(\organ, t, [\amp, xPad * padLevel * v[2] * trim * superOut, \dur, hold - front, \attack, front, \rel, 8 * stepDur,
							\pan, v[0], \freqs, fr * v[1]] ++ chordTone);
					};
				};
				// The supersaw's share of the pad (`x_super`): one voice, the
				// chord and its lowest note an octave up, on the organ's
				// strip. Its filter drifts over some thirty bars, and
				// through a breakdown it opens with the Filter build.
				if(xSuper > 0) {
					var c0 = 1600 * (2 ** dr2.(16, 29, 0.9));
					note.(\superPad, t, [\amp, xPad * superPadLevel * trim * superIn, \attack, front, \dur, hold - front, \rel, 8 * stepDur,
						\freqs, fr.keep(3) ++ [fr[0] * 2], \cutoff, c0 * cutMul, \cutTo, c0 * cutAt.(n + (held * 16) - 1)] ++ tone);
				};
			};
		};
		// The voice as an instrument (`x_mic_inst`; Eli, 2026-12-31: "a
		// sample of someone singing, that gets used in fun beat-driven
		// ways... play them as an instrument instead of an effect"; and of
		// the first try, which was a figure of three to seven sixteenths
		// going round on four syllables at any of eight intervals: "doesn't
		// come across as an instrument yet... more melody?", "too
		// repetitive", "thru a moving phaser?"). One short slice of one
		// microphone recording is the instrument for thirty-two bars, and
		// every note is that slice at another pitch, on the microphone's
		// strip. The tune is two bars long, on the riddim's pentatonic,
		// rising and falling once or twice across the two bars; the fourth
		// bar of every four is another tune and ends on the root; it is new
		// every sixteen bars. A phrase of four bars is played or left out
		// (the dial is how many are played, and how many notes a tune
		// has), so the voice comes and goes. Every note goes through a
		// phaser that moves once round in eight bars. And it is in tune: the
		// desk knows the slice's own pitch and plays it so that it is the
		// riddim's root.
		if(((get.(\x_mic_inst) ? 0) > 0) and: { inLock.not } and: { beatless.not } and: { tracing.not } and: { ctx[\clipCount].(\mic) > 0 }) {
			// (A track has from half of the dial to all of it: "I like B, I
			// like C, i want tracks with each".)
			var xInst = (get.(\x_mic_inst) ? 0) * (0.5 + (0.5 * hash.(seed, 0, 431))), sec = bar div: 16, sec32 = bar div: 32, rel = ((bar % 2) * 16) + step;
			var at = (sec * 64) + (if((bar % 4) == 3) { 32 } { 0 }) + rel, when = bar + (step / 16);
			// Its rhythm (Eli, of the tune on any sixteenth: "should be more
			// complex. still to the beat but like. syncopated?"): one of four
			// figures of a bar, each of five or six places that push across
			// the beat and begin on the one (the tresillo and three of the
			// clave's kind; two that were all off the beat were taken out:
			// "i don't actually like this rhythm pattern"), and the next of the
			// four in the second bar and another in the fourth. The dial is how many of a
			// figure's places sound, and now and then a note between them.
			// (Or four from Brazil, `x_mic_brazil` over a half: "could we try
			// some brazillian rhythms": a bossa clave, a tamborim figure,
			// partido alto, an agogo.)
			var pal = palOf.value, figI = (hash.(seed, sec, 423) * 4).floor.asInteger.min(3) + (bar % 2) + if((bar % 4) == 3) { 2 } { 0 };
			// (A groove palette, `x_world_rhythm`, over both when up.)
			var micPat = if(pal > 0) { worldFig.(pal, figI, bar) } {
				if((get.(\x_mic_brazil) ? 0) >= 0.5) { [[0, 3, 6, 10, 13], [0, 2, 5, 7, 9, 12, 14], [0, 3, 5, 7, 10, 12, 14], [0, 2, 4, 7, 9, 11, 14]] }
					{ [[0, 3, 6, 8, 11, 14], [0, 3, 6, 10, 12], [0, 3, 6, 9, 12, 14], [0, 3, 7, 10, 14]] }[figI % 4] };
			// With the conductor on, it plays where the story has let it in
			// (the reveals named "voice"); with it off, a phrase of four
			// bars is played or left out by the dial.
			var letIn = if((get.(\cond_auto) ? 1) > 0.5) { (ctx[\revealsAt] !? { |f| f.(n) } ? []).any { |g| g[\voice] == \micinst } }
				{ hashM.(seed, bar div: 4, 421) < (0.35 + (0.65 * xInst)) };
			// (The evolving cell, `x_mutate`.)
			var mu = mutOf.(seed, bar, rel, micPat.includes(step));
			// The collage and the choir (`x_mic_collage`, `x_mic_choir`;
			// MORE_CREATIVE_SOUNDS.md, 1A and 1D). The slice above stays the
			// anchor and has at least 55% of the hits. With the collage up:
			//   a syllable  on an odd sixteenth, at odds of 30% of the dial,
			//        the hit is another place of the recording, half a
			//        sixteenth long, not tuned, through the radio band, 4 dB
			//        under, to the right
			//   an answer   in the third and fourth bars of four, at odds of
			//        35% of the dial, the hit is a place of another
			//        recording, a fifth up (or an octave), further right
			//   backwards   once in two bars at the most (at 60% of the
			//        dial), a third place played backwards for two or three
			//        sixteenths, so that it ends on beat two or beat four
			//   a ratchet   the last hit of four bars, at 15% of the dial, is
			//        three or four in thirty-seconds, rising, left to right
			//   a droop     a held note that ends two bars, at 20% of the
			//        dial, falls three to seven semitones as it ends
			// And with the choir up, a held note in the second half of
			// the second bar of two (at odds of the dial, drawn once for the
			// two bars) has two quiet shadows: a fifth over it to the left,
			// 18 ms late and 7 dB under, and an octave under it (or a minor
			// third over) to the right, 29 ms late and 9 dB under, both dark
			// and with an attack of 60 ms.
			var xCol = get.(\x_mic_collage) ? 0, xChoir = get.(\x_mic_choir) ? 0, wide = 0.5 + (0.5 * (get.(\x_spread) ? 0));
			var aM = hash.(seed, sec32, 405), pM = hash.(seed, sec32, 409), rootHz = riddim[\root].midicps;
			var drv = hash.(seed, sec, 415) * 0.4, swp = 0.5 + (0.5 * (2pi * when / 8).sin);
			if(letIn and: { xCol > 0 } and: { step == if((bar % 2) == 0) { 9 } { 1 } } and: { hashM.(seed, bar div: 2, 445) < (0.6 * xCol) }) {
				var long = hashM.(seed, bar div: 2, 446) < 0.5;
				ctx[\micNote].(aM, (pM + 0.2) % 1, 1, stepDur * if(long) { 3 } { 2 }, 0.8, 0, -0.35 * wide, drv, swp, rootHz,
					t + if(long) { 0 } { stepDur }, 1);
			};
			if(letIn and: { (mu[\soft] and: { mu[\play] }) or: { if(micPat.includes(step)) { mu[\play] and: { hash.(seed, at, 403) < (0.45 + (0.55 * xInst)) } }
					{ hash.(seed, at, 404) < (0.05 * xInst) } } }) {
				var penta = fiveOf.(riddim, n);
				var turns = if(hash.(seed, sec, 411) < 0.5) { 1 } { 2 };
				var idx = (2 + (2.4 * (2pi * ((rel / 32 * turns) + hash.(seed, sec, 412))).sin)).round.asInteger.clip(0, 4);
				// (Five notes of the scale about the root: the two under it,
				// the root and the two over.)
				var semi = mu[\flip] ? if(((bar % 4) == 3) and: { step >= 12 }) { 0 } { [penta[3] - 12, penta[4] - 12, penta[0], penta[1], penta[2]][idx] };
				var long = hash.(seed, at, 413) < 0.4, dur = stepDur * if(long) { 1.7 } { 0.9 };
				var ht = hash.(seed, sec, 416), tn = if(ht < 0.25) { 0.6 } { if(ht < 0.4) { -0.5 } { 0 } };
				var amp = (0.65 + (0.35 * hash.(seed, at, 417))) * if(mu[\soft]) { 0.5 } { 1 };
				var pan = sideOf[\micinst] ? (hopPan.(rel) ? (0.3 * (2pi * when / 4).sin)), hs = hash.(seed, at, 439);
				case
				{ (xCol > 0) and: { step.odd } and: { hs < (0.3 * xCol) } } {
					ctx[\micNote].(aM, (pM + 0.37) % 1, 1, stepDur * 0.5, amp * 0.63, 0.5, 0.55 * wide, drv, swp, 0, t);
				}
				{ (xCol > 0) and: { (bar % 4) >= 2 } and: { hs >= (0.3 * xCol) } and: { hs < (0.65 * xCol) } } {
					ctx[\micNote].((aM + 0.41) % 1, (pM + 0.61) % 1, 2 ** ((semi + if(hash.(seed, sec, 447) < 0.7) { 7 } { 12 }) / 12), dur, amp, tn,
						0.75 * wide, drv, swp, rootHz, t);
				}
				{ (xCol > 0) and: { (bar % 4) == 3 } and: { step >= 12 } and: { hash.(seed, at, 441) < (0.15 * xCol) } } {
					var k = if(hashM.(seed, at, 442) < 0.5) { 3 } { 4 };
					k.do { |j|
						ctx[\micNote].(aM, pM, 2 ** (semi / 12), stepDur * 0.4, amp * (0.5 + (0.5 * j / (k - 1))), tn, ((j / (k - 1)) - 0.5) * 1.3 * wide,
							drv, swp, rootHz, t + (j * stepDur * 0.5));
					};
				}
				{
					var droop = if((xCol > 0) and: { long } and: { bar.odd } and: { step >= 10 } and: { hash.(seed, at, 443) < (0.2 * xCol) }) { 3 + (4 * hashM.(seed, at, 444)) } { 0 };
					ctx[\micNote].(aM, pM, 2 ** (semi / 12), dur, amp, tn, if(xCol > 0) { pan - (0.35 * wide * xCol) } { pan }, drv, swp, rootHz, t, 0, droop);
					if((xChoir > 0) and: { long } and: { bar.odd } and: { step >= 8 } and: { hash.(seed, bar div: 2, 449) < xChoir }) {
						bloomTo = n + 4;
						ctx[\micNote].(aM, pM, 2 ** ((semi + 7) / 12), dur * 1.6, amp * 0.45, -0.5, -0.75, drv, swp, rootHz, t + 0.018, 0, 0, 1);
						ctx[\micNote].(aM, pM, 2 ** ((semi + if(hash.(seed, at, 451) < 0.6) { -12 } { 3 }) / 12), dur * 1.6, amp * 0.35, -0.5, 0.75, drv, swp, rootHz,
							t + 0.029, 0, 0, 1);
					};
				};
				if(mu[\ratchet]) { ctx[\micNote].(aM, pM, 2 ** (semi / 12), stepDur * 0.4, amp * 0.6, tn, pan, drv, swp, rootHz, t + (stepDur * 0.5)) };
			};
		};
		// (The double-time flip: a soft hat on every odd sixteenth.)
		if((flipMode == 2) and: { step.odd } and: { inLock.not } and: { beatless.not }) {
			note.(\hat, t, [\amp, 0.3 * trim, \decay, 0.03] ++ tone);
		};
		// MORE_CREATIVE_SOUNDS.md: what the sequencer tells the desk's new
		// machines. With the dials at 0 nothing is sent.
		micSynthAt = [hash.(seed, bar div: 32, 461), hash.(seed, bar div: 32, 463), (hash.(seed, bar div: 32, 467) * 29.3) % 1];
		if(tracing.not) {
			// The chord, an octave up from middle C, for the singing drums
			// and the vocoder as an instrument.
			if(((get.(\x_resonator) ? 0) > 0) or: { (get.(\x_vocode_inst) ? 0) > 0 }) {
				ctx[\chordTones] !? { |f| f.(chordHz.(chord, 60, 4).collect { |hz| scaleSnap.(hz, riddim) }) };
			};
			// The stereo story (`x_stereo_story`): over the last four bars of
			// a build what is over 220 Hz narrows, to 18% of its width at
			// full by the breath; from the drop it is 135% and comes back
			// over eight bars. Narrow in a skeleton spotlight, wide in the
			// shadows.
			{
				var x = get.(\x_stereo_story) ? 0, w = 1;
				if((x > 0) and: { bi[\active] }) {
					var left = (bi[\buildBars] * 16) - bi[\buildStep];
					if(bi[\inGap]) { w = 1 - (0.82 * x) } {
						if(bi[\inBuild] and: { left <= 64 }) { w = 1 - (0.82 * x * (1 - (left / 64))) } {
							if(bi[\inPeak] and: { bi[\sinceDrop] < 128 }) { w = 1 + (0.35 * x * (1 - (bi[\sinceDrop] / 128))) };
						};
					};
				};
				// (And in two of the spotlights, where no drop has it: half
				// as wide at full for the skeleton, a quarter wider where
				// only the echoes and the chamber are heard.)
				if((x > 0) and: { w == 1 }) {
					var names = (ctx[\story2At] !? { |f| f.(n) }) ? [];
					if(names.any { |nm| nm == "skeleton" }) { w = 1 - (0.5 * x) } { if(names.any { |nm| nm == "shadows only" }) { w = 1 + (0.25 * x) } };
				};
				// (`x_stereo_blooms`: and a quarter wider for the four
				// sixteenths of a choir's bloom, and through the wash
				// that ends the riddim.)
				if((x > 0) and: { w == 1 } and: { (get.(\x_stereo_blooms) ? 0) >= 0.5 }
					and: { ((n < bloomTo) and: { n >= (bloomTo - 4) }) or: { (ctx[\washAt] !? { |f| f.(n) }) ? false } }) { w = 1 + (0.25 * x) };
				ctx[\stereoWidth] !? { |f| f.(w, t) };
				ctx[\vocodeHold] !? { |f| f.(held == 2, t) };
			}.value;
			// The space chopper (`x_space_chop`): the chamber's and the echo's
			// returns are open on the sixteenths of a figure and down by up to
			// 24 dB between them. The figure is one of four, new every
			// sixteen bars (a dub figure, Euclid's five and seven, a lope of
			// six), or the groove palette's.
			{
				var x = get.(\x_space_chop) ? 0, g = 1;
				if((x > 0) and: { inLock.not } and: { beatless.not }) {
					var pal = palOf.value, hk = (hash.(seed, bar div: 16, 5701) * 4).floor.asInteger.min(3);
					var fig = if(pal > 0) { worldFig.(pal, hk, bar) } {
						[[0, 3, 6, 8, 10, 13], worldFig.(5, 0, bar), worldFig.(5, 1, bar), [0, 3, 5, 8, 11, 13]][hk] };
					if(fig.includes(step).not) { g = (-24 * x).dbamp };
				};
				ctx[\spaceChop] !? { |f| f.(g, t) };
			}.value;
			// The glitch catch (`x_glitch_catch`): in the last bar of an
			// eight-bar phrase, at odds of half the dial and never two phrases
			// running, the last beat or the last two are a catch: a slice of
			// a sixteenth, an eighth, a thirty-second or a triplet, repeated
			// to the bar line, in one of the catcher's four ways (the fourth
			// is an eighth, a sixteenth, then two thirty-seconds). None in a
			// break or in the breath before a drop: the conductor has the
			// band out there, and a catch was of its tails.
			{
				var x = get.(\x_glitch_catch) ? 0, ph = bar div: 8;
				if((x > 0) and: { inLock.not } and: { beatless.not } and: { bi[\inBreak].not } and: { bi[\inGap].not } and: { (bar % 8) == 7 } and: { hash.(seed, ph, 5101) < (0.5 * x) }
						and: { hash.(seed, ph - 1, 5101) >= (0.5 * x) }) {
					var mode = (hashM.(seed, ph, 5102) * 4).floor.asInteger.min(3), from = if(hashM.(seed, ph, 5103) < 0.5) { 12 } { 8 };
					if(mode == 3) {
						[[12, 2, 1], [14, 1, 1], [15, 0.5, 2]].do { |e| if(step == e[0]) { ctx[\glitchCatch] !? { |f| f.(stepDur * e[1], e[2], 3, t) } } };
					} {
						if(step == from) {
							var len = stepDur * [1, 2, 0.5, 0.667][(hashM.(seed, ph, 5104) * 4).floor.asInteger.min(3)];
							ctx[\glitchCatch] !? { |f| f.(len, (((16 - from) * stepDur) / len).round.clip(2, 16), mode, t) };
						};
					};
				};
			}.value;
			// The vocoder's stepped vowels (`x_vocode_src` over two thirds):
			// on a figure of the groove palette, one of two vowels, the two
			// new every sixteen bars.
			if(((get.(\x_vocode_inst) ? 0) > 0) and: { (get.(\x_vocode_src) ? 0) > 0.67 } and: { inLock.not } and: { beatless.not }) {
				var sec = bar div: 16, fig = worldFig.(palOf.value, (hash.(seed, sec, 5801) * 4).floor.asInteger.min(3) + (bar % 2), bar);
				if(fig.includes(step)) {
					var one = (hash.(seed, sec, 5802) * 4).floor.asInteger.min(3), two = (one + 1 + (hash.(seed, sec, 5803) * 3).floor.asInteger.min(2)) % 4;
					ctx[\vocodeStep] !? { |f| f.(if(hash.(seed, n, 5804) < 0.5) { one } { two }, stepDur, t) };
				};
			};
			// The flare on a throw (`x_listen_throws`, with `x_fx_listen`
			// up): as the conductor throws something into the echo.
			if(((get.(\x_fx_listen) ? 0) > 0) and: { (get.(\x_listen_throws) ? 0) > 0.5 } and: { (ctx[\ghostAt] !? { |f| f.(n, 0) }) ? false }) {
				ctx[\listenFlare] !? { |f| f.(t) };
			};
			// A snag of the tape (`x_tape_age`): in one bar of eighteen at
			// full, on one sixteenth of it, the echo's pitch dips by 1.5 to
			// 4 semitones.
			{
				var x = get.(\x_tape_age) ? 0;
				if((x > 0) and: { hashM.(seed, bar, 5901) < (x / 18) } and: { step == (hashM.(seed, bar, 5902) * 16).floor.asInteger.min(15) }) {
					ctx[\tapeSnag] !? { |f| f.(0.09 * (1 - (2 ** ((1.5 + (2.5 * hashM.(seed, bar, 5903))).neg / 12))), t) };
				};
				// Its backwards ghost (`x_tape_ghost`): half a bar before a
				// throw into the echo, on this share of them, and not while
				// one is going.
				if((x > 0) and: { (get.(\x_tape_ghost) ? 1) > 0 } and: { (n >= ghostUntil) or: { n <= (ghostUntil - 8) } }
						and: { (ctx[\ghostAt] !? { |f| f.(n) }) ? false } and: { hash.(seed, n, 5905) < x }) {
					ghostUntil = n + 8;
					ctx[\tapeGhost] !? { |f| f.(8 * stepDur, t) };
				};
			}.value;
		};
		// Clicks and taps (`x_micro`): two small sounds on the hand drums'
		// strip, each going round in a cycle of its own, five sixteenths
		// and seven, against the sixteen of the bar. Which has which, and
		// which steps of each cycle sound, is new every sixteen bars; the
		// dial is how many of them do. The ping is on a note of the
		// riddim's pentatonic, three or four octaves over the root, a little
		// late and to the right; the tap is a block of wood, to the left.
		// They play on through the drops and stop for the airlock. Their
		// levels were set by measurement: each peaks 12 to 16 dB under the
		// snare.
		if((xMicro > 0) and: { inLock.not } and: { beatless.not }) {
			var sec = bar div: 16, k = n - (sec * 256);
			var per = if(hash.(seed, sec, 149) < 0.5) { 5 } { 7 }, kp = k % per, kq = k % (12 - per);
			var hp = hash.(seed, (sec * 16) + kp, 149.5), hq = hash.(seed, (sec * 16) + kq, 151.5);
			// (The evolving cell on these too, `x_mutate` with
			// `x_mutate_wide` up: a click may be left out, one may sound
			// softly where none was, or be doubled a thirty-second on.)
			var wide = ((get.(\x_mutate) ? 0) > 0) and: { (get.(\x_mutate_wide) ? 1) > 0.5 };
			var asIs = { |hit| (play: hit, flip: nil, ratchet: false, soft: false) };
			var hitP = hp < (0.08 + (0.3 * xMicro)), hitQ = (hq < (0.06 + (0.2 * xMicro))) or: { (kq == 0) and: { xMicro > 0.3 } };
			var muP = if(wide) { mutOf.(seed, bar, 32 + kp, hitP) } { asIs.(hitP) }, muQ = if(wide) { mutOf.(seed, bar, 44 + kq, hitQ) } { asIs.(hitQ) };
			if(muP[\play]) {
				var penta = pentaOf.(riddim[\mode]);
				var h2 = (hp * 71.3) % 1;
				var hz = (riddim[\root] + 48 + penta[(h2 * 5).floor.asInteger.min(4)] + if(kp.odd) { 12 } { 0 }).midicps;
				while { hz < 800 } { hz = hz * 2 };
				note.(\perc, t + (hp * 0.012), [\mode, 1, \freq, hz, \decay, 0.018 + (h2 * 0.037),
					\amp, (0.63 + (h2 * 0.37)) * trim * 0.48 * if(muP[\soft]) { 0.5 } { 1 }, \pan, 0.45 + (h2 * 0.4)]);
				if(muP[\ratchet]) {
					note.(\perc, t + (hp * 0.012) + (stepDur * 0.5), [\mode, 1, \freq, hz, \decay, 0.018 + (h2 * 0.037),
						\amp, (0.63 + (h2 * 0.37)) * trim * 0.48 * 0.6, \pan, 0.45 + (h2 * 0.4)]);
				};
			};
			if(muQ[\play]) {
				var h3 = hash.(seed, sec, 152.5), soft = if(muQ[\soft]) { 0.5 } { 1 };
				note.(\perc, t, [\mode, 2, \freq, 520 * (2 ** (h3 * 0.8)), \decay, 0.025 + (hq * 0.035),
					\amp, (if(kq == 0) { 1 } { 0.6 }) * trim * 0.48 * soft, \pan, -0.6]);
				if(muQ[\ratchet]) {
					note.(\perc, t + (stepDur * 0.5), [\mode, 2, \freq, 520 * (2 ** (h3 * 0.8)), \decay, 0.025 + (hq * 0.035),
						\amp, (if(kq == 0) { 1 } { 0.6 }) * trim * 0.48 * 0.6, \pan, -0.6]);
				};
			};
		};
		// Hypnotic polymetric techno sequence (`x_seq`): odd-length (7, 9, 11,
		// or 13 step) modular/acid cells cycling against the 4/4 bar on the
		// stab strip, with unsynced 23- and 13-bar filter drift. When
		// `x_squelch` is up, the sequence morphs toward FM/formant squelch.
		// (It is a part of its own: a block of the plan that has the chord
		// stab sitting out does not take it away. It used to, and under
		// the locked bass styles, which vary the upper layers, it was gone
		// for eight bars at a time.)
		// (Where the arpeggio has a block, the sequence sits it out: the
		// two are never heard at once. In a bar of triplets the arpeggio
		// is out and the sequence has the bar, as it always had.)
		// (And it waits where a relay has the other voice's turn.)
		if((xSeq > 0) and: { inLock.not } and: { (arpOn and: { inTriplet.not }).not } and: { held != 1 }) {
			var sec = bar div: 16, k = n - (sec * 256);
			var len = [7, 9, 11, 13][(hash.(seed, sec, 191) * 4).floor.asInteger.min(3)];
			var posC = k % len, h = hash.(seed, (sec * 16) + posC, 193);
			// (The evolving cell on the sequence too, `x_mutate` with
			// `x_mutate_wide` up: a note of the cell may be left out, one
			// may sound softly where none was, its pitch may go to the
			// flat second, the ninth or the octave, or it may be doubled
			// a thirty-second on. Never the cell's first.)
			var hitA = (posC == 0) or: { h < (0.22 + (0.58 * xSeq)) };
			var mu = if(((get.(\x_mutate) ? 0) > 0) and: { (get.(\x_mutate_wide) ? 1) > 0.5 }) { mutOf.(seed, bar, if(posC == 0) { 0 } { 16 + posC }, hitA) }
				{ (play: hitA, flip: nil, ratchet: false, soft: false) };
			if(mu[\play]) {
				var cell = switch(riddim[\mode], \phrygian, { [0, 1, 7, 10, 12] }, \ionian, { [0, 4, 7, 11, 12] },
					\mixolydian, { [0, 4, 7, 10, 12] }, { [0, 3, 7, 10, 12] });
				var h2 = (h * 73.1) % 1;
				var semi = mu[\flip] ? if(posC == 0) { 0 } { cell[(h2 * 5).floor.asInteger.min(4)] };
				var hz = (riddim[\root] + 24 + semi + if(((h * 31.7) % 1) < 0.28) { 12 } { 0 }).midicps;
				var cut = 420 * (2 ** (1.2 + (drift.(seed, 31, pos, 23) * 1.9) + (drift.(seed, 32, pos, 13) * 0.7)));
				var acc = if((posC == 0) or: { ((h * 59.3) % 1) < 0.3 }) { 0.85 } { 0.25 };
				var fmR = [2.0, 2.76, 1.414, 3.5][(hash.(seed, sec, 194) * 4).floor.asInteger.min(3)];
				while { hz < 200 } { hz = hz * 2 };
				[[0, if(mu[\soft]) { 0.5 } { 1 }, 1]].addAll(if(mu[\ratchet]) { [[stepDur * 0.5, 0.6, 0.5]] } { [] }).do { |e|
					note.(\acidStab, t + e[0], [
						\freq, hz, \amp, (0.55 + (0.35 * acc)) * trim * (0.45 + (0.55 * xSeq)) * e[1],
						\dur, stepDur * (0.7 + (acc * 0.65)) * e[2], \pan, if(posC.odd) { 0.34 } { -0.34 },
						\cutoff, cut * acidMul, \res, 0.45 + (0.35 * acc) + acidRes, \accent, acc,
						\squelch, xSquelch * 0.75, \fmRatio, fmR, \chirpHz, 16 + (h2 * 30),
						\vowel, (h + drift.(seed, 33, pos, 19)) % 1
					] ++ tone);
				};
			};
		};
		// The arpeggiator (`x_arp`), on the stab's strip: the bar's chord as
		// the stab would play it (its voicing, its ninth or eleventh, the
		// key the last drop left), one note at a time over one to three
		// octaves (`x_arp_span`), on the acid voice or, by `x_super`, a
		// supersaw pluck. `x_arp_rate`: eighths, sixteenths, or sixteenths
		// in threes, where three notes go round against the four of the
		// beat and the three move one note along the chord each bar.
		// `x_arp_shape`: up, down, up and down, or an order drawn from the
		// riddim's seed. It is a part of its own, as the sequence is: the
		// plan's thinning of the stab does not take it away. It has the
		// blocks `arpOn` gives it, and sits out the airlock, bars of
		// triplets and wherever the conductor has the chords out. The
		// Filter build opens it through a breakdown, and its filter drifts
		// on periods of its own, seventeen bars and eleven.
		if(arpOn and: { inLock.not } and: { inTriplet.not } and: { ctx[\mutedAt].(\stab, n).not }) {
			var rate = ((get.(\x_arp_rate) ? 0) * 3).floor.asInteger.clip(0, 2);
			var shape = ((get.(\x_arp_shape) ? 0) * 4).floor.asInteger.clip(0, 3);
			var span = 1 + ((get.(\x_arp_span) ? 0) * 3).floor.asInteger.clip(0, 2);
			if((rate > 0) or: { step.even }) {
				var k = n - ((bar div: 16) * 256), ladder = List.new, size, order, ix, hz, acc, cut, lv, len, pn;
				span.do { |o|
					voiced.(chordHz.(ext.(chord), 55, 4)).collect { |hz| scaleSnap.(hz, riddim) }.do { |f|
						var x = f * (2 ** o);
						if(ladder.every { |y| ((x / y) - 1).abs > 0.001 }) { ladder.add(x) };
					};
				};
				ladder = ladder.asArray.sort;
				size = ladder.size;
				order = switch(shape,
					0, { (0..(size - 1)) },
					1, { (0..(size - 1)).reverse },
					2, { if(size < 3) { (0..(size - 1)) } { (0..(size - 1)) ++ (1..(size - 2)).reverse } },
					{
						// (Numbers drawn one after another from one generator:
						// `hash` over 0, 1, 2... is a row of even steps, and
						// would give every riddim one of a few orders.)
						var rv = ctx[\rngMake].((seed * 7.0) + 313), keys = size.collect { rv.value };
						(0..(size - 1)).sort { |a, b| keys[a] < keys[b] };
					});
				ix = if(rate == 2) { ((k div: 16) + (k % 3)) % order.size } { (if(rate == 0) { k div: 2 } { k }) % order.size };
				hz = ladder[order[ix]];
				acc = if(if(rate == 2) { (k % 3) == 0 } { ix == 0 }) { 0.85 } { if((step % 4) == 0) { 0.5 } { 0.25 } };
				cut = 520 * (2 ** (1.0 + (drift.(seed, 34, pos, 17) * 1.8) + (drift.(seed, 35, pos, 11) * 0.6)));
				lv = (0.5 + (0.4 * acc)) * trim * (0.4 + (0.6 * xArp));
				len = stepDur * if(rate == 0) { 2 } { 1 } * (0.6 + (0.5 * acc));
				pn = if(ix.odd) { 0.3 } { -0.3 };
				if(xSuper < 1) {
					note.(\acidStab, t, [\freq, hz, \amp, lv * superOut, \dur, len, \pan, pn,
						\cutoff, cut * acidMul, \res, 0.35 + (0.3 * acc) + acidRes, \accent, acc] ++ tone);
				};
				if(xSuper > 0) {
					note.(\super, t, [\amp, lv * superIn * superPluckLevel, \rel, len + 0.05, \freqs, [hz, hz, hz * 2, hz * 2],
						\cutoff, cut * 1.3 * cutMul, \cutTo, cut * 1.3 * cutMul, \pluck, 0.5 + (0.5 * acc), \pan, pn] ++ tone);
				};
			};
		};
		// Forest / darkpsy duelling FM & formant squelches (`x_squelch`):
		// gated 16th-note creature bursts on the perc strip, alternating
		// high-formant right vs low-FM left across the stereo field.
		if((xSquelch > 0) and: { inLock.not }) {
			var ph = bar div: 2, hb = hash.(seed, ph, 197);
			if(hb < (0.25 + (0.65 * xSquelch))) {
				var bStart = [2, 6, 10, 14, 18, 22, 26][(((hb * 29.3) % 1) * 7).floor.asInteger.min(6)];
				var bLen = 2 + ((((hb * 53.7) % 1) * 4).floor.asInteger.min(3));
				var rel = ((bar % 2) * 16) + step;
				if((rel >= bStart) and: { rel < (bStart + bLen) }) {
					var idx = rel - bStart, hs = hash.(seed, (ph * 32) + rel, 199);
					var side = if((ph + (idx div: 2)).odd) { 1 } { -1 };
					var penta = pentaOf.(riddim[\mode]);
					var oct = if(side > 0) { 36 } { 24 };
					var hz = (riddim[\root] + oct + penta[(hs * 5).floor.asInteger.min(4)]).midicps;
					var fmR = [1.414, 2.0, 2.76, 3.5, 5.13][(((hs * 41.9) % 1) * 5).floor.asInteger.min(4)];
					while { hz < 220 } { hz = hz * 2 };
					note.(\acidPerc, t, [
						\freq, hz, \amp, (0.88 + (0.42 * ((hs * 17.3) % 1))) * trim * (0.45 + (0.55 * xSquelch)),
						\dur, stepDur * (0.65 + (((hs * 23.1) % 1) * 0.9)), \pan, side * 0.72,
						\cutoff, if(side > 0) { 1800 } { 750 }, \res, 0.72, \accent, 0.85,
						\squelch, 0.65 + (0.35 * xSquelch), \fmRatio, fmR,
						\chirpHz, 20 + (((hs * 67.1) % 1) * 42), \vowel, (hs * 83.7) % 1
					] ++ tone);
				};
			};
		};
		// The riser (`x_riser`), on the sigh's strip: climbs into conductor
		// drop returns (4 bars for long drops, 2 bars for 2-bar drops) and
		// crashes on the return downbeat; with the conductor off, or on long
		// stretches with no nearby drop, falls back to 16-bar phrase boundaries
		// without ever building straight into a drop.
		// With breakdowns or the pitched riser on (`x_breakdown`,
		// `x_pitch_riser`), or in a build asked for by hand, risers lead
		// only into the drops that have a build (the conductor's `buildAt`):
		// one sweep from the start of the build to the breath, the noise by
		// as much as `x_riser` says and the climbing tone by `x_pitch_riser`,
		// which starts on the riddim's root (220 to 440 Hz) and goes up one
		// octave over a four-bar build and two over an eight-bar one.
		if(riserNew) {
			if((bi[\riserStart] > 0) and: { inLock.not } and: { (xRiser > 0) or: { bi[\xp] > 0 } }) {
				var hz = (riddim[\root] + 36).midicps;
				while { hz < 220 } { hz = hz * 2 };
				while { hz >= 440 } { hz = hz / 2 };
				note.(\sweep, t, [\dur, ((bi[\riserStart] * 16) - bi[\gapSteps]).max(8) * stepDur, \amp, trim, \fall, 0, \lo, 500, \hi, 9000,
					\noiseMix, if(xRiser > 0) { (0.4 + (0.6 * xRiser)) * if(bi[\small] ? false) { 0.6 } { 1 } } { 0 }, \pitchMix, if(bi[\xp] > 0) { 0.4 + (0.6 * bi[\xp]) } { 0 },
					\rootHz, hz, \octaves, if(bi[\riserStart] >= 8) { 2 } { 1 }]);
			};
		} {
		if((xRiser > 0) and: { step == 0 } and: { inLock.not }) {
			var lvR = (0.4 + (0.6 * xRiser)) * trim, b16 = bar % 16;
			if(dInfo[\auto]) {
				if(dInfo[\retIn4] and: { (bar + 4) <= lifeEnd }) {
					note.(\sweep, t, [\dur, 64 * stepDur, \amp, lvR, \fall, 0, \lo, 500, \hi, 9000]);
				} {
					if(dInfo[\retIn2] and: { (bar + 2) <= lifeEnd }) {
						note.(\sweep, t, [\dur, 32 * stepDur, \amp, lvR * 0.75, \fall, 0, \lo, 700, \hi, 7500]);
					} {
						if((b16 == 12) and: { dInfo[\nearDrop].not } and: { (bar + 4) <= lifeEnd } and: { hash.(seed, bar div: 16, 263) < xRiser }) {
							note.(\sweep, t, [\dur, 64 * stepDur, \amp, lvR * 0.85, \fall, 0, \lo, 500, \hi, 9000]);
						};
					};
				};
				// (Not under the crash of a drop impact, below.)
				if(dInfo[\retNow] and: { bar > 0 } and: { (bi[\dropNow] and: { bi[\xi] > 0 }).not }) {
					note.(\sweep, t, [\dur, 16 * stepDur, \amp, lvR * 0.85, \fall, 1, \lo, 600, \hi, 10000]);
				};
			} {
				if((b16 == 12) and: { (bar + 4) <= lifeEnd }) {
					note.(\sweep, t, [\dur, 64 * stepDur, \amp, lvR, \fall, 0, \lo, 500, \hi, 9000]);
				};
				if((b16 == 6) and: { hash.(seed, bar div: 16, 263) < xRiser }) {
					note.(\sweep, t, [\dur, 32 * stepDur, \amp, lvR * 0.7, \fall, 0, \lo, 700, \hi, 7000]);
				};
				if((b16 == 0) and: { bar > 0 }) {
					note.(\sweep, t, [\dur, 16 * stepDur, \amp, lvR * 0.8, \fall, 1, \lo, 600, \hi, 10000]);
				};
			};
		};
		};
		// The crash on a drop. Drop impact (`x_drop_impact`): a downward
		// sweep with a splash of cymbal on its front, a bar long, or a bar
		// and a half over half the dial. Without it, where risers lead into
		// builds, the riser's own crash as it was.
		// (The dub hand, `x_dub_build`, takes the crash down, to nothing at
		// full: the kick and the bass are the drop.)
		if(bi[\dropNow] and: { inLock.not } and: { bar > 0 }) {
			if(bi[\xi] > 0) {
				if((bi[\xd] ? 0) < 1) {
					// (The crash's bell, `x_crash_bell`: the share of drops
					// whose crash has the cymbal's ringing tones under its
					// noise. Eli, 2027-01-01: "the bell sound at the peak
					// of drops in eg house genres is too common". All of
					// them at 1, as it was.)
					var xBell = get.(\x_crash_bell) ? 1;
					var bellOn = (xBell >= 1) or: { ((hash.(seed, bar, 977) * 29.3) % 1) < xBell };
					note.(\sweep, t, [\dur, (if(bi[\xi] > 0.5) { 24 } { 16 }) * stepDur, \amp, (0.55 + (0.45 * bi[\xi])) * (1 - (bi[\xd] ? 0)) * trim * if(bi[\small] ? false) { 0.5 } { 1 },
						\fall, 1, \lo, 500, \hi, 11000, \impact, bi[\xi]] ++ if(bellOn) { [] } { [\bell, 0] });
				};
			} {
				if(riserNew and: { xRiser > 0 }) {
					note.(\sweep, t, [\dur, 16 * stepDur, \amp, (0.4 + (0.6 * xRiser)) * trim * 0.85, \fall, 1, \lo, 600, \hi, 10000]);
				};
			};
		};
		// Vocal chops (`x_vox`), on the melodica's strip: a figure of two
		// bars, one of four, another every sixteen bars with its notes and
		// vowels moved round, kept in vocal register (200 to 400 Hz) so
		// fundamentals sit below every vowel's F1, and silent when chords are
		// dropped by the conductor.
		if((xVox > 0) and: { inLock.not } and: { ctx[\mutedAt].(\stab, n).not } and: { hash.(seed, bar div: 4, 271) < (0.25 + (0.6 * xVox) + peakVox) }) {
			var hv = hash.(seed, bar div: 16, 269), rel = ((bar % 2) * 16) + step;
			var penta = pentaOf.(riddim[\mode]);
			voxPats[(hv * 4).floor.asInteger.min(3)].do { |e, i|
				if(e[0] == rel) {
					var h2 = (hv * 61.7) % 1;
					var fVox = (riddim[\root] + 24 + penta[(e[2] + (h2 * 5).floor.asInteger) % 5]).midicps;
					while { fVox < 200 } { fVox = fVox * 2 };
					note.(\vox, t, [\freq, fVox,
						\dur, e[1] * stepDur, \amp, (0.5 + (0.5 * xVox)) * trim, \vowel, (e[3] + (h2 * 3).floor.asInteger) % 3,
						\pan, if(i.odd) { 0.3 } { -0.3 }, \scoop, 0.2 + (((hv * 31.3) % 1) * 0.6)] ++ tone);
				};
			};
		};
		// The one sound in the breath before a drop (`x_drop_gap`; the
		// conductor's `buildAt` says which, and leaves its strip open): a
		// vocal chop on the root (two of them, a vowel apart, in a breath of
		// two beats), a clap, the tonic chord with its filter open, or a
		// spoken line or a recording. It falls on the breath's first step.
		if(hush and: { bi[\cueKind] > 0 }) {
			var gs = bi[\gapStep], hb = bi[\hb];
			hush = false;
			switch(bi[\cueKind],
				1, {
					if((gs == 0) or: { (gs == 2) and: { bi[\gapSteps] >= 8 } }) {
						var fVox = (riddim[\root] + 24).midicps;
						while { fVox < 200 } { fVox = fVox * 2 };
						note.(\vox, t, [\freq, fVox, \dur, 1.5 * stepDur, \amp, (0.6 + (0.4 * xVox)) * trim,
							\vowel, ((((hb * 29.3) % 1) * 3).floor.asInteger.min(2) + (gs div: 2)) % 3, \pan, 0, \scoop, 0.3] ++ tone);
					};
				},
				2, { if(gs == 0) { note.(\clap, td, [\amp, trim, \decay, 0.15] ++ tone ++ clapKit) } },
				3, {
					if(gs == 0) {
						var fr = chordHz.(riddim[\chords][0], 55, 4);
						if((xPiano < 1) and: { xSuper < 1 }) {
							note.(\stab, t, [\amp, back * (1 - xPiano) * superOut, \decay, 2 * stepDur * 1.2, \freqs, fr, \cutoff, 2800] ++ chordTone ++ fmArgs);
						};
						superStab.(t, 1, 2 * stepDur * 1.2, fr, 2800);
						if(xPiano > 0) {
							note.(\piano, t, [\amp, trim * xPiano, \decay, (2 * stepDur * 1.6) + 0.12, \freqs, fr, \bright, 0.9] ++ tone);
						};
					};
				},
				// (The voice stops at the drop: the downbeat is the band's.)
				4, {
					if((gs == 0) and: { tracing.not }) {
						var most = (bi[\gapSteps] * stepDur) - 0.03;
						if(((get.(\x_mc) ? 0) > 0.3) and: { ctx[\clipCount].(\news) > 0 }) {
							ctx[\newsPlay].((hb * 71.3) % 1, chordHz.(chord, 55, 4), t, (hb * 43.1) % 1, most);
						} { ctx[\micPlay].((hb * 71.3) % 1, (hb * 43.1) % 1, t, most) };
					};
				}
			);
			hush = true;
		};
		// The visitors: whoever the conductor's script has let in at this
		// step, and whoever a hand has asked for.
		manual = manual.reject { |m| n >= m[\to] };
		if(inLock.not) {
			// (Not this track's own where the next one's is teased,
			// `x_mix_tease`: the strip is let through for that one.)
			var teased = (ctx[\teaseAt] !? { |f| f.(n) }) !? { |tz| tz[0][\voice] };
			((ctx[\revealsAt] !? { |f| f.(n) } ? []) ++ manual).do { |vz|
				if((n >= vz[\from]) and: { n < vz[\to] } and: { (beatless and: { vz[\voice] == \perc }).not } and: { vz[\voice] != teased }) { visit.(vz, n, t, riddim, chord, trim, tone) };
			};
		};
	};

	tick = {
		var now = wallNow.(), horizon, stepTime, behind = 0, warpWas = warp, moved = false;
		if(running) {
			var pick = ctx[\schedule].(now);
			// (Or the same riddim written again, after a character dial moved.)
			var fresh = (pick[\riddim][\seed] != riddim[\seed]) or: { pick[\start] != riddimStart };
			// (Time: the map from a step to its time as the dials have it
			// now, before any step's time is worked out. A preset loaded
			// with the lift up changed the map between one step of a tick
			// and the next: the first was sent by the old map and the rest
			// by the new, all at once and late, and a move of the
			// conductor's landed after the one that should have followed.)
			warp = warpFor.(riddim, riddimStart);
			if(fresh) {
				// A new riddim, which begins in the quiet of the airlock:
				// the moment to set this clock by the wall clock again.
				// (Not where the last track was mixed into this one, `x_mix`:
				// there is no airlock, and setting the clock moves the grid
				// by however late this tick is, which under a kick that has
				// not stopped is a stumble. The set's wash sets it.)
				if(pick[\riddim][\mixIn].isNil) {
					wall0 = Date.getDate.rawSeconds;
					logical0 = Main.elapsedTime;
				};
				now = wallNow.();
				pick = ctx[\schedule].(now);
				// Steps of the riddim that is going are already on their way,
				// up to the lookahead: the conductor's moves among them must
				// not land after the new riddim's first.
				hooks.do { |h| h.(riddim, \jump, 0) };
				// The station moves the dials here, between riddims.
				// And the riddim's lean goes on (desk.scd, "between tracks").
				ctx[\riddimDials] !? { |f| f.(pick, true, true) };
				setRiddim.(pick[\riddim], pick[\start]);
				// (From the first sixteenth, where this tick is no later
				// for it than a step may be: a riddim is only seen to have
				// begun on the first tick after its start, and counted
				// from "now" its first step, the kick and the bass on the
				// one, was never played.)
				nextStep = stepAt.(now - late - riddimStart).ceil.asInteger.max(0);
			} {
				// The same riddim written again in place: the steps already
				// sent stay sent, or they would sound twice.
				if((pick[\riddim][\feel] != riddim[\feel]) or: { pick[\riddim][\mixIn] != riddim[\mixIn] } or: { pick[\riddim][\mixOut] != riddim[\mixOut] } or: { pick[\riddim][\bars] != riddim[\bars] }) { setRiddim.(pick[\riddim], pick[\start]) };
				// The map has moved under the riddim in play (a dial of
				// time by hand, or with the lift up a dial that moves the
				// main drop): the conductor's moves on their way were
				// timed by the old one, and landing after the next step's
				// they left a throw open or a strip cut. Dropped; the next
				// step sets the desk.
				if(warp !== warpWas) { moved = true; hooks.do { |h| h.(riddim, \remap, 0) } };
			};
			horizon = now + lookahead;
			stepTime = riddimStart + timeOf.(nextStep);
			// This tick is late (the language was busy, the machine asleep,
			// or the clock was moved on): steps whose moment has passed are
			// left out, and the band comes in on the next sixteenth that
			// can still sound on time. Sent late they would all sound at
			// once. The conductor sets the desk for the step it lands on.
			// (How late is measured against the real clock: a tick that
			// had to deal a day has itself held everything up, and the
			// ticks queued behind it run with their own clock still in
			// the past.)
			behind = (Main.elapsedTime - thisThread.seconds).max(0);
			if(stepTime < (now + behind - late)) {
				nextStep = stepAt.(now + behind - late - riddimStart).ceil.asInteger.max(0);
				stepTime = riddimStart + timeOf.(nextStep);
			} {
				// The clock has gone back within the riddim: play from
				// there, and the conductor's moves already on their way are
				// dropped.
				// (Not the steps just skipped over: those put the next
				// one further ahead than the lookahead, by as much as
				// the language is behind.)
				// (Nor a map that has put the next step later: the steps
				// before it are sent, and the band waits for it.)
				if(moved.not and: { stepTime > (horizon + behind + (baseDur * 2)) }) {
					hooks.do { |h| h.(riddim, \jump, 0) };
					nextStep = stepAt.(now - riddimStart).ceil.asInteger.max(0);
					stepTime = riddimStart + timeOf.(nextStep);
				};
			};
			while { stepTime < horizon } {
				playStep.(nextStep, stepTime - now + latency);
				nextStep = nextStep + 1;
				stepTime = riddimStart + timeOf.(nextStep);
			};
			// (The visualizer hears of a new riddim at once.)
			if(fresh) { vizClock.() };
		};
	};

	sendBand = {
		var bar = 0, r;
		if(running.not) {
			// Stopped: still show what the broadcast has reached.
			var pick = ctx[\schedule].(wallNow.());
			riddim = pick[\riddim];
			riddimStart = pick[\start];
			baseDur = 60 / riddim[\bpm] / 4; stepDur = baseDur; warp = warpFor.(riddim, riddimStart);
			// (The key shown is read from the conductor's script: this
			// riddim's, not the last one played.)
			ctx[\condEnsure] !? { |f| f.(riddim, riddimStart) };
		};
		r = riddim;
		if(r.notNil) {
			bar = barNow.();
			// The riddim's record follows the riddim, stopped or playing,
			// and the plan's block.
			if(sentKey != [r[\seed], r[\feel], r[\bars], bar.max(0) div: 8]) { sendRiddim.() };
			panelAddr.sendMsg('/sd/band', if(running) { 1 } { 0 }, bar, r[\bars], r[\bpm].asFloat,
				noteNames[(r[\root] + keyAtBar.(r, bar.max(0))) % 12] ++ if(r[\mode] == \phrygian) { " phrygian" } { if(isMajor.(r[\mode])) { " major" } { " minor" } }, r[\skeleton].asString,
				r[\name].asString ++ if(r[\plan].notNil) { ", " ++ blockAt.(r, bar.max(0))[\label] } { "" },
				r[\seed].asInteger.asString,
				if(ctx[\clock].held) { 1 } { 0 }, offset.asFloat);
			vizClock.();
		};
	};

	start = {
		var pick;
		if(running.not) {
			wall0 = Date.getDate.rawSeconds;
			logical0 = Main.elapsedTime;
			pick = ctx[\schedule].(wallNow.());
			ctx[\riddimDials] !? { |f| f.(pick, true, true) };
			setRiddim.(pick[\riddim], pick[\start], true);
			nextStep = stepAt.(wallNow.() - riddimStart).ceil.asInteger.max(0);
			running = true;
			hooks.do { |h| h.(riddim, nil, 0) };
		};
		sendBand.();
	};

	stop = {
		running = false;
		// (The conductor gives back what it borrowed first, and then every
		// leaning dial goes back where the hand left it. The other way
		// round, a dial that both leaned and was borrowed, the chopped
		// space in a plot twist's second act, was given back to the
		// track's own place after the lean had let go of it, and that
		// place was the hand's from then on.)
		hooks.do { |h| h.(riddim, \stop, 0) };
		ctx[\leanClear] !? { |f| f.value };
		// What only the steps set goes back to rest: the returns' gate
		// (Stop on a closed sixteenth of the space chopper left the echo
		// and the chamber 16 dB down, and the recordings and the room
		// tone through them, until the next Start), the desk's width and
		// the vocoder's hold.
		ctx[\spaceChop] !? { |f| f.(1) };
		ctx[\stereoWidth] !? { |f| f.(1) };
		ctx[\vocodeHold] !? { |f| f.(false) };
		sendBand.();
	};

	(
		running: { running },
		riddim: { riddim },
		now: { wallNow.() },
		// Where in the riddim the clock is, in bars and parts of one (for
		// the dials that move inside a track: desk.scd, "wander").
		barPos: { stepAt.(wallNow.() - riddimStart) / 16 },
		// When the riddim in play began, as the sequencer has it.
		riddimStart: { riddimStart },
		stepDur: { stepDur },
		// A sixteenth of the echo's at step n: the riddim's, or under the
		// tempo lift this part of the track's (the slowing is not in it).
		// (Through a glide into the next track, `x_mix`, the bar's.)
		echoDur: { |self, n| if(warp.isNil) { baseDur } {
			if(warp[5].notNil and: { n >= warp[5] }) { var b = (n div: 16) * 16; timeOf.(b + 1) - timeOf.(b) } {
				if(warp[2].notNil and: { n < warp[2] }) { warp[3] } { warp[4] } } } },
		// The next step to be played, for what is asked for "at the next bar line".
		nextStep: { nextStep },
		// A hook is called for every step as hook.(riddim, n, when), with
		// n nil when the band starts, \stop when it stops, and \jump when
		// another riddim takes over (a new one, or the clock was moved).
		addHook: { |self, func| hooks.add(func) },
		setOffset: { |self, seconds| offset = seconds },

		begin: {
			var pick;
			wall0 = Date.getDate.rawSeconds;
			logical0 = Main.elapsedTime;
			// Headroom for the whole band, so the limiter is not always working.
			ctx[\deskAdd].(\band_trim, -24, 0, -8, { });
			// The second batch of experiments: see playStep.
			[\x_voicing, \x_ghosts, \x_octave, \x_tail].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// The third batch: the kick by version (see kickFor).
			ctx[\deskAdd].(\x_kick_ver, 0, 1, 0, { });
			// Classic basslines: how much of a line's written slides is played.
			ctx[\deskAdd].(\x_line_slide, 0, 1, 1, { });
			// The contemporary batch's: see playStep.
			[\x_chord_fm, \x_micro, \x_fold, \x_stutter, \x_ext9, \x_b2_bass, \x_drive_hat, \x_seq, \x_squelch, \x_triplets, \x_pocket].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// House: see playStep.
			[\x_shuffle, \x_kick_punch, \x_clap, \x_shaker, \x_congas, \x_house_chords, \x_riff_busy, \x_piano, \x_bass_layer,
				\x_bass_kind, \x_riser, \x_vox].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// Now and then: see playStep. Off at 0.
			[\x_some_clap, \x_some_shaker, \x_some_clave].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// Lighter clap: see playStep. Off at 0.
			ctx[\deskAdd].(\x_clap_ease, 0, 1, 0, { });
			// Builds and drops: see playStep. (The other three are the
			// conductor's.)
			[\x_snare_build, \x_pitch_riser, \x_drop_impact].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// The crash's bell: see playStep. Every drop at 1.
			ctx[\deskAdd].(\x_crash_bell, 0, 1, 1, { });
			// The break: see playStep.
			[\x_break, \x_break_double, \x_break_kind, \x_break_chop, \x_break_swing, \x_break_grit, \x_break_squash].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			ctx[\deskAdd].(\x_break_pitch, -12, 12, 0, { });
			ctx[\deskAdd].(\x_reese_move, 0, 1, 0, { });
			ctx[\deskAdd].(\x_bass_dirt, 0, 1, 0, { });
			// The pad and the rave stabs: see playStep.
			ctx[\deskAdd].(\x_pad, 0, 1, 0, { });
			ctx[\deskAdd].(\x_rave, 0, 1, 0, { });
			// The supersaw and the arpeggiator: see playStep.
			[\x_super, \x_arp, \x_arp_rate, \x_arp_shape, \x_arp_span].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// Machine drums, machine percussion and the second set of
			// breaks: see playStep. (The gated room's dial is the desk's.)
			[\x_kit, \x_machine_perc, \x_break_set].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			ctx[\deskAdd].(\x_break_clap, 0, 1, 1, { });
			ctx[\deskAdd].(\x_clap_machine, 0, 1, 0, { });
			ctx[\deskAdd].(\x_break_clap_snare, 0, 1, 0, { });
			[\x_clap_quiet, \x_clap_wander].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// The 808 and the second kind of bass layer: see playStep.
			[\x_808, \x_bass_alt].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// More bass: the wobble's figure and its FM answer, and the
			// square articulated: see playStep.
			[\x_wobble, \x_wobble_fm, \x_square_art].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// Beatless, slowing into the wash and the tempo lift: see
			// `beatlessAt` and `warpFor`.
			[\x_beatless, \x_rit, \x_lift].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// "Hook and answer now": the melodica and the horn together, the
			// horn answering the hook the melodica plays. Not saved.
			ctx[\deskAdd].(\visit_horn, 0, 1, 0, { |x|
				if((x > 0.5) and: { running }) {
					var from = ((nextStep + 1) / 16).ceil.asInteger * 16, a = 1.0.rand;
					// (`manual` is an array once the sequencer has been through
					// it, and an array that is full adds into a copy.)
					[\melodica, \horn].do { |v| manual = manual.add((voice: v, from: from, to: from + 64, a: a)) };
				};
			}, false);
			// "Play one now", from the Lab: a visitor comes in at the next
			// bar line, for four bars (the siren for one, the drone for
			// eight). Not saved.
			[\melodica, \perc, \sigh, \siren, \drone].do { |v|
				ctx[\deskAdd].(("visit_" ++ v).asSymbol, 0, 1, 0, { |x|
					if((x > 0.5) and: { running }) {
						var from = ((nextStep + 1) / 16).ceil.asInteger * 16;
						manual = manual.add((voice: v, from: from, to: from + ((siren: 16, drone: 128)[v] ? 64), a: 1.0.rand));
					};
				}, false);
			};
			// For the desk, after a preset is loaded: the tempo dial back
			// on the riddim in play (the spoken lines' pulse and a
			// recording's stutter go by it).
			// (The clock deals a new day behind the band while it plays.)
			ctx[\seqRunning] = { running };
			ctx[\bandTempo] = { if(running and: { riddim.notNil }) { ctx[\deskSet].(\tape_bpm, riddim[\bpm]) } };
			pick = ctx[\schedule].(wallNow.());
			riddim = pick[\riddim];
			riddimStart = pick[\start];
			baseDur = 60 / riddim[\bpm] / 4; stepDur = baseDur; warp = warpFor.(riddim, riddimStart);

			// /sd/band play | stop | skip | hold | unhold | broadcast
			ctx[\onDesk].('/sd/band', { |msg|
				var clock = ctx[\clock];
				switch(msg[1].asSymbol,
					\play, { start.() },
					\stop, { stop.() },
					// Skip: move this engine's clock to the next riddim.
					\skip, { clock.hold(wallNow.(), false); offset = offset + (clock.endOf(wallNow.()) - wallNow.()) + 0.2 },
					\hold, { clock.hold(wallNow.(), true) },
					\unhold, { clock.hold(wallNow.(), false) },
					// Back to the broadcast as everyone would hear it.
					\broadcast, { clock.hold(wallNow.(), false); offset = 0 }
				);
				sendBand.();
			});
			// /sd/show start | stop: the whole machine from one button. Start
			// is the band with the conductor on. Stop is everything that
			// makes sound.
			ctx[\onDesk].('/sd/show', { |msg|
				switch(msg[1].asSymbol,
					\start, { ctx[\deskSet].(\cond_auto, 1); start.() },
					\stop, {
						stop.();
						ctx[\tapeStop].value;
						ctx[\deskSet].(\room_on, 0);
						// A cloud left frozen would never die away.
						ctx[\deskSet].(\cloud_freeze_now, 0);
					}
				);
				sendBand.();
			});
			if(ctx[\speakersLinked].not) {
				// /sd/dev/clock seconds: shift the clock, to visit another moment.
				ctx[\onDesk].('/sd/dev/clock', { |msg| offset = msg[1].asFloat });
				// /sd/dev/catalog n: the catalog of classic basslines (riddim.scd).
				// 0 none, 1 the file's, 2 the tests' own.
				ctx[\onDesk].('/sd/dev/catalog', { |msg| ctx[\catalogSet].((msg[1] ? 1).asInteger) });
				// /sd/dev/day: post today's riddims. /sd/dev/gen n: make n
				// riddims and post the lowest bass note of any of them.
				ctx[\onDesk].('/sd/dev/day', {
					var list = ctx[\clock].dayList(wallNow.());
					"DAY % riddims".format(list.size).postln;
					list.do { |e, i|
						var r = e[\riddim];
						"DAY % +%min % bpm % bars % seed %".format(i, ((e[\start] - list[0][\start]) / 60).round(0.1),
							r[\bpm], r[\bars], r[\name], r[\seed].asInteger).postln;
					};
				});
				ctx[\onDesk].('/sd/dev/gen', { |msg|
					var lowHz = 1000, hiHz = 0, n = msg[1].asInteger, skel = IdentityDictionary.new;
					n.do { |i|
						var r = ctx[\riddims][\make].(nil, ctx[\seedMix].(i, 777));
						skel[r[\skeleton]] = (skel[r[\skeleton]] ? 0) + 1;
						// Every phrase the plan may play, and the first sketch.
						((r[\bassPhrases] ? []) ++ [r[\patterns][\bass]]).do { |ph| ph.do { |bar| bar.do { |e|
							var hz = (r[\root] + e[1]).midicps;
							lowHz = lowHz.min(hz); hiHz = hiHz.max(hz);
						} } };
					};
					"GEN % riddims, bass from % to % Hz, %".format(n, lowHz.round(0.1), hiHz.round(0.1), skel).postln;
				});
				// /sd/dev/plan: post the playing riddim's plan, block by block.
				ctx[\onDesk].('/sd/dev/plan', {
					var r = ctx[\schedule].(wallNow.())[\riddim];
					(r[\plan] ? []).do { |b, k|
						"PLAN % % dyn % lean % off % | %".format(k, b[\label], b[\dyn], b[\lean], b[\off],
							r[\bassPhrases][b[\bass]].collect { |bar|
								bar.collect { |e| "%:%".format(e[0], e[1]) }.join(" ") }.join(" / ")).postln;
					};
				});
				// /sd/dev/persona: post how much of the bass its leading
				// personality has, over the playing riddim, at the dial's
				// present setting.
				ctx[\onDesk].('/sd/dev/persona', {
					var r = ctx[\schedule].(wallNow.())[\riddim], n = (r[\bars] div: 4).max(1);
					var tops = n.collect { |i| personWeights.(r, i * 4, -1).maxItem };
					"PERSONA x_persona % leader's share: mean % least % most %, above 0.8 for % of the riddim".format(
						ctx[\deskGet].(\x_persona).round(0.01), tops.mean.round(0.01), tops.minItem.round(0.01),
						tops.maxItem.round(0.01), (tops.count { |x| x > 0.8 } / n).round(0.01)).postln;
				});
				// /sd/dev/perf bar bars: post every note the band would play
				// over those bars of the riddim at the clock's moment, as
				// played (swing, lag, hands, returns), and send none of it:
				// "PERF time voice name value ...", the time in seconds from
				// the first of those bars. The band must be stopped. Two
				// engines that post the same lines play the same notes.
				ctx[\onDesk].('/sd/dev/perf', { |msg|
					if(running.not) {
						var pick = ctx[\schedule].(wallNow.(), true), from = msg[1].asInteger * 16, to = from + (msg[2].asInteger * 16);
						var keep = band[\note], lines = List.new;
						// (Between tracks: this riddim's lean, as when it starts.)
						ctx[\riddimDials] !? { |f| f.(pick, true, false) };
						riddim = pick[\riddim];
						riddimStart = pick[\start];
						baseDur = 60 / riddim[\bpm] / 4; stepDur = baseDur; warp = warpFor.(riddim, riddimStart);
						lastBass = nil; lastMid = nil; slideNext = false; bassQuiet = 0; bassArmed = true;
						band[\note] = { |self, voice, when, args|
							var a = args.clump(2).collect { |kv| kv[0].asString ++ " " ++ kv[1].asArray.collect { |x| x.asFloat.round(0.00001) }.join("/") };
							lines.add("PERF % % %".format(when.round(0.00001), voice, a.join(" ")));
						};
						tracing = true;
						protect {
							(from..(to - 1)).do { |n| playStep.(n, if(warp.isNil) { (n - from) * baseDur } { timeOf.(n) - timeOf.(from) }) };
						} {
							tracing = false;
							band[\note] = keep;
							ctx[\leanClear] !? { |f| f.value };
						};
						"PERF riddim seed % bars %-%".format(riddim[\seed].asInteger, msg[1].asInteger, msg[1].asInteger + msg[2].asInteger).postln;
						lines.do(_.postln);
						"PERF end".postln;
					};
				});
				// /sd/dev/goto bar: shift the clock so that the riddim is at this bar.
				ctx[\onDesk].('/sd/dev/goto', { |msg|
					var pk = ctx[\schedule].(wallNow.() - offset), pos = (wallNow.() - offset) - pk[\start];
					offset = (msg[1].asFloat * 240 / pk[\riddim][\bpm]) - pos;
					// (The conductor's moves on their way were for the old place.)
					if(running and: { riddim.notNil }) { hooks.do { |h| h.(riddim, \remap, 0) } };
				});
			};
			// The visualizer (VISUALIZER_SPEC.md, section 11). Two things.
			//   The clock, `/sd/viz/clock session revision playing seconds`,
			// goes to the panel wherever the band is reported. The session
			// is a number for this run of the engine, made of the time of
			// day and never of a random generator (the language's is the
			// visitors'). The seconds are into the riddim as heard: the
			// real clock's now, less the riddim's start, less the `latency`
			// every note is sent ahead by. Never the time of day: that does
			// not fit the number an OSC message carries.
			//   The revision goes up when a score would say something else:
			// another riddim or start, a riddim written again, the script
			// made again, a build asked for by hand taken or forgotten, the
			// map of time made again, or a dial that moves a build. That is
			// a comparison of small lists here and nothing more.
			//   The score is made only when asked for (`/sd/viz/get`), and
			// sent in parts of 3000 characters at most: `/sd/viz/start
			// session revision parts`, `/sd/viz/part session revision index
			// text`, `/sd/viz/end session revision`. It is written field by
			// field from a list: numbers, true and false, and the engine's
			// own words for a mode, a skeleton, a gesture's type and a
			// strip. With nothing asking, nothing of it is run.
			{
				var sess = ((((Date.getDate.rawSeconds * 1000).floor * 997) + (Main.elapsedTime * 1000000).floor) % 2147483646).asInteger + 1;
				var rev = 0, lastKey = nil, lastWarp = nil;
				var num, word, flag, list, bars, score, sendScore, drumsAt, drums;
				vizClock = {
					if(riddim.notNil) {
						var key = [riddim[\seed], riddim[\feel], riddim[\bars], riddimStart, ctx[\vizCondKey] !? { |f| f.value }];
						if((key != lastKey) or: { warp !== lastWarp }) { lastKey = key; lastWarp = warp; rev = rev + 1 };
						panelAddr.sendMsg('/sd/viz/clock', sess, rev, if(running) { 1 } { 0 },
							((wall0 + (Main.elapsedTime - logical0) + offset) - riddimStart - latency).asFloat);
					};
				};
				// A number: a whole one as it is, another to `places` places
				// with no noughts after it, and never in powers of ten.
				num = { |x, places = 3|
					if(x.isNumber.not) { "null" } {
						if(x.isInteger) { x.asString } {
							if(x.isNaN or: { x.abs == inf }) { "null" } {
								// (Halves go up, as the browser engine's do: the
								// same sum on the same number.)
								var scale = 10 ** places, y = ((x * scale) + 0.5).floor, a = y.abs, whole = (a / scale).floor;
								var digits = (a - (whole * scale)).asInteger.asString.padLeft(places, "0");
								while { digits.notEmpty and: { digits.last == $0 } } { digits = digits.drop(-1) };
								(if(y < 0) { "-" } { "" }) ++ (if(whole < 2147483647) { whole.asInteger.asString } { whole.asString.split($.)[0] })
									++ if(digits.isEmpty) { "" } { "." ++ digits };
							};
						};
					};
				};
				// One of the engine's own words: its letters and nothing else.
				word = { |x| "\"" ++ x.asString.select { |c| c.isAlpha and: { c.ascii < 128 } } ++ "\"" };
				flag = { |x| if(x == true) { "true" } { "false" } };
				list = { |xs, f| "[" ++ (xs ? []).asArray.collect { |x| f.(x) }.join(",") ++ "]" };
				// A pattern: bars of events, each its first `n` numbers.
				bars = { |pat, n| list.(pat, { |bar| list.(bar, { |e| list.(e.asArray.keep(n), { |x| num.(x) }) }) }) };
				// The drums of a bar as `playStep` plays them, for the score's
				// `drums`: [the kick, the snare, the hats], each a list of
				// [step of the bar, level, and for the snare its tone, for a
				// hat its length]. It is the step's own arithmetic on the
				// dials as they stand, read and never played: this third's
				// kick (`kickFor`), the break in place of the written drums
				// (`breakBar`, with the boom bap's kick on the bass's notes),
				// no drums in a beatless line or the airlock, and the hits a
				// half-time peak keeps.
				//   Not in it, and the score says of them what it said
				// before: what the plan has out of a block, a build's cut and
				// its roll, the conductor's mutes. And these, which are small
				// or another voice's: the ghost notes, the pocket's pickup
				// and breath, the rolls into the echo, the driving hats, the
				// hats of a triplet bar, an 808 that has a kick's place, the
				// break's swing, its toms and its crash, and the boom bap's
				// kick under a bass that is on the echo's rhythm.
				//   (`drums_at` in the browser engine's `seq.rs` is the same.)
				drumsAt = { |r, bar|
					var get = ctx[\deskGet], p = r[\patterns] ? (), out = [List.new, List.new, List.new];
					if((bar < (r[\bars] - (r[\airlock] ? 0))) and: { ctx[\beatlessAt].(r, bar).not }) {
						var story = (ctx[\storyAt] !? { |f| f.(r, bar) }) ? noStory;
						var xBreak = get.(\x_break) ? 0, half = ((get.(\x_half_drop) ? 0) > 0) and: { story[\half] ? false };
						if(xBreak <= 0) {
							var kp = p[\kick];
							var keep = { |pat, e, odd|
								half.not or: {
									var evs = at.(pat, bar).select { |x| (odd == 0) or: { x[1] >= 0.75 } };
									(((bar * evs.size) + evs.count { |x| x[0] < e[0] }) % 2) == odd;
								};
							};
							if(kp.notNil) { kickFor.(r, bar) !? { |kv| kp = kv } };
							at.(kp, bar).do { |e| if(keep.(kp, e, 0)) { out[0].add([e[0], e[1], 0]) } };
							at.(p[\snare], bar).do { |e| if((e[1] < 0.75) or: { keep.(p[\snare], e, 1) }) { out[1].add([e[0], e[1], e[2] ? 0]) } };
							at.(p[\hat], bar).do { |e| out[2].add([e[0], e[1], e[2] ? 0]) };
						} {
							var double = ((get.(\x_break_double) ? 0) > 0.5) != half, seed = r[\seed] ? 0;
							var kind = nextBreak.(breakKind.(seed, get.(\x_break_kind) ? 0), story[\sw].notNil);
							var xSquash = get.(\x_break_squash) ? 0, squash = 1 - (0.7 * xSquash), xBclap = get.(\x_break_clap) ? 1;
							var cycle = if(double) { bar } { bar div: 2 }, b0 = if(double) { 0 } { (bar % 2) * 16 }, span = if(double) { 2 } { 1 };
							var blk = blockAt.(r, bar), bassPat = p[\bass], bassOn, takenAt, lockKick;
							if(blk.notNil) { bassPat = r[\bassPhrases][blk[\bass]] };
							if(story[\sw].notNil) { bassPat = r[\switches][story[\sw]] };
							bassOn = { |st| at.(bassPat, bar).any { |e| e[0] == st } };
							takenAt = { |st|
								var s0 = b0 + (st * span);
								breaks[6].any { |e| (e[0] >= s0) and: { e[0] < (s0 + span) } and: { (e[1] == 1) or: { (e[1] == 0) and: { e[2] >= 1 } } } };
							};
							lockKick = (kind == 6) and: { at.(bassPat, bar).any { |e| takenAt.(e[0]).not } };
							breakBar.(seed, cycle, kind, xBreak, get.(\x_break_chop) ? 0, breakMode.(r, bar, double)).do { |h|
								if((h[0] >= b0) and: { h[0] < (b0 + (16 * span)) }) {
									var st = (h[0] - b0) / span, v = h[1].asInteger, lv = if(v >= 1) { h[2] ** squash } { h[2] };
									case
									{ v == 0 } { if((lockKick and: { h[3] < 1 }).not) { out[0].add([st, lv, 0]) } }
									{ v == 1 } { out[1].add([st, lv, 0.85]) }
									{ v == 2 } { out[1].add([st, lv, 0.2 + (0.3 * xSquash)]) }
									{ v <= 5 } { out[2].add([st, lv, [0.03, 0.4, 0.16][v - 3]]) }
									{ v == 7 } { if(xBclap > 0) { out[1].add([st, lv * xBclap, 0.85]) } };
								};
							};
							if(lockKick and: { xBreak >= 0.2 }) {
								16.do { |st| if(bassOn.(st) and: { bassOn.(st - 1).not } and: { takenAt.(st).not }) { out[0].add([st, 0.85, 0]) } };
							};
						};
					};
					// (One order: by the step, then the level, then the third
					// number.)
					out.collect { |v| v.asArray.sort { |a, b|
						if(a[0] != b[0]) { a[0] < b[0] } { if(a[1] != b[1]) { a[1] < b[1] } { a[2] <= b[2] } } } };
				};
				// Every bar's place in a list of the bars that differ, in the
				// order they first come.
				drums = { |r|
					var kinds = List.new, where = List.new;
					r[\bars].do { |b|
						var d = drumsAt.(r, b);
						var text = "[" ++ list.(d[0], { |e| list.(e.keep(2), { |x| num.(x) }) }) ++ "," ++ list.(d[1], { |e| list.(e, { |x| num.(x) }) })
							++ "," ++ list.(d[2], { |e| list.(e, { |x| num.(x) }) }) ++ "]";
						var i = kinds.indexOfEqual(text);
						if(i.isNil) { kinds.add(text); i = kinds.size - 1 };
						where.add(i);
					};
					"{\"at\":[" ++ where.join(",") ++ "],\"bars\":[" ++ kinds.join(",") ++ "]}";
				};
				score = {
					var r = riddim, w = warp, p = r[\patterns] ? (), plan = r[\plan] ? [];
					var cv = (ctx[\vizCond] !? { |f| f.(r) }) ? (builds: [], gestures: [], keys: []);
					var offNames = [\bass, \kick, \snare, \hat, \stab, \skank, \organ];
					var blocks = List.new, gs;
					plan.do { |b, k|
						var from = k * 8, to = if(k == (plan.size - 1)) { r[\bars] } { ((k + 1) * 8).min(r[\bars]) }, mask = 0;
						(b[\off] ? []).do { |v| var i = offNames.indexOf(v); if(i.notNil) { mask = mask.bitOr(1.leftShift(i)) } };
						if(from < r[\bars]) {
							blocks.add("[" ++ [num.(from), num.(to - from), num.(b[\chap] ? 0), num.(b[\bass] ? 0), num.(b[\dyn] ? 1), num.(mask)].join(",") ++ "]");
						};
					};
					// The script, by where it begins, where it ends, its type
					// and its voice; and then by the line itself, so that the
					// order is one order.
					gs = cv[\gestures].collect { |g|
						var t = word.(g[\t]), v = if(g[\v].notNil) { word.(g[\v]) } { "" };
						[g[\f], g[\e], t, v, "{\"t\":" ++ t ++ ",\"f\":" ++ num.(g[\f]) ++ ",\"e\":" ++ num.(g[\e])
							++ if(g[\v].notNil) { ",\"v\":" ++ v } { "" }
							++ if(g[\bf].notNil) { ",\"bf\":" ++ num.(g[\bf]) } { "" }
							++ if(g[\fl].notNil) { ",\"fl\":" ++ num.(g[\fl]) } { "" }
							++ if(g[\d].notNil) { ",\"d\":" ++ num.(g[\d]) } { "" }
							++ if(g[\m].notNil) { ",\"m\":" ++ num.(g[\m]) } { "" }
							++ if(g[\k].notNil) { ",\"k\":" ++ num.(g[\k]) } { "" }
							++ if(g[\n].notNil) { ",\"n\":" ++ num.(g[\n]) } { "" } ++ "}"];
					}.sort { |a, b|
						if(a[0] != b[0]) { a[0] < b[0] } {
							if(a[1] != b[1]) { a[1] < b[1] } {
								if(a[2] != b[2]) { a[2] < b[2] } {
									if(a[3] != b[3]) { a[3] < b[3] } { a[4] <= b[4] };
								};
							};
						};
					};
					"{\"v\":1,\"s\":" ++ sess ++ ",\"rev\":" ++ rev
					++ ",\"seed\":" ++ num.(r[\seed]) ++ ",\"bpm\":" ++ num.(r[\bpm]) ++ ",\"bars\":" ++ num.(r[\bars])
					++ ",\"airlock\":" ++ num.(r[\airlock] ? 0) ++ ",\"root\":" ++ num.(r[\root])
					++ ",\"mode\":" ++ (if(r[\mode].isNil) { "null" } { word.(r[\mode]) }) ++ ",\"skeleton\":" ++ word.(r[\skeleton]) ++ ",\"swing\":" ++ num.(r[\swing] ? 0)
					++ ",\"hand\":" ++ flag.(r[\plan].isNil and: { r[\seed] == 0 })
					++ ",\"chords\":" ++ list.(r[\chords], { |c| list.(c, { |x| num.(x) }) })
					++ ",\"chord_bars\":" ++ list.(r[\chordBars], { |x| num.(x) })
					++ ",\"keys\":" ++ list.(cv[\keys], { |k| "[" ++ num.(k[0]) ++ "," ++ num.(k[1]) ++ "]" })
					++ ",\"warp\":" ++ list.(if(w.isNil) { [] } { w[0] }, { |pt| "[" ++ num.(pt[0]) ++ "," ++ num.(pt[1], 6) ++ "]" })
					++ ",\"blocks\":[" ++ blocks.join(",") ++ "]"
					++ ",\"pat\":{\"bass\":" ++ list.(r[\bassPhrases] ? [p[\bass] ? []], { |ph| bars.(ph, 5) })
					++ ",\"kick\":" ++ bars.(p[\kick], 2) ++ ",\"snare\":" ++ bars.(p[\snare], 3) ++ ",\"hat\":" ++ bars.(p[\hat], 3)
					++ ",\"stab\":" ++ bars.(p[\stab], 3) ++ ",\"skank\":" ++ bars.(p[\skank], 3) ++ ",\"organ\":" ++ bars.(p[\organ], 3) ++ "}"
					++ ",\"drums\":" ++ drums.(r)
					++ ",\"builds\":" ++ list.(cv[\builds], { |b|
						"{\"f\":" ++ num.(b[\f]) ++ ",\"bf\":" ++ num.(b[\bf]) ++ ",\"to\":" ++ num.(b[\to]) ++ ",\"pe\":" ++ num.(b[\pe])
						++ ",\"gap\":" ++ num.(b[\gap]) ++ ",\"fl\":" ++ num.(b[\fl] ? 0) ++ ",\"main\":" ++ flag.(b[\main]) ++ ",\"small\":" ++ flag.(b[\small])
						++ ",\"manual\":" ++ flag.(b[\manual]) ++ ",\"intro\":" ++ flag.(b[\intro]) ++ ",\"half\":" ++ flag.(b[\half])
						++ ",\"fake\":" ++ num.(b[\fake]) ++ "}" })
					++ ",\"gestures\":[" ++ gs.collect { |g| g[4] }.join(",") ++ "]}";
				};
				sendScore = {
					if(riddim.notNil) {
						var text, parts, n;
						// (The script and the revision as they stand now: what
						// the next step or the next report would have done.)
						if(running) { ctx[\condEnsure] !? { |f| f.(riddim, riddimStart) }; vizClock.() } { sendBand.() };
						text = score.();
						n = rev;
						parts = (text.size / 3000).ceil.asInteger.max(1);
						panelAddr.sendMsg('/sd/viz/start', sess, n, parts);
						parts.do { |i| panelAddr.sendMsg('/sd/viz/part', sess, n, i, text.copyRange(i * 3000, ((i + 1) * 3000) - 1)) };
						panelAddr.sendMsg('/sd/viz/end', sess, n);
					};
				};
				ctx[\onDesk].('/sd/viz/get', { sendScore.() });
				// /sd/dev/viz: the score as it would be with the band playing,
				// which is what `spacedub-cli viz-score` prints
				// (`viz_score_at_clock`): with the band stopped no dial
				// leans, and a track whose lean writes the script (the
				// wildcard's plot twist, a relay) had a score without it.
				// This riddim's lean goes on the desk for the score, as it
				// does for a dump and a passage, and comes off after.
				if(ctx[\speakersLinked].not) {
					ctx[\onDesk].('/sd/dev/viz', {
						if(running) { sendScore.() } {
							ctx[\riddimDials] !? { |f| f.(ctx[\schedule].(wallNow.(), true), true, false) };
							protect { sendScore.() } { ctx[\leanClear] !? { |f| f.value } };
						};
					});
				};
			}.value;
			SystemClock.sched(0, { tick.(); 0.03 });
			SystemClock.sched(0, { sendBand.(); 0.5 });
			ctx[\onDesk].('/sd/desk/hello', { sendRiddim.() });
			sendRiddim.();
		}
	);
}
