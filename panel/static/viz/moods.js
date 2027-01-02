// The moods a plate of the Optical Desk is painted in, and the ones each
// genre leans to. (They were Flow's, worlds/11_flow.js, which went with
// every other world on 2027-01-02.)

// Twenty-four moods (sixteen, and the eight of 2027-01-02 from the seventeenth on). Each: the deep ground, the wash, the counter wash, the
// luminous heart, the coloured shadow, as OKLCH (lightness, chroma, hue).
export const MOODS = [
  ['Saffron and indigo', [0.25, 0.08, 275], [0.56, 0.13, 70], [0.44, 0.14, 280], [0.88, 0.13, 85], [0.19, 0.07, 300]],
  ['Velvet dusk', [0.24, 0.07, 320], [0.50, 0.15, 305], [0.55, 0.12, 25], [0.87, 0.10, 60], [0.18, 0.06, 260]],
  ['Biolume reef', [0.23, 0.06, 230], [0.53, 0.11, 195], [0.48, 0.15, 300], [0.89, 0.13, 170], [0.18, 0.07, 280]],
  ['Copper lagoon', [0.24, 0.06, 215], [0.52, 0.10, 205], [0.55, 0.12, 36], [0.87, 0.11, 75], [0.19, 0.06, 20]],
  ['Rose and obsidian', [0.21, 0.04, 300], [0.53, 0.15, 5], [0.40, 0.09, 290], [0.88, 0.09, 30], [0.16, 0.04, 250]],
  ['Polar aurora', [0.23, 0.07, 255], [0.55, 0.14, 160], [0.48, 0.15, 300], [0.90, 0.12, 140], [0.18, 0.07, 270]],
  ['Moss and honey', [0.24, 0.05, 150], [0.50, 0.09, 135], [0.57, 0.12, 80], [0.89, 0.13, 90], [0.18, 0.05, 30]],
  ['Volcanic plum', [0.22, 0.07, 340], [0.46, 0.14, 335], [0.56, 0.16, 40], [0.87, 0.14, 65], [0.17, 0.06, 280]],
  ['Glacial apricot', [0.25, 0.06, 240], [0.56, 0.09, 220], [0.60, 0.11, 42], [0.90, 0.08, 70], [0.19, 0.06, 265]],
  ['Smoked emerald', [0.22, 0.05, 170], [0.49, 0.11, 160], [0.45, 0.08, 60], [0.87, 0.12, 120], [0.17, 0.05, 300]],
  ['Twilight terracotta', [0.24, 0.07, 280], [0.53, 0.12, 40], [0.46, 0.12, 265], [0.88, 0.11, 80], [0.18, 0.07, 310]],
  ['Abyssal amethyst', [0.22, 0.08, 285], [0.48, 0.16, 295], [0.53, 0.11, 210], [0.89, 0.10, 60], [0.17, 0.07, 250]],
  ['Solar crimson', [0.23, 0.07, 20], [0.52, 0.16, 30], [0.50, 0.13, 320], [0.89, 0.13, 85], [0.17, 0.06, 280]],
  ['Midnight mint', [0.22, 0.06, 250], [0.50, 0.12, 255], [0.56, 0.11, 170], [0.89, 0.10, 150], [0.17, 0.06, 300]],
  ['Mercury violet', [0.23, 0.04, 270], [0.55, 0.05, 250], [0.46, 0.15, 300], [0.90, 0.07, 200], [0.17, 0.06, 285]],
  ['Ember and teal', [0.23, 0.06, 200], [0.50, 0.11, 190], [0.54, 0.15, 20], [0.88, 0.13, 60], [0.17, 0.06, 330]],
  // (The three built on a teal and an orange had their orange a little further toward red on 2027-01-02:
  // Copper lagoon 50 to 36, Glacial apricot 55 to 42, Ember and teal 35 to 20. Half way between a teal and
  // an orange, the short way round, is an olive, and that was the mud; the redder the orange, the nearer
  // that half way is to nothing, and past opposite it is a mauve.)
  ['Chiaroscuro gold and ink', [0.18, 0.03, 60], [0.55, 0.12, 75], [0.36, 0.06, 45], [0.88, 0.12, 88], [0.14, 0.03, 300]],
  ['Iridescent petrol', [0.21, 0.03, 250], [0.54, 0.12, 200], [0.42, 0.15, 300], [0.84, 0.11, 60], [0.16, 0.06, 285]],
  ['Cinnabar and slate', [0.24, 0.04, 250], [0.48, 0.05, 245], [0.55, 0.19, 32], [0.90, 0.06, 55], [0.17, 0.05, 265]],
  ['Jade and bone', [0.21, 0.06, 165], [0.58, 0.09, 160], [0.45, 0.10, 175], [0.91, 0.05, 85], [0.16, 0.05, 200]],
  ['Cobalt and vermilion', [0.20, 0.08, 265], [0.45, 0.19, 264], [0.58, 0.18, 28], [0.88, 0.09, 50], [0.15, 0.08, 280]],
  ['Ultraviolet moss', [0.20, 0.05, 145], [0.56, 0.12, 118], [0.38, 0.13, 295], [0.88, 0.12, 110], [0.15, 0.06, 310]],
  ['Amber monochrome', [0.19, 0.04, 50], [0.50, 0.13, 48], [0.66, 0.13, 78], [0.89, 0.11, 85], [0.15, 0.05, 30]],
  ['Nocturne sapphire', [0.18, 0.06, 262], [0.46, 0.13, 258], [0.62, 0.07, 215], [0.90, 0.05, 210], [0.14, 0.06, 275]],
];
// A genre is a gentle gravity, not a jail (VISUALIZER_CREATIVE_DIRECTION.md,
// section 6): the moods it leans to. Three times in four a track's mood
// is one of its genre's. A genre's name here is the name of the world its
// presets had before the Optical Desk was the only one (presets.js).
export const LEAN = {
  tape_cathedral: { moods: [0, 6, 10, 3, 9, 15, 16, 22] },
  zion_orbital: { moods: [9, 11, 3, 13, 5, 1, 17, 23, 16] },
  abyssal_biolume: { moods: [2, 8, 5, 13, 1, 23, 19] },
  chromatic_pavilion: { moods: [4, 15, 13, 8, 12, 0, 20, 18] },
  ferrofluid_monolith: { moods: [14, 11, 12, 5, 7, 17, 18] },
  hyperbolic_mycelium: { moods: [7, 2, 5, 12, 11, 21, 17] },
  kinetic_wireframe_city: { moods: [12, 13, 0, 4, 15, 21, 20] },
  gravity_well: { moods: [11, 14, 5, 3, 9, 1, 17, 23, 18] },
  solar_sound_system: { moods: [12, 0, 10, 7, 15, 22, 18, 16] },
  anechoic_lab: { moods: [14, 2, 8, 13, 19, 21] },
};
