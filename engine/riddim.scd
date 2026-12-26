// spacedub riddims. A riddim is a small data record that fully describes a
// piece of music: key, tempo, feel, chords, and a pattern for each voice.
// seq.scd plays one; the conductor dubs it.
//
// The record:
//   name     for the panel
//   seed     the number it was generated from (0 for the hand-written one)
//   root     MIDI note of the key's root in the bass octave (D1 = 26, A1 = 33)
//   bpm      tempo of the grid. The pulse is felt at half of it.
//   swing    how late the odd sixteenths are, as a share of a sixteenth
//   lag      seconds the drummer sits behind the beat
//   skeleton \onedrop, \rockers or \steppers
//   chords   lists of semitones above the root
//   chordBars  which chord each bar of the cycle uses
//   patterns   voice -> list of bars -> list of events. A bar is 16 steps.
//       bass:   [step, semitones above root, length in steps, level, slide]
//       kick:   [step, level]
//       snare:  [step, level, tone]      tone 0 rim .. 1 snare
//       hat:    [step, level, decay]
//       stab, skank, organ: [step, level, length in steps]
//   bars     how long it lives, in bars
//   airlock  how many of those bars, at the end, are silence from the band:
//            about 20 seconds for the returns and the room tone to clear
//
// The function returns an Event with `hand`, the hand-written riddim of
// milestone 2.
{ |ctx|
	(
		hand: {
			(
				name: "hand one-drop in G minor",
				seed: 0,
				root: 31,
				bpm: 132,
				swing: 0.1,
				lag: 0.008,
				skeleton: \onedrop,
				chords: [[0, 3, 7, 10], [5, 8, 12, 15]],
				chordBars: [0, 0, 1, 1],
				bars: 400,
				airlock: 11,
				patterns: (
					bass: [
						[[0, 0, 3, 1, 0], [4, 0, 1.5, 0.8, 0], [6, 3, 2, 0.9, 0], [10, 5, 2, 0.9, 0], [12, 7, 3, 1, 1]],
						[[0, 0, 3, 1, 0], [4, 0, 1.5, 0.8, 0], [6, 3, 2, 0.9, 0], [11, 3, 1, 0.7, 0], [12, 0, 2.5, 1, 0]],
						[[0, 5, 3, 1, 1], [4, 5, 1.5, 0.8, 0], [6, 8, 2, 0.9, 0], [10, 7, 2, 0.9, 0], [12, 5, 3, 1, 0]],
						[[0, 5, 3, 1, 0], [4, 5, 1.5, 0.8, 0], [6, 3, 2, 0.9, 0], [10, 0, 2, 0.9, 0], [13, -2, 2.5, 0.9, 1]]
					],
					kick: [[[8, 1]]],
					snare: [[[8, 1, 0.4]], [[8, 1, 0.4]], [[8, 1, 0.4]], [[8, 1, 0.4], [15, 0.45, 0.2]]],
					hat: [
						[[0, 0.5, 0.03], [2, 0.8, 0.03], [4, 0.5, 0.03], [6, 0.8, 0.03],
							[8, 0.5, 0.03], [10, 0.8, 0.03], [12, 0.5, 0.03], [14, 0.8, 0.03]],
						[[0, 0.5, 0.03], [2, 0.8, 0.03], [4, 0.5, 0.03], [6, 0.8, 0.03],
							[8, 0.5, 0.03], [10, 0.8, 0.03], [12, 0.5, 0.03], [14, 0.9, 0.2]]
					],
					stab: [[[7, 0.9, 2]], [], [[7, 0.8, 2]], [[14, 0.7, 2]]],
					skank: [[[4, 1, 1], [12, 0.9, 1]]],
					organ: [[[2, 0.8, 1], [3, 0.5, 0.7], [6, 0.8, 1], [7, 0.5, 0.7],
						[10, 0.8, 1], [11, 0.5, 0.7], [14, 0.8, 1], [15, 0.5, 0.7]]]
				)
			);
		}
	);
}
