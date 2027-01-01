// Flow's scenes (worlds/11_flow.js has the field they grow out of, and
// says how one is changed for another). A scene is two pieces of shader
// and a little state:
//   decl    its own uniforms
//   warp    how it bends the field: may move `f` (the place the field is
//           read at), by an amount that is nothing at uForm 0
//   form    what it lays on the field's colour `c` (OKLab) and light
//           `emit`, inside `if (uForm > 0.004)`: nothing at uForm 0
//   fore    how much of the near fold it has; ring: how much of the
//           kick's ring from the centre; wander: how far the centre roams
//   create  -> { uniforms, update(S) }: S is the frame as 11_flow.js read
//           it (the music, the poses, S.ease to follow by the time passed)
// The rule for all of them: smooth functions of place, no ray stepped, no
// outline found, nothing thin and nothing with a corner. What each does
// with the music, beyond what every scene does, is in its first lines.
const TAU = Math.PI * 2;

// ---------------------------------------------------------------------
// The Orbital Lens: the Well, in colour. An aperture bends the field
// round itself; a disc of ribbons goes round it; the near fold lies in
// front. The aperture is not a circle for long: two lobes and three come
// and go and turn, it breathes, and it wanders the frame.
//   bass    a held note swells the aperture and pulls it out of round
//   build   it gathers into a true circle and tightens; the crescent burns
//   fake    a slit of light across it, and shut
//   return  it is thrown open and out of round again
const lens = {
  id: 'lens', name: 'Orbital Lens', fore: 1, ring: 1, wander: 1,
  decl: `uniform float uLens, uFov, uRing, uSlit, uTight, uHole;
uniform vec3 uO, uFwd, uRight, uUp;
uniform vec4 uShape;
`,
  warp: `
  vec3 rd = normalize(uFwd + (pd.x * uRight + pd.y * uUp) * uFov);
  float tc = -dot(uO, rd);
  vec3 C = uO + rd * tc;
  float rho0 = max(length(C), 1e-3);
  vec2 cs = vec2(dot(C, uRight), dot(C, uUp));
  float phi = atan(cs.y, cs.x);
  // How near the hole a ray passes, measured against the aperture's shape
  // as it is now.
  float rho = rho0 / (uHole * (1.0 + uShape.x * cos(2.0 * phi - uShape.y) + uShape.z * cos(3.0 * phi - uShape.w)));
  float lens = uLens * uForm;
  // What is behind the aperture is seen from further in (a point lens).
  f = pd * (1.0 - 2.1 * lens / max(rho * rho, 0.35)) + uCentre;
`,
  form: `
    vec3 Ch = C / rho0;
    float bend = lens / max(rho0, 0.6) / (1.0 + 0.07 * rho0 * rho0);
    // The path: straight, then turned toward the hole round its nearest
    // point, smoothly (no corner in it, so none in the picture).
    const float W = 0.55;
    float tP = rd.y < -1e-4 ? -uO.y / rd.y : 1e5;
    float sl = rd.y - bend * Ch.y, t, slope;
    if (tP <= tc) { t = tP; slope = rd.y; }
    else { slope = sl; t = tc + C.y / max(-sl, 1e-3); }
    float hit = smoothstep(0.0, 0.06, -slope);
    t = min(t, 80.0);
    for (int i = 0; i < 3; i++) {
      float s = t - tc, rt = sqrt(s * s + W * W);
      float y = uO.y + rd.y * t - bend * Ch.y * 0.5 * (s + rt), dy = rd.y - bend * Ch.y * 0.5 * (1.0 + s / rt);
      t = clamp(t - y / min(dy, -0.02), 0.05, 90.0);
    }
    float s = t - tc, g = 0.5 * (s + sqrt(s * s + W * W));
    vec2 P = uO.xz + rd.xz * t - bend * Ch.xz * g;
    float r = max(length(P), 1e-3), lr = log(r), th = atan(P.y, P.x);
    // The shadow, in the shadow's colour: what passes too near is not seen.
    float clearK = smoothstep(0.92, 1.12 + 0.34 * uSoft, rho);
    float behind = smoothstep(-0.6, 0.4, s);
    vec3 dark = vec3(uTone[4].x * 0.55, uTone[4].yz * 0.8);
    c = mix(c, dark, uForm * (1.0 - clearK));
    emit *= mix(1.0, clearK, uForm);
    // (The kick's pocket of light is the field's: it does not shine inside the shadow.)
    crest *= mix(1.0, 0.25 + 0.75 * clearK, uForm);
    // Five ribbons going round, each at its own pace, with lanes between.
    float seen = hit * uForm * mix(1.0, clearK, behind) * smoothstep(0.0, 0.5, t) * (1.0 - smoothstep(9.0, 13.0, r));
    float dop = 0.72 + 0.4 * cos(th - uLightAz);
    float sum = 0.0, hot = 0.0, wr = 0.11 + 0.1 * uSoft;
    for (int i = 0; i < 5; i++) {
      float fi = float(i), R = (1.75 + 0.55 * fi + 0.32 * fi * fi) * uTight, om = uOrb * pow(R, -1.5) * 1.6;
      float n = 2.0 + floor(fi * 0.75);
      float lw = lr + 0.07 * sin(3.0 * th - 2.0 * om * 1.0 + fi * 2.1 + uT * 0.07) - log(R);
      float I = exp(-sq(lw / (wr * (1.0 + 0.25 * fi))));
      I *= 0.5 + 0.5 * sin(n * (th - om) + fi * 1.7 + 1.4 * sin(th + fi + uT * 0.05));
      float a = 1.5 * I * seen * dop * (1.0 - 0.1 * fi);
      vec3 tone = i == 0 ? mix(uTone[3], uTone[1], 0.35) : (i == 1 || i == 3) ? uTone[1] : i == 2 ? uTone[2] : mix(uTone[2], uTone[3], 0.3);
      tone.x += 0.1;
      c = lmix(c, tone, min(1.0, a));
      sum += a; if (i == 0) hot = a;
    }
    // The lanes between: the shadow's tint, never black.
    float disc = smoothstep(1.3, 2.0, r) * (1.0 - smoothstep(5.5, 9.5, r));
    c = lmix(c, uTone[4], 0.4 * seen * disc * (1.0 - min(1.0, sum)));
    emit += hot * (0.3 + 0.5 * uRing + 0.5 * uHeat) + sum * (0.1 + 0.2 * uHeat);
    // The dust on the ribbons, carried round (faded where it would be
    // close to the eye and large).
    vec2 rot = vec2(cos(uOrb * 0.25), sin(uOrb * 0.25));
    dust2 = texture2D(tFleck, vec2(rot.x * P.x + rot.y * P.y, -rot.y * P.x + rot.x * P.y) * 0.42).r * min(1.0, sum) * smoothstep(2.5, 6.0, t) * uDetail;
    // The crescent: the aperture's own light, on the side the light is.
    float sd2 = 0.5 + 0.5 * cos(phi - uLightAz * 0.5 - 0.6);
    float rg = (rho - 1.1) / (0.1 + 0.18 * uSoft);
    emit += uForm * uRing * exp(-rg * rg) * (0.25 + 1.2 * pow(sd2, 2.4)) * (1.0 + uChord);
    // The fake's slit: light across the aperture, and shut.
    emit += uForm * 1.4 * uSlit * exp(-sq((p.y - 0.03 * sin(p.x * 5.0 + 1.0)) / (0.02 + 0.03 * uSoft))) * exp(-sq(p.x / 0.55));
    dustK *= mix(1.0, clearK, uForm);
`,
  create(THREE) {
    const u = v => ({ value: v }), P = {};
    const U = { uLens: u(1), uFov: u(0.93), uRing: u(0.5), uSlit: u(0), uTight: u(1), uHole: u(1),
      uO: u(new THREE.Vector3(9, 2, 0)), uFwd: u(new THREE.Vector3(-1, 0, 0)), uRight: u(new THREE.Vector3(0, 0, 1)), uUp: u(new THREE.Vector3(0, 1, 0)), uShape: u(new THREE.Vector4()) };
    return { uniforms: U, update(S) {
      const e = S.ease, cv = S.cv, ten = S.ten, F = S.F, t = S.flowT;
      U.uLens.value = e(P, 'lens', 1 + 0.45 * ten, 0.2);
      const thrown = S.dw * Math.exp(-S.ds / 2.5);
      U.uTight.value = e(P, 'tight', 1 - 0.16 * ten + 0.12 * thrown, 0.22);
      // ---- where the eye stands ----
      const el = e(P, 'el', Math.max(0.07, cv[2] - 0.07 * ten), 0.25), dist = e(P, 'dist', cv[3] * (S.portrait ? 1.5 : 1) * (S.scale > 1.2 ? 1.2 : 1), 0.4);
      const az = S.hh(0, 13) * TAU + (S.red ? 0 : 0.01 * t), roll = e(P, 'roll', S.red ? 0 : cv[4] + 0.09 * S.pose.shift, 0.18);
      const ce = Math.cos(el), ox = dist * Math.cos(az) * ce, oy = dist * Math.sin(el), oz = dist * Math.sin(az) * ce;
      U.uO.value.set(ox, oy, oz);
      const fx = -ox / dist, fy = -oy / dist, fz = -oz / dist;
      U.uFwd.value.set(fx, fy, fz);
      // right = forward x up (of the world), up = right x forward; then the roll.
      const rl = Math.hypot(fz, fx), rx = -fz / rl, rz = fx / rl, ux = -rz * fy, uy = rz * fx - rx * fz, uz = rx * fy;
      const cr = Math.cos(roll), sr = Math.sin(roll);
      U.uRight.value.set(rx * cr + ux * sr, uy * sr, rz * cr + uz * sr);
      U.uUp.value.set(ux * cr - rx * sr, uy * cr, uz * cr - rz * sr);
      // ---- the aperture's shape: out of round slowly, by the bass, and
      // when it is thrown open; a build draws it into a circle ----
      const round = (1 - 0.9 * ten) * (S.red ? 0.4 : 1);
      const a2 = (0.11 + 0.09 * Math.sin(t * 0.031 + 1.7) + 0.08 * S.pose.deep + 0.12 * thrown) * round;
      const a3 = (0.065 + 0.065 * Math.sin(t * 0.023 + 4.0) + 0.05 * thrown) * round;
      U.uShape.value.set(e(P, 'a2', a2, 0.25), t * 0.017 + cv[8] * TAU, e(P, 'a3', a3, 0.25), -t * 0.011 + cv[9] * TAU);
      U.uHole.value = e(P, 'hole', 1 + 0.15 * Math.sin(t * 0.043 + 0.6) + 0.1 * S.pose.deep - 0.14 * ten + 0.1 * thrown + 0.03 * S.pulse, 0.12);
      const fsec = F.fakeSecs;
      U.uSlit.value = fsec < 4 ? (1 - Math.exp(-fsec / 0.03)) * Math.exp(-fsec / 0.3) : 0;
      U.uRing.value = e(P, 'ring', (0.4 + 0.5 * ten + 0.9 * S.breath) * (1 - 0.5 * S.washed), 0.12);
    } };
  },
};

// ---------------------------------------------------------------------
// The Horizon Mirage: the field parts along a horizon, the upper half is
// sky and the lower is the same sky in moving water; a low sun breathes on
// the line. (The Chromatic Pavilion's idea is here too: a sun that never
// sets, doubled in water, and for the house presets its columns of light.)
//   kick    rings run out across the water from under the sun, in perspective
//   bass    a held note lowers the horizon and swells the sun
//   chord   the columns light; the sun flares
//   build   the sun grows and the horizon sinks; the return throws it wide
const mirage = {
  id: 'mirage', name: 'Horizon Mirage', fore: 0, ring: 0.12, wander: 0.5,
  decl: `uniform float uHz, uCols;
uniform vec3 uSun;
`,
  warp: `
  float hy = uHz + 0.012 * sin(sp.x * 1.1 + uT * 0.05);
  float hw = 0.025 + 0.05 * uSoft;
  float under = smoothstep(hw, -hw, sp.y - hy), below = under * uForm;
  // How far out on the water a place under the horizon is.
  float dep = 1.0 / max(hy - sp.y + 0.06, 0.05);
  vec2 wp = vec2((sp.x - uSun.x) * dep, dep);
  // (The ripple is let go where it would be finer than a soft thing can be.)
  float rip = (0.65 * sin(dep * 1.9 - uT * 0.8 + 1.6 * sin(wp.x * 0.6 + uT * 0.15)) + 0.35 * sin(dep * 4.3 + wp.x * 1.3 - uT * 1.1)) * smoothstep(8.0, 2.5, dep);
  float ringW = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 k = uKick[i];
    if (k.y <= 0.0) continue;
    float d = length(vec2(wp.x, dep - 5.0)) - (0.3 + 5.5 * k.x);
    ringW += k.y * exp(-k.x / 0.7) * (1.0 - exp(-k.x / 0.03)) * exp(-sq(d / (0.35 + 0.7 * k.x)));
  }
  float amp = 0.045 / dep;
  f.y = mix(f.y, 2.0 * hy - f.y + amp * rip + 2.6 * amp * ringW, below);
  f.x += below * amp * 0.6 * sin(dep * 3.3 + uT * 0.7);
  // The strata lie along the horizon here, whichever way the phrase dealt
  // them, and wider: a sky, and the same sky in the water.
  f = mix(f, vec2(uDir.x * f.x * 0.5 - uDir.y * f.y, uDir.y * f.x * 0.5 + uDir.x * f.y), uForm);
`,
  form: `
    float up = sp.y - hy;
    // The water is deeper in tone, and the sky leans to the light along the line.
    c = lmix(c, uTone[4], 0.28 * below);
    c.x *= 1.0 - 0.08 * below;
    float band = exp(-sq(up / (0.07 + 0.08 * uSoft)));
    c = lmix(c, mix(uTone[1], uTone[3], 0.6), 0.4 * uForm * band);
    // The sun and its double: low, large, soft at the limb.
    float my = mix(sp.y, 2.0 * hy - sp.y + 3.0 * amp * rip, under);
    vec2 sv = vec2(sp.x - uSun.x + under * 1.5 * amp * rip, my - hy - uSun.y);
    float sr = length(sv) / uSun.z;
    float sun = smoothstep(1.12 + 0.5 * uSoft, 0.8 - 0.25 * uSoft, sr), halo = exp(-sr * sr * 0.22);
    float wet = mix(1.0, 0.55 + 0.3 * rip, under);
    c = lmix(c, mix(uTone[1], uTone[3], 0.45 + 0.4 * sun * (1.0 - 0.5 * sr * sr)), uForm * min(1.0, 0.9 * sun + 0.3 * halo) * wet);
    emit += uForm * (0.07 * sun + 0.04 * halo) * (1.0 + 0.6 * uPulse + 0.8 * uChord + 1.2 * uHeat) * wet;
    // The path of light under it, and the glitter near the eye.
    float path = under * exp(-sq((sp.x - uSun.x) / (uSun.z * (0.4 + 1.6 * max(-up, 0.0)))));
    c = lmix(c, uTone[3], 0.22 * uForm * path * (0.5 + 0.5 * rip));
    dust2 = texture2D(tFleck, vec2(wp.x * 0.9, dep * 0.25 - uT * 0.03)).r * below * (0.25 + 0.75 * path) * smoothstep(9.0, 3.0, dep) * uDetail;
    // The rings on the water catch the light as they go.
    c = lmix(c, uTone[1], 0.3 * below * min(1.0, ringW));
    emit += below * 0.3 * ringW * (0.35 + 0.65 * path);
    // Columns of light standing on the line, and standing in the water.
    float colx = pow(0.5 + 0.5 * sin((sp.x - uSun.x) * 9.0 + 1.2 * sin(sp.x * 2.0 + uT * 0.03)), 3.0 - 1.5 * uSoft);
    float cl = uCols * uForm * colx * exp(-abs(up) / mix(0.3, 0.15, under)) * mix(1.0, 0.6 + 0.3 * rip, under) * (0.45 + 0.8 * uChord + 0.35 * uPulse);
    c = lmix(c, mix(uTone[2], uTone[3], 0.5), min(1.0, 0.7 * cl));
    emit += 0.22 * cl;
    dustK *= 1.0 - 0.6 * below;
`,
  create(THREE) {
    const u = v => ({ value: v }), P = {};
    const U = { uHz: u(0), uCols: u(0), uSun: u(new THREE.Vector3(0, 0.03, 0.2)) };
    return { uniforms: U, update(S) {
      const e = S.ease, cv = S.cv, ten = S.ten;
      U.uHz.value = e(P, 'hz', -0.14 + 0.2 * cv[8] - 0.04 * S.pose.deep - 0.06 * ten + (S.portrait ? -0.1 : 0), 0.3);
      const open = S.dw * Math.exp(-S.ds / 3);
      U.uSun.value.set(S.cx, e(P, 'sy', 0.01 + 0.09 * cv[9] + 0.03 * ten, 0.4), e(P, 'sz', (0.1 + 0.07 * cv[10] + 0.03 * S.pose.deep + 0.05 * ten + 0.06 * open + 0.01 * S.pulse) * (S.portrait ? 0.8 : 1), 0.15));
      U.uCols.value = e(P, 'cols', S.genre === 'chromatic_pavilion' || cv[11] < 0.35 ? 0.85 : 0, 1.5);
    } };
  },
};

// ---------------------------------------------------------------------
// The Caustic Canopy: seen from under a surface. Light at the top and the
// deep below, a web of light that folds across the whole frame, shafts
// from where the light comes in, and slow soft lights rising.
//   kick    the web swells and brightens
//   bass    a held note opens the web wider (the surface heaves)
//   hats    the web's crossings catch fire where the hat lands
//   snare   the rising lights flare
const canopy = {
  id: 'canopy', name: 'Caustic Canopy', fore: 0, ring: 0.45, wander: 0.7,
  decl: `uniform float uCs, uRay;
uniform vec2 uSrc;
`,
  warp: `
  f += uForm * 0.018 * vec2(sin(sp.y * 6.0 + uT * 0.5 + 2.0 * sp.x), cos(sp.x * 5.0 - uT * 0.4));
`,
  form: `
    float top = smoothstep(-0.6, 0.6, sp.y + 0.2 * sin(sp.x * 1.3 + uT * 0.07));
    c = lmix(c, uTone[0], uForm * 0.5 * (1.0 - top));
    c = lmix(c, mix(uTone[1], uTone[3], 0.4), uForm * 0.28 * top * top);
    // The web: the places where two folded waves cancel, twice over at two
    // sizes, brightest where both webs run together.
    vec2 cp = (sp - vec2(uSrc.x, 0.0)) * uCs;
    vec2 a = cp * 4.4 + 1.5 * vec2(sin(cp.y * 2.3 + uT * 0.23) + 0.5 * sin(cp.x * 4.1 - uT * 0.31), sin(cp.x * 2.7 - uT * 0.19) + 0.5 * sin(cp.y * 3.7 + uT * 0.27));
    vec2 b = cp * 2.5 + 1.3 * vec2(sin(cp.y * 1.7 - uT * 0.17 + 2.0), sin(cp.x * 1.9 + uT * 0.21 + 1.0)) + 3.0;
    float ex = 1.5 + 1.5 * (1.0 - uSoft);
    float v1 = sin(a.x) + sin(a.y) + sin((a.x + a.y) * 0.71 + uT * 0.13), v2 = sin(b.x) + sin(b.y) + sin((b.x - b.y) * 0.77 - uT * 0.11);
    float n1 = pow(1.0 - min(1.0, abs(v1) * 0.45), ex), n2 = pow(1.0 - min(1.0, abs(v2) * 0.45), ex);
    float web = (0.4 * n1 + 0.3 * n2 + 0.8 * n1 * n2) * (0.3 + 0.7 * top) * min(1.3, 0.4 + uDetail * 0.6);
    // Shafts from where the light comes in.
    vec2 sv = sp - uSrc;
    float ang = atan(sv.x, -sv.y);
    float shaft = (0.5 + 0.5 * sin(ang * 7.0 + 1.8 * sin(ang * 3.0 + uT * 0.09) + uT * 0.05)) * exp(-length(sv) * 0.8) * smoothstep(1.4, 0.3, abs(ang));
    float hg = 0.0;
    for (int i = 0; i < 4; i++) { vec4 h = uHat[i]; if (h.w > 0.0) { vec2 o = sp - h.xy; hg += h.w * exp(-h.z / 0.12) * exp(-dot(o, o) / 0.05); } }
    c = lmix(c, uTone[3], uForm * min(1.0, 0.4 * web * (1.0 + 0.5 * uPulse) + 0.32 * shaft * uRay));
    emit += uForm * (web * (0.1 + 0.16 * uPulse) + 1.2 * n1 * n2 * hg + 0.07 * shaft * uRay);
    // Soft lights rising.
    for (int i = 0; i < 5; i++) {
      float fi = float(i), ph = fract(fi * 0.381 + uT * 0.011 * (1.0 + 0.23 * fi)), bot = 0.5 / min(uAspect, 1.0);
      vec2 o = vec2(0.5 * max(uAspect, 1.0) * sin(fi * 2.4 + 0.7 * sin(uT * 0.05 + fi)) * 0.9, (2.0 * ph - 1.0) * (bot + 0.2));
      float R = 0.06 + 0.035 * sin(fi * 1.7 + 1.0), d = length(sp - o) / R;
      float al = smoothstep(1.1 + 0.5 * uSoft, 0.5, d) * sin(ph * 3.14159) * (0.55 + 0.1 * fi) * uForm;
      c = lmix(c, i < 3 ? uTone[3] : uTone[2], 0.3 * al);
      emit += 0.05 * al * (1.0 + 3.0 * uSnap);
    }
`,
  create(THREE) {
    const u = v => ({ value: v }), P = {};
    const U = { uCs: u(1), uRay: u(1), uSrc: u(new THREE.Vector2(0, 0.8)) };
    return { uniforms: U, update(S) {
      const e = S.ease;
      U.uCs.value = e(P, 'cs', (0.8 + 0.5 * S.cv[8]) * (1 - 0.16 * S.pose.deep - 0.05 * S.pulse + 0.25 * S.ten), 0.15);
      U.uRay.value = e(P, 'ray', 0.5 + 0.5 * S.cv[9] + 0.8 * S.ten + S.chord * 0.6, 0.3);
      U.uSrc.value.set(S.cx * 1.6, 0.5 / Math.min(1, S.aspect) + 0.25);
    } };
  },
};

// ---------------------------------------------------------------------
// The Fluid Bloom: a liquid-light show. Three blooms (one at the centre,
// two going round it), each three veils of petals turning against one
// another; where veils cross, their colours mix, and pigment pools along
// every edge.
//   kick    the centre bloom breathes out
//   snare   the two that go round swell in turn
//   bass    the note's pitch deepens the petals (the wobble sculpts them)
//   build   they draw in toward the centre; the return throws them wide
const bloom = {
  id: 'bloom', name: 'Fluid Bloom', fore: 0, ring: 0.5, wander: 0.8,
  decl: `uniform vec4 uBl[3];
uniform vec3 uPet;
uniform float uWob;
`,
  warp: `
`,
  form: `
    float ew = 0.09 + 0.14 * uSoft;
    for (int b = 0; b < 3; b++) {
      vec4 B = uBl[b];
      vec2 d = sp - B.xy;
      float r = length(d) / B.z, th = atan(d.y, d.x), fb = float(b);
      float np = b == 0 ? uPet.x : b == 1 ? uPet.y : uPet.z;
      for (int j = 0; j < 3; j++) {
        float fj = float(j), n = np, dir = mod(fj + fb, 2.0) * 2.0 - 1.0;
        float R = (1.0 - 0.27 * fj) * (1.0 + (0.11 + 0.1 * uWob) * sin(n * th + dir * uOrb * (0.22 + 0.06 * fj) + fb * 2.0 + 1.3 * sin(th - dir * uT * 0.06 + fj)) + 0.07 * sin(th * 1.0 + uT * 0.09 + fj * 2.0 + fb));
        float a = smoothstep(R + ew, R - ew, r), rim = exp(-sq((r - R) / (1.2 * ew)));
        vec3 tone = j == 2 ? mix(mod(fb, 2.0) < 0.5 ? uTone[1] : uTone[2], uTone[3], 0.4) : mod(fj + fb, 2.0) < 0.5 ? uTone[2] : uTone[1];
        float al = uForm * B.w * (0.5 - 0.06 * fj);
        c = lmix(c, tone, al * a);
        c.x *= 1.0 - 0.07 * al * rim;
        c.yz *= 1.0 + 0.12 * al * rim;
        // (A drop of oil is lighter toward its edge.)
        c.x += 0.05 * al * a * smoothstep(0.3, 1.0, r / R);
        if (j == 2) emit += 0.04 * al * a * (uPulse + 0.5 * uHeat);
      }
    }
`,
  create(THREE) {
    const u = v => ({ value: v }), P = { n: null };
    const U = { uBl: u(Array.from({ length: 3 }, () => new THREE.Vector4())), uPet: u(new THREE.Vector3(5, 4, 3)), uWob: u(0) };
    return { uniforms: U, update(S) {
      const e = S.ease, t = S.orb, ten = S.ten;
      // (How many petals: whole numbers, so dealt when the scene comes and kept.)
      if (this.fresh || !P.n) { P.n = 1; U.uPet.value.set(2 + Math.floor(S.hh(Math.floor(S.fs.barF / 16), 81) * 3), 2 + Math.floor(S.hh(Math.floor(S.fs.barF / 16), 82) * 2), 2 + Math.floor(S.hh(Math.floor(S.fs.barF / 16), 83) * 3)); }
      const open = S.dw * Math.exp(-S.ds / 3), k = S.portrait ? 0.7 : 1, chop = 1 - 0.5 * S.X.spaceChop;
      const reach = e(P, 'reach', (0.42 + 0.12 * S.cv[8]) * (1 - 0.45 * ten + 0.25 * open) * k, 0.25);
      const sz = e(P, 'sz', (0.42 + 0.1 * S.cv[9]) * (1 - 0.2 * ten + 0.2 * open) * k, 0.2);
      U.uBl.value[0].set(S.cx, S.cy, sz * (1 + 0.13 * S.pulse), chop);
      const a1 = t * 0.05 + S.cv[10] * TAU, a2 = a1 + 2.6 + 0.5 * Math.sin(t * 0.021);
      const side = Math.floor(S.fs.stepF / 8) % 2, cr = S.crack;
      U.uBl.value[1].set(S.cx + reach * 1.25 * Math.cos(a1), S.cy + reach * 0.75 * Math.sin(a1), sz * 0.8 * (1 + 0.2 * cr * (side ? 0 : 1)), chop);
      U.uBl.value[2].set(S.cx + reach * 1.1 * Math.cos(a2), S.cy + reach * 0.7 * Math.sin(a2), sz * 0.66 * (1 + 0.2 * cr * (side ? 1 : 0)), chop);
      U.uWob.value = e(P, 'wob', Math.min(1.2, Math.abs(S.pose.shift) + 0.6 * S.pose.deep + 0.4 * (S.fs.dna && S.fs.dna.acid || 0)), 0.12);
    } };
  },
};

// ---------------------------------------------------------------------
// The Aurora Veils: four curtains of light at four depths, folding as
// they drift, each bright at its hem and thinning upward; the sky behind
// them dims to let them be seen, and the near fold is the ground.
//   kick    the first and third curtains brighten; snare, the others
//   throw   its side of the stereo sweeps the curtains across
//   chord   the hems rise and fall with the chord
//   strike  a ripple runs down every curtain
//   build   they tower; the wash unspools them into the field
const veils = {
  id: 'veils', name: 'Aurora Veils', fore: 0.7, ring: 0.35, wander: 0.6,
  decl: `uniform vec4 uVeil[4];
uniform float uRip;
`,
  warp: `
`,
  form: `
    c.x *= 1.0 - 0.42 * uForm;
    c.yz *= 1.0 - 0.15 * uForm;
    float vs = 0.0;
    for (int i = 0; i < 4; i++) {
      vec4 v = uVeil[i];
      float fi = float(i), z = 0.75 + 0.3 * fi;
      float uu = sp.x * z + v.x + fi * 1.9;
      float hem = v.y + 0.15 * sin(uu * 1.1 + uT * 0.13 + fi * 1.7) + 0.06 * sin(uu * 2.7 - uT * 0.21 + fi);
      float up = sp.y - hem, ew = 0.02 + 0.04 * uSoft;
      float body = smoothstep(-ew, ew * 1.5, up) * exp(-max(up, 0.0) / v.z);
      // (The folds lean with the hem: a curtain, not a row of posts.)
      float ff = uu * 8.5 + 2.4 * sin(uu * 1.9 + uT * 0.17 + fi * 2.0) + fi * 1.3 + 1.4 * up + uRip * sin(up * 14.0 - uT * 3.0);
      float fold = 0.5 + 0.5 * sin(ff);
      float grain = 0.85 + 0.15 * sin(ff * 3.0 + 2.0 * sin(uu * 4.0 - uT * 0.1));
      float a = body * (0.14 + 0.86 * fold * sqrt(fold)) * grain * v.w * uForm;
      float low = exp(-max(up, 0.0) / (0.22 * v.z));
      vec3 tone = lmix(i == 1 ? uTone[2] : uTone[1], uTone[3], (i == 2 ? 0.1 : 0.3) + 0.55 * low);
      c = lmix(c, tone, min(1.0, 0.9 * a));
      emit += 0.16 * a * low;
      vs += a;
    }
    // The dust catches fire only where a curtain passes over it.
    dust2 = texture2D(tFleck, sp * 2.2 + vec2(uT * 0.01, 0.0)).r * min(1.0, vs) * uDetail * 0.3;
`,
  create(THREE) {
    const u = v => ({ value: v }), P = {};
    const U = { uVeil: u(Array.from({ length: 4 }, () => new THREE.Vector4())), uRip: u(0) };
    const HEM = [-0.2, 0.02, 0.16, -0.1];
    return { uniforms: U, update(S) {
      const e = S.ease, t = S.flowT, ten = S.ten;
      const pan = e(P, 'pan', S.X.echoThrow > 0.05 ? S.X.echoPan : 0, 0.35), rise = e(P, 'rise', (S.F.chordIndex % 2 ? 0.05 : -0.03) + 0.04 * S.chord, 0.4);
      const bot = S.portrait ? -0.25 : 0;
      for (let i = 0; i < 4; i++) {
        const beat = i % 2 ? S.crack : S.pulse;
        U.uVeil.value[i].set(t * 0.03 * (i % 2 ? -1 : 1) * (1 + 0.3 * i) + 0.5 * pan * (1 + 0.4 * i) + S.cx, HEM[i] + bot + (i % 2 ? rise : -rise) + 0.1 * (S.cv[8 + (i % 3)] - 0.5),
          e(P, 'h' + i, (0.3 + 0.08 * i) * (1 + 0.8 * ten + 0.3 * S.pose.deep) * (S.portrait ? 1.5 : 1), 0.3), (i === 3 ? 0.5 : 0.8) * (1 + 0.4 * beat) * (1 - 0.3 * S.washed));
      }
      U.uRip.value = e(P, 'rip', S.red ? 0 : 1.6 * Math.abs(S.X.springRing) + 0.8 * S.X.springStrike, 0.08);
    } };
  },
};

// ---------------------------------------------------------------------
// The Refractive Glass: the field and four soft lights seen through a
// sheet of fluted glass, which bends them, splits their colour a little
// and catches the light along its ridges. The flutes lie a way dealt for
// the phrase and drift across.
//   kick    the glass deepens (everything behind it stretches) and lets go
//   snare   the second light flares behind it
//   chord   the ridges catch the light
//   return  the glass clears, and slowly comes back
const glass = {
  id: 'glass', name: 'Refractive Glass', fore: 0, ring: 0.3, wander: 0.8,
  decl: `uniform vec4 uFlute;
uniform float uAmp;
uniform vec4 uOrbs[4];
`,
  warp: `
  vec2 gd = uFlute.xy, gt = vec2(-gd.y, gd.x);
  float gu = dot(sp, gd) * uFlute.z + 0.3 * sin(dot(sp, gt) * 1.3 + uT * 0.05) + uFlute.w;
  float gslope = cos(gu * TAU), ridge = sin(gu * TAU);
  f += gd * (uForm * uAmp * gslope);
`,
  form: `
    // The lights behind the glass, bent by it as the field is.
    for (int i = 0; i < 4; i++) {
      vec4 o = uOrbs[i];
      float d = length(f - o.xy) / o.z, a = smoothstep(1.1 + 0.4 * uSoft, 0.45, d) * o.w * uForm;
      c = lmix(c, i == 0 ? uTone[3] : i == 1 ? uTone[1] : i == 2 ? uTone[2] : mix(uTone[3], uTone[2], 0.5), 0.75 * a);
      emit += 0.1 * a * (i == 0 ? 1.0 : 0.3);
    }
    // The glass itself: it splits the colour a little across each flute,
    // its valleys are a little deeper, its ridges catch the light.
    float an = 0.3 * gslope * uForm;
    c.yz = vec2(c.y * cos(an) - c.z * sin(an), c.y * sin(an) + c.z * cos(an));
    c.x *= 1.0 - 0.1 * uForm * (0.5 - 0.5 * ridge);
    float sheen = pow(0.5 + 0.5 * sin(gu * TAU + 0.9), 3.0 - 1.5 * uSoft) * (0.55 + 0.45 * dot(gd, Ld));
    emit += uForm * 0.06 * sheen * (1.0 + 1.6 * uChord + 0.9 * uPulse);
`,
  create(THREE) {
    const u = v => ({ value: v }), P = {};
    const U = { uFlute: u(new THREE.Vector4(1, 0, 5, 0)), uAmp: u(0.03), uOrbs: u(Array.from({ length: 4 }, () => new THREE.Vector4())) };
    return { uniforms: U, update(S) {
      const e = S.ease, t = S.flowT, cv = S.cv;
      const ang = e(P, 'ang', (cv[8] - 0.5) * 1.8, 1.2) + 0.12 * Math.sin(t * 0.02), z = e(P, 'z', 3.2 + 3.6 * cv[9], 1.5);
      if (P.ph === undefined) P.ph = 0;
      P.ph += S.real * S.fs.speed * S.motion * 0.03 * (1 + 1.5 * S.ten);
      U.uFlute.value.set(Math.cos(ang), Math.sin(ang), z, P.ph);
      const clear = S.dw * Math.exp(-S.ds / 2.2);
      U.uAmp.value = e(P, 'amp', 1.25 / (TAU * z) * (1 + 0.7 * S.pulse + 0.5 * S.ten) * (1 - 0.85 * clear), 0.05);
      const w = 0.5 * Math.max(1, S.aspect), O = U.uOrbs.value, k = S.portrait ? 0.7 : 1;
      O[0].set(S.cx + 0.25 * w * Math.sin(t * 0.041), S.cy + 0.16 * Math.sin(t * 0.057 + 1.0), (0.2 + 0.03 * S.pulse + 0.06 * S.ten) * k, 1);
      O[1].set(0.7 * w * Math.sin(t * 0.029 + 2.0), 0.3 * Math.sin(t * 0.043 + 4.0), (0.15 + 0.06 * S.crack) * k, 0.85);
      O[2].set(0.8 * w * Math.sin(t * 0.023 + 5.0), 0.35 * Math.cos(t * 0.031 + 0.5), 0.26 * k, 0.7);
      O[3].set(0.6 * w * Math.cos(t * 0.037 + 1.0), 0.3 * Math.sin(t * 0.049 + 3.0), 0.11 * k, 0.9);
    } };
  },
};

// ---------------------------------------------------------------------
// The Nave: the Tape Cathedral, made again in this way. Rounded arches of
// colour, one inside another toward a window of light at the far end;
// the eye glides down it. The window turns once a bar, as the plate did.
//   kick    the glide lurches forward, and the ring runs out down the nave
//   strike  a tremor goes round every arch
//   build   the glide quickens and the window grows; the breath holds it
const nave = {
  id: 'nave', name: 'Tape Cathedral (the nave)', fore: 0, ring: 0.8, wander: 0.45,
  decl: `uniform vec4 uNave;
uniform float uPlate;
`,
  warp: `
`,
  form: `
    vec2 a = sp - uCentre;
    a.x *= uNave.z;
    // Round above, flatter below: an arch and its floor, with no corner.
    float d = length(vec2(a.x, a.y > 0.0 ? a.y : a.y * 1.7));
    float th = atan(a.y, a.x);
    float z = log(max(d, 0.015)) * uNave.x - uNave.y + uNave.w * sin(th * 9.0 + uT * 5.0);
    float rib = pow(0.5 + 0.5 * sin(z * TAU), 0.8 + 1.2 * (1.0 - uSoft));
    float far = smoothstep(0.02, 0.24, d);
    vec3 tone = lmix(uTone[1], uTone[2], 0.5 + 0.5 * sin(z * 3.14159 + 0.5));
    tone = lmix(tone, uTone[3], 0.3 * (0.5 + 0.5 * cos(th - uLightAz)));
    c = lmix(c, uTone[0], uForm * 0.4 * (1.0 - rib) * far);
    c = lmix(c, tone, uForm * 0.62 * rib * far);
    emit += uForm * 0.05 * rib * far * (0.5 + 0.5 * cos(th - uLightAz));
    // The window at the far end, turning, and its light along the floor.
    float win = exp(-sq(d / (0.075 + 0.05 * uTen + 0.03 * uSoft)));
    float rose = 0.65 + 0.35 * sin(6.0 * th + uPlate);
    c = lmix(c, uTone[3], uForm * 0.9 * win);
    emit += uForm * win * rose * (0.22 + 0.5 * uBreath + 0.3 * uChord + 0.3 * uHeat);
    float fl = smoothstep(0.0, -0.3, a.y) * exp(-sq(a.x / (0.08 + 0.5 * max(-a.y, 0.0))));
    c = lmix(c, mix(uTone[1], uTone[3], 0.6), uForm * 0.3 * fl * (0.6 + 0.4 * rib));
    emit += uForm * 0.06 * fl;
`,
  create(THREE) {
    const u = v => ({ value: v }), P = { travel: 0 };
    const U = { uNave: u(new THREE.Vector4(2, 0, 1.1, 0)), uPlate: u(0) };
    return { uniforms: U, update(S) {
      const e = S.ease, fs = S.fs;
      let go = S.real * fs.speed * S.motion * (1 - 0.92 * S.breath) * S.pace * (0.1 + 0.3 * S.ten + 0.12 * S.F.peak);
      // (A kick's lurch, by its age: the same however many frames it is drawn in.)
      if (!S.red) for (let i = 0; i < 3; i++) { const k = S.picks.kick[i]; if (k && k.a0 !== undefined && k.age >= k.a0) go += 0.07 * k.v * S.live * (Math.exp(-k.a0 / 0.16) - Math.exp(-k.age / 0.16)); }
      P.travel += go;
      U.uNave.value.set(e(P, 'k', 1.1 + 0.7 * S.cv[8], 1.5), P.travel, S.portrait ? 1.5 : 1.1, S.red ? 0 : 0.06 * S.X.springRing);
      U.uPlate.value = fs.barF * TAU;
    } };
  },
};

// ---------------------------------------------------------------------
// Zion: Zion Orbital, made again in this way. Two ranks of tall shapes in
// mist, light pouring through the slits between them, and one doorway of
// warm light far ahead that everything is staged against. Nothing here is
// a tower with an edge: the ranks are soft bands of the shadow's colour.
//   kick    the light through the slits beats, and the glide leans forward
//   chord   the slits fill
//   build   the doorway grows and the mist lights; the return opens it wide
const zion = {
  id: 'zion', name: 'Zion Orbital (the doorway)', fore: 0.45, ring: 0.5, wander: 0.45,
  decl: `uniform vec4 uZi;
uniform float uDoor;
`,
  warp: `
`,
  form: `
    vec2 a = sp - uCentre;
    float ax = abs(a.x) + 0.03, zz = 1.0 / ax;
    float pv = sin((zz * uZi.y - uZi.x) * TAU + (a.x > 0.0 ? 0.0 : 2.0));
    // (An edge is as wide on the glass far down the hall as it is near:
    // the ranks go into the mist and never to a hard line.)
    float pw = max(0.3 + 0.55 * uSoft, TAU * uZi.y * zz * zz * (0.012 + 0.02 * uSoft));
    float pillar = smoothstep(-pw, pw, pv);
    float far = smoothstep(0.04, 0.26, ax);
    // They stand between two lines that meet at the doorway.
    float hgt = uZi.z * ax, sw = 0.05 + 0.5 * hgt * (0.3 + uSoft);
    float tall = smoothstep(hgt + sw, hgt - sw, a.y) * smoothstep(-0.62 * hgt - sw, -0.38 * hgt, a.y);
    float body = pillar * tall * far * uForm;
    vec3 stone = lmix(uTone[4], uTone[0], 0.5 + 0.5 * sin(zz * 1.3 + a.y * 3.0));
    c = lmix(c, stone, 0.78 * body);
    // Light through the slits, pouring across toward the eye.
    float slit = (1.0 - pillar) * far * smoothstep(hgt * 1.25 + 0.12, 0.0, abs(a.y + 0.1 * hgt));
    c = lmix(c, mix(uTone[1], uTone[3], 0.35), uForm * 0.3 * slit);
    emit += uForm * 0.07 * slit * (0.4 + uChord + 0.7 * uPulse);
    // The doorway, and the mist it lights.
    vec2 dv = a / vec2(0.055 + 0.035 * uDoor, 0.13 + 0.07 * uDoor);
    float door = exp(-dot(dv, dv)), mist = exp(-sq(length(a * vec2(1.0, 1.8)) / (0.34 + 0.22 * uDoor)));
    c = lmix(c, uTone[3], uForm * min(1.0, 0.95 * door + 0.22 * mist * uZi.w));
    emit += uForm * (0.45 * door * (0.5 + uDoor) + 0.07 * mist * uZi.w);
    dustK *= 1.0 - 0.5 * body;
`,
  create(THREE) {
    const u = v => ({ value: v }), P = { travel: 0 };
    const U = { uZi: u(new THREE.Vector4(0, 0.45, 1.6, 1)), uDoor: u(0) };
    return { uniforms: U, update(S) {
      const e = S.ease, fs = S.fs;
      let go = S.real * fs.speed * S.motion * (1 - 0.92 * S.breath) * S.pace * (0.05 + 0.12 * S.ten + 0.05 * S.F.peak);
      if (!S.red) for (let i = 0; i < 3; i++) { const k = S.picks.kick[i]; if (k && k.a0 !== undefined && k.age >= k.a0) go += 0.03 * k.v * S.live * (Math.exp(-k.a0 / 0.2) - Math.exp(-k.age / 0.2)); }
      P.travel += go;
      U.uZi.value.set(P.travel, e(P, 'k', 0.3 + 0.16 * S.cv[8], 1.5), e(P, 'h', (0.5 + 0.35 * S.cv[9]) * (S.portrait ? 2.2 : 1), 0.8), e(P, 'mist', 0.7 + 0.5 * S.cv[10] + 0.4 * S.ten, 0.5));
      U.uDoor.value = e(P, 'door', 0.25 + 0.7 * S.ten + 0.4 * S.breath + 0.9 * S.dw * Math.exp(-S.ds / 2.5) + 0.1 * S.pulse, 0.12);
    } };
  },
};

// ---------------------------------------------------------------------
// The Ferrofluid: the Monolith, made again in this way, and seen from
// above. One body of dark liquid metal on the field; the music raises a
// lattice of rounded peaks on it (a ferrofluid's crown), each lit on the
// side the light is; its outline swells into soft lobes; the field's
// tones slide over it as a sheen, and two soft sheets of light turn
// about it. Nothing on it comes to a point.
//   kick    the peaks rise at once and sink back, and the outline swells
//   hats    a finer ripple on the outline flickers
//   bass    a held note swells the body
//   build   the body draws in and the peaks stand; the breath smooths it
//           to a drop of liquid; the return throws them up
const ferro = {
  id: 'ferro', name: 'Ferrofluid', fore: 0.9, ring: 0.7, wander: 0.8,
  decl: `uniform vec4 uFe;
uniform vec4 uFn;
uniform vec2 uBeam;
float peaks(vec2 v){ return (sin(v.x) + sin(-0.5 * v.x + 0.866 * v.y) + sin(-0.5 * v.x - 0.866 * v.y)) * 0.3333; }
`,
  warp: `
`,
  form: `
    vec2 d = sp - uCentre;
    float r = length(d), th = atan(d.y, d.x);
    float nd = (0.5 + 0.5 * sin(uFn.x * th + uFn.z)) * (0.65 + 0.35 * sin(uFn.y * th - 1.7 * uFn.z + 1.0));
    float R = uFe.x * (1.0 + uFe.w * sin(2.0 * th + uT * 0.07) + 0.6 * uFe.w * sin(3.0 * th - uT * 0.05 + 1.0) + 0.16 * uFe.y * nd + uFn.w * (0.5 + 0.5 * sin(2.0 * uFn.x * th - uFn.z)));
    float ew = 0.03 + 0.07 * uSoft;
    float body = smoothstep(R + ew, R - ew, r) * uForm;
    float rr = r / max(R, 1e-3);
    // The sheets of light that turn about it (behind it).
    float bx = 44.0 - 22.0 * uSoft;
    float beam = (pow(max(0.0, cos(th - uBeam.x)), bx) + 0.7 * pow(max(0.0, cos(th - uBeam.y)), bx)) * exp(-r * 1.3) * uForm;
    c = lmix(c, mix(uTone[1], uTone[3], 0.4), min(1.0, 0.3 * beam * (0.4 + uChord)));
    emit += 0.05 * beam * (0.3 + uChord);
    // A liquid's sheen: the field's own tones sliding over it.
    vec2 dn = d / max(uFe.x, 1e-3);
    // (A drop, lighter on the side the light is and where the field's colour slides over it.)
    float sheen = smoothstep(-1.2, 1.2, dot(dn, Ld) + 0.35 * sin(1.3 * dn.x - 0.9 * dn.y + uFe.z));
    vec3 metal = lmix(vec3(uTone[4].x * 0.62, uTone[4].yz), uTone[0], sheen);
    metal = lmix(metal, uTone[2], 0.28 * sheen * sheen);
    // The crown: a lattice of rounded peaks, turning slowly, lit from one side.
    vec2 cr = vec2(cos(uFn.z), sin(uFn.z));
    vec2 pk = vec2(cr.x * dn.x + cr.y * dn.y, -cr.y * dn.x + cr.x * dn.y) * uFn.x;
    vec2 Lp = vec2(cr.x * Ld.x + cr.y * Ld.y, -cr.y * Ld.x + cr.x * Ld.y);
    float h0 = peaks(pk), h1 = peaks(pk + Lp * 0.8);
    float up = uFe.y * (1.0 - 0.6 * rr * rr);
    float lit = clamp((h1 - h0) * 1.4, -1.0, 1.0) * up, tip = smoothstep(0.1, 1.0, h0) * up;
    metal = lmix(metal, mix(uTone[1], uTone[3], 0.5), clamp(0.6 * max(lit, 0.0) + 0.22 * tip, 0.0, 0.6));
    metal.x *= 1.0 - 0.12 * max(-lit, 0.0);
    c = mix(c, metal, 0.94 * body);
    float rim = exp(-sq((r - R) / (2.0 * ew))) * uForm * (0.3 + 0.7 * sq(0.5 + 0.5 * cos(th - uLightAz)));
    c = lmix(c, uTone[3], 0.45 * rim);
    emit = emit * (1.0 - body) + rim * (0.08 + 0.2 * uPulse + 0.15 * uTen) + body * 0.1 * tip * max(lit, 0.0);
    dustK *= 1.0 - body;
`,
  create(THREE) {
    const u = v => ({ value: v }), P = { n: null };
    const U = { uFe: u(new THREE.Vector4(0.25, 0.1, 0, 0.05)), uFn: u(new THREE.Vector4(7, 3, 0, 0)), uBeam: u(new THREE.Vector2()) };
    return { uniforms: U, update(S) {
      const e = S.ease, ten = S.ten;
      if (this.fresh || !P.n) { P.n = 1; P.n1 = 5 + Math.floor(S.hh(Math.floor(S.fs.barF / 16), 84) * 3); P.n2 = 2 + Math.floor(S.hh(Math.floor(S.fs.barF / 16), 85) * 3); }
      const thrown = S.dw * Math.exp(-S.ds / 2), calm = 1 - 0.9 * S.breath;
      let hat = 0;
      for (let i = 0; i < 4; i++) { const h = S.picks.hat[i]; if (h) hat += h.v * Math.exp(-h.age / 0.08); }
      U.uFe.value.set(e(P, 'sz', (0.26 + 0.08 * S.cv[8]) * (1 + 0.14 * S.pose.deep - 0.18 * ten + 0.15 * thrown + 0.05 * S.pulse) * (S.portrait ? 0.75 : 1), 0.12),
        e(P, 'amp', Math.min(1, 0.22 + 0.7 * S.pulse + 0.5 * ten + 0.6 * thrown + 0.15 * S.F.peak) * calm * (S.red ? 0.4 : 1), 0.045), S.orb * 0.3, (0.05 + 0.04 * S.pose.deep) * calm);
      U.uFn.value.set(P.n1, P.n2, S.orb * 0.04, e(P, 'fine', Math.min(0.1, 0.06 * hat * S.live) * calm, 0.03));
      U.uBeam.value.set(S.lightAz, S.lightAz + 2.3 + 0.07 * S.orb);
    } };
  },
};

export const SCENES = [lens, mirage, canopy, bloom, veils, glass, nave, zion, ferro];
