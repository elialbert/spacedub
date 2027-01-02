// The moods a plate of the Optical Desk is painted in, and the ones each
// genre leans to. (They were Flow's, worlds/11_flow.js, which went with
// every other world on 2027-01-02.)

// Sixteen moods. Each: the deep ground, the wash, the counter wash, the
// luminous heart, the coloured shadow, as OKLCH (lightness, chroma, hue).
export const MOODS = [
  ['Saffron and indigo', [0.25, 0.08, 275], [0.56, 0.13, 70], [0.44, 0.14, 280], [0.88, 0.13, 85], [0.19, 0.07, 300]],
  ['Velvet dusk', [0.24, 0.07, 320], [0.50, 0.15, 305], [0.55, 0.12, 25], [0.87, 0.10, 60], [0.18, 0.06, 260]],
  ['Biolume reef', [0.23, 0.06, 230], [0.53, 0.11, 195], [0.48, 0.15, 300], [0.89, 0.13, 170], [0.18, 0.07, 280]],
  ['Copper lagoon', [0.24, 0.06, 215], [0.52, 0.10, 205], [0.55, 0.12, 50], [0.87, 0.11, 75], [0.19, 0.06, 20]],
  ['Rose and obsidian', [0.21, 0.04, 300], [0.53, 0.15, 5], [0.40, 0.09, 290], [0.88, 0.09, 30], [0.16, 0.04, 250]],
  ['Polar aurora', [0.23, 0.07, 255], [0.55, 0.14, 160], [0.48, 0.15, 300], [0.90, 0.12, 140], [0.18, 0.07, 270]],
  ['Moss and honey', [0.24, 0.05, 150], [0.50, 0.09, 135], [0.57, 0.12, 80], [0.89, 0.13, 90], [0.18, 0.05, 30]],
  ['Volcanic plum', [0.22, 0.07, 340], [0.46, 0.14, 335], [0.56, 0.16, 40], [0.87, 0.14, 65], [0.17, 0.06, 280]],
  ['Glacial apricot', [0.25, 0.06, 240], [0.56, 0.09, 220], [0.60, 0.11, 55], [0.90, 0.08, 70], [0.19, 0.06, 265]],
  ['Smoked emerald', [0.22, 0.05, 170], [0.49, 0.11, 160], [0.45, 0.08, 60], [0.87, 0.12, 120], [0.17, 0.05, 300]],
  ['Twilight terracotta', [0.24, 0.07, 280], [0.53, 0.12, 40], [0.46, 0.12, 265], [0.88, 0.11, 80], [0.18, 0.07, 310]],
  ['Abyssal amethyst', [0.22, 0.08, 285], [0.48, 0.16, 295], [0.53, 0.11, 210], [0.89, 0.10, 60], [0.17, 0.07, 250]],
  ['Solar crimson', [0.23, 0.07, 20], [0.52, 0.16, 30], [0.50, 0.13, 320], [0.89, 0.13, 85], [0.17, 0.06, 280]],
  ['Midnight mint', [0.22, 0.06, 250], [0.50, 0.12, 255], [0.56, 0.11, 170], [0.89, 0.10, 150], [0.17, 0.06, 300]],
  ['Mercury violet', [0.23, 0.04, 270], [0.55, 0.05, 250], [0.46, 0.15, 300], [0.90, 0.07, 200], [0.17, 0.06, 285]],
  ['Ember and teal', [0.23, 0.06, 200], [0.50, 0.11, 190], [0.54, 0.15, 35], [0.88, 0.13, 60], [0.17, 0.06, 330]],
];
// A genre is a gentle gravity, not a jail (VISUALIZER_CREATIVE_DIRECTION.md,
// section 6): the moods it leans to. Three times in four a track's mood
// is one of its genre's. A genre's name here is the name of the world its
// presets had before the Optical Desk was the only one (presets.js).
export const LEAN = {
  tape_cathedral: { moods: [0, 6, 10, 3, 9, 15] },
  zion_orbital: { moods: [9, 11, 3, 13, 5, 1] },
  abyssal_biolume: { moods: [2, 8, 5, 13, 1] },
  chromatic_pavilion: { moods: [4, 15, 13, 8, 12, 0] },
  ferrofluid_monolith: { moods: [14, 11, 12, 5, 7] },
  hyperbolic_mycelium: { moods: [7, 2, 5, 12, 11] },
  kinetic_wireframe_city: { moods: [12, 13, 0, 4, 15] },
  gravity_well: { moods: [11, 14, 5, 3, 9, 1] },
  solar_sound_system: { moods: [12, 0, 10, 7, 15] },
  anechoic_lab: { moods: [14, 2, 8, 13] },
};
