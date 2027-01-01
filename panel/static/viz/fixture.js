// A hand-written score for the harness (viz/dev.html) and the checks: 72
// bars at 124, with one of everything. Steps are sixteenths from bar 0.
//   bars 0-8 arrive, 16-24 quiet groove, 24-32 breakdown (build from 28,
//   a breath of 4), 32 the main return, 40-44 a small build with a
//   fakeout of 8, 52 a key change, 60-68 the wash, 68-72 the airlock.
const bar = n => n * 16;
const four = [[0, 1], [4, 0.9], [8, 1], [12, 0.9]];
export const FIXTURE = {
  v: 1, s: 1, rev: 1, seed: 1847293104, bpm: 124, bars: 72, airlock: 4,
  root: 40, mode: 'phrygian', skeleton: 'steppers', swing: 0, hand: false,
  chords: [[0, 3, 7, 10], [5, 8, 12, 15]], chord_bars: [0, 0, 0, 1],
  keys: [[bar(52), 5]], warp: [],
  blocks: [[0, 8, 0, 0, 0.6, 16], [8, 8, 0, 0, 0.8, 0], [16, 8, 0, 1, 0.7, 0], [24, 8, 1, 0, 0.75, 0], [32, 8, 1, 1, 1, 0], [40, 8, 1, 0, 0.9, 0], [48, 8, 2, 1, 0.9, 0], [56, 8, 2, 0, 0.7, 0], [64, 8, 2, 0, 0.5, 0]],
  pat: {
    bass: [[[[0, 0, 3, 0.9, 0], [6, 7, 2, 0.75, 1], [10, 3, 2, 0.8, 0], [12, 0, 3, 0.85, 0]]], [[[0, 0, 6, 0.9, 0], [8, 5, 2, 0.8, 1], [11, 7, 1, 0.7, 0], [12, 3, 3, 0.8, 0]]]],
    kick: [four], snare: [[[4, 0.85, 0.5], [12, 0.92, 0.6]]], hat: [[[2, 0.6, 0.2], [6, 0.55, 0.2], [10, 0.6, 0.2], [14, 0.55, 0.2]]],
    stab: [[[0, 0.8, 2]], [], [[8, 0.7, 2]], []], skank: [[[2, 0.7, 1], [6, 0.7, 1], [10, 0.7, 1], [14, 0.7, 1]]], organ: [[[1, 0.5, 1], [5, 0.45, 1]]],
  },
  builds: [
    { f: bar(24), bf: bar(28), to: bar(32), pe: bar(40), gap: 4, fl: 1, main: true, small: false, manual: false, intro: false, half: false, fake: 0 },
    { f: bar(40), bf: bar(42), to: bar(44), pe: bar(48), gap: 2, fl: 0, main: false, small: true, manual: false, intro: false, half: false, fake: 8 },
  ],
  gestures: [
    { t: 'arrive', f: 0, e: bar(8) },
    { t: 'throw', f: bar(10) + 4, e: bar(10) + 8, v: 'snare' },
    { t: 'reveal', f: bar(12), e: bar(20), v: 'melodica' },
    { t: 'strike', f: bar(14), e: bar(14) + 1 },
    { t: 'ghost', f: bar(18) + 12, e: bar(19) },
    { t: 'reveal', f: bar(18), e: bar(23), v: 'horn' },
    { t: 'freeze', f: bar(21), e: bar(22) },
    { t: 'breakdown', f: bar(24), e: bar(32), bf: bar(28), fl: 1 },
    { t: 'brake', f: bar(31), e: bar(31) + 12, d: 2.4 },
    { t: 'peak', f: bar(32), e: bar(40) },
    { t: 'throw', f: bar(34) + 12, e: bar(35), v: 'snare' },
    { t: 'breakdown', f: bar(40), e: bar(44), bf: bar(42), fl: 0 },
    { t: 'ride', f: bar(44) - 1, e: bar(44) + 8, k: 1 },
    { t: 'peak', f: bar(44), e: bar(48) },
    { t: 'recede', f: bar(49), e: bar(51), d: 0.8 },
    { t: 'runaway', f: bar(54), e: bar(56) },
    { t: 'mic', f: bar(56), e: bar(58) },
    { t: 'wash', f: bar(60), e: bar(68) },
    { t: 'airlock', f: bar(68), e: bar(72) },
  ],
};
