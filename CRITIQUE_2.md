# Keep the Tide. Fix the crest and the first 150 milliseconds.

> **Of a world that was removed on 2027-01-02 (`VISUALIZER_SPEC.md`, section 15). Kept as the record.**

Second review of `visualizer` at `a368ea4`, focused on Gravity Well (tide) in Chrome at HIGH. Source paths below are relative to `panel/static/viz/`. “Tide” means `worlds/08c_gravity_tide.js`.

**This is the first Well I'd keep working on.** You can read the scale of the hole against the foreground, follow flecks across the surface, and see the music make a dent in something. The slit at the fake return is particularly good. It briefly frames the hole in the valley between two shoulders. Keep that moment, the darkness, the direct high-resolution view, the age-based attacks and the row catch Eli likes. Leave the other worlds alone for this pass.

Two things need separate fixes. There are visible breaks in the surface. There are also changes large enough to look like skipped frames even when every frame arrives on time. A real GPU stall can compound both. Keep HIGH as the reference throughout.

## What I reproduced

I ran the repo's muted Chrome harness on SwiftShader, then tried three diagnostic shader changes in a temporary copy. I also replayed the director and Tide update in Node. The existing `node web/test/viz-time.mjs` passes. It checks event timing, which is different from checking the surface the events drive. I have no Mac GPU trace or capture of Eli's exact frame. These are reproducible candidates for what he saw.

For quick comparisons I used 864×486, HIGH, Clear, dubstep and eight frames of history. For example, from the repo root:

```sh
FRAMES=10 scripts/viz-shot.sh /tmp/tide-ledge.png \
  'world=gravity_tide&preset=dubstep&look=0&tier=2&bar=32.15&frames=8' 864,486
```

| Fixture bar | Look here |
|---|---|
| 16.30 | The ordinary groove. Follow the top of the near fold across the left third, then inspect the texture on its face. |
| 31.97 | The fold has risen almost level across the screen and occludes the bottom of the hole. This is a good stress case for grazing rays. |
| 32.00 | The center bites downward and the brightest part of the rim changes sides. |
| 32.05 | A thin dark crease appears at the bottom of the new central dent. |
| **32.15** | **Best repro.** A shelf runs behind the two shoulders, roughly from x=220 to 660 near y=250–280. Look for the flat left section, slanted right edge and dark cuts where the swells overlap. |
| 44.08 | The fake opens a rounded notch. Preserve that silhouette as a control. Then step through the real release at 44.5. |

These are independent short runs. For motion, start the harness at 31.75 with its normal 90-frame history and use `.` to step continuously across 32. Repeat from 43.85 through 44.5. Also run live with `play=1`, no fixed `hz`, for performance. Don't compare callback timing from a held or software-rendered run with laptop playback.

## 1. The surface shows three different kinds of edge

### A. The ledge and the dark crease

This is a full-screen ray intersection shader. Adding mesh subdivisions or enabling the old scene's MSAA won't change its shape. The interesting boundary is between different answers to “where did this ray first touch water?”

In Tide lines 270–348 the shader searches a slanted strip around the fold. It stops at the undeformed plane, accepts a hit at the strip entrance if already inside, and otherwise falls back to a separate basin approximation. Then it selects front or bent far surface. Meanwhile `nearH` includes expanding circular waves whose support moves outside that strip, and a trough that can go below the plane. Even the fallback can be lit with `nearH` normals in `shade`. A crest can be visible in the light where it has no corresponding depth.

**What the experiments ruled out at 32.15**

* Increasing just the five final bisections to twelve made the near flecks noticeably smoother. The shelf and cuts stayed.
* Keeping twelve refinements and adding three world units to the search half-width exposed fresh gaps and stair steps along the outline. The same coarse sample count now covers a longer interval. More refinement cannot recover a first crossing that was skipped.
* Coloring the `front` mask and marking hits within 0.03 of the strip's far boundary showed the front mask above the central shelf. The far-boundary marker did not trace the central cut either. Don't just feather either mask. The exact source of that cut is still open.

**Next experiment, before optimizing.** Add a harness-only view of hit distance, first-hit branch (entry, bracket, grazing recovery, basin, far), signed surface residual, and normal. Give each its own display. Freeze the same frame and turn off just the return wave, just the kick displacement, then just directional shading. Compare a small crop with an expensive reference that samples densely, includes negative troughs and finds the nearest crossing. Follow one column through the crest over ten frames. A depth jump absent from the reference implicates the search. A continuous depth with a brightness seam implicates shading. A real silhouette in both calls for coverage filtering.

**Repair in this order.**

1. Define one continuous height and slope for the basin, fold and nearby displacement. Blend to the cheap distant approximation over a finite overlap with matching slopes. Give the traveling wave explicit bounds. Either intersect it where it can change the silhouette, or smoothly hand it off to a lighting ripple before it leaves the modeled area. Keep the wave traveling.
2. Bound the search using the actual height range including negative displacement. The current `maxH` adds a fixed 0.3 even when several positive ridges can overlap. Keep grazing probes inside the valid interval and verify a sign bracket before refining. The current `tm ± hstep` can escape it, and `lo = tm - dtm` assumes a positive endpoint. Reject a later root when an earlier crest occludes it.
3. Preserve the bracket's signed endpoint values. Try a safeguarded secant interpolation inside it instead of returning the midpoint of the final bin. Fall back to bisection for a tiny denominator or an unsafe step. Compare against the twelve-refinement crop. This is a promising way to recover the fleck quality without seven more height evaluations per hit.
4. A grazing surface currently darkens via `dot(n,-rd)`, then the shader switches surfaces. Darkening the front can leave a black hairline against a bright background. Estimate coverage from the minimum signed clearance across a pixel and composite front over the underlying color only in the narrow ambiguous band. Use a second subpixel ray only there if the estimate fails. Keep interior flecks sharp.

### B. A genuinely angular shape is drawn on purpose

The snare fan at lines 195–205 has two straight sides. Its half-width is `0.14 + 0.42 * max(along, 0)` and the lit lip follows `abs(across) - hw`. Softness broadens that lip while leaving the geometry straight. If Eli sees a pair of diagonals that opens on the backbeat, solo this before touching the ray solver.

Try a curved opening like two fingers drawing apart wet pigment. Bend the centerline with the local current. Use a rounded root, a swelling middle and a tip that rolls back into the fold. Drive the opening with the same snare age and side as today. Use a smooth union where openings overlap. A/B the same snare at bar 16.25 and 40, 90 and 180 ms later with the lip alone, then with full shading. Keep the speed of the gesture.

### C. Flecks turn into little bars and steps

At 44.08 some large foreground flecks look stacked in horizontal slices. The bisection experiment at 32.15 also exposed how sensitive the texture is to hit precision. Five halvings after twelve uniform steps leave a depth bin of up to **search interval / 384** on the ordinary bracket path. That bin stays the same size as screen resolution rises. Adjacent pixels may share a depth, then jump together. Since the shader derives texture gradients from those hits, mip selection can amplify the jump.

After improving depth, inspect mip level in false color. Lines 172–177 shear the sample position by flow but supply gradients of the original angle and log radius. Transform the gradients through the same flow Jacobian before applying S0, M1 and M2. Keep the angle seam correction. Avoid borrowing derivatives across unrelated surfaces. Blend the hard fleck ID switch at `a1.r > 0.08` if isolated glints still pop. A global blur would squander the improvement.

## 2. A jump is already authored into the return

I sampled the live JS uniforms one frame before and exactly on each return. To reproduce, initialize Tide with FIXTURE.seed, HIGH, landscape, standby zero and default knobs. Use the same director and world, run i from −240 through 12 for each bar b in [32, 44.5], calling `director.frame(b*240/124+i/60, true, 1/60, {})` and `world.update(fs, 1/60)`. Rounded values below are shader inputs, independent of GPU speed.

| Uniform | Main return, bar 32 | Small return after fake, bar 44.5 |
|---|---:|---:|
| Fold amplitude | 1.422 → 1.251 | **1.571 → 0.966** |
| Lens strength | 1.400 → 1.000 | 1.389 → 1.000 |
| Gain | 0.750 → 1.000 | 0.800 → 1.000 |
| Rim strength | 1.420 → 0.820 | 1.303 → 0.545 |
| Light azimuth, radians | **9.983 → 6.794** | 2.871 → 2.877 |

The small return loses **39% of its fold height in one frame**. The main return swings the surface light by about half a turn. In addition, a new kick starts at full negative displacement while anticipation disappears. The traveling return wave itself starts at zero. This explains why the transition can feel like a cut even before measuring Chrome. The `steady` flag stabilizes shared optics but leaves these local changes intact.

The mismatch is in the handoff. The build approaches a height between `edge` and `mid`. The release starts from `edge` weighted by `dropW`. A fake holds tension near maximum even for a small return whose weight is only 0.45. At the nominal fake, check the jump from the small build's 0.5 tension to the hold's 0.9 as well.

**Let the kick own the first frame.** Give it an immediate local highlight and carry the anticipatory indentation into the attack. Reach full displacement over roughly 25–45 ms. Derive the release's starting pose from the resolved pre-return state, including the fake, and use drop weight for the subsequent force. Relax the fold over roughly 120–220 ms with continuous position and slope. Let the lens unwind over 150–250 ms. Turn the light along a continuous angular path while retaining a local chord accent. Keep a narrow highlight on the receding crest so the eye can track where the material went. These are starting values for comparison.

Use absolute event age so dropped frames, warped tempo and late joins agree. Keep the score timing tests. Add samples at −1 ms, 0 and +1 ms around 32, 44 and 44.5 for pose continuity, plus 30/60/120 Hz and a skipped frame. Keep immediate attack visibility as a separate assertion. Don't smooth the clock or delay the downbeat.

## 3. Catch the expensive frame on the Mac

The current stats are useful for sustained load. They can miss exactly this complaint. `engine.js` rotates timer groups and averages results, the governor needs two bad two-second windows, and tier changes wait until outside the return window. A handful of awful frames can leave the tier and median looking excellent. HIGH shades up to 2.8 million view pixels. A wider active fold, more grazing misses and more live kick terms can all raise work on the same frame.

1. **Add a short local trace.** Buffer two seconds before and three after each return or long interval. Save frame ID, heard time, actual callback interval, estimated cadence, CPU submission time, tier, dimensions, field steps, active kick count and fold height. Tag delayed GPU queries with the originating frame ID. During repeated runs pin one timer group per run, starting with view. Keep disjoint and unavailable data marked missing. Include stalls above 250 ms. Show the worst five intervals with their bars locally. No recording or private content.
2. **Repeat the same passage at locked HIGH in Chrome.** Run 16–18, 31–33 and 43–45 at the same viewport. Compare Clear with raw, field off, then a diagnostic flat-shaded surface retaining intersections, then an analytic plane retaining material. Add an anisotropy 8/2/1 sweep. The Detail slider changes weighting and still executes texture reads. It is a poor substitute for a real bypass. Compare the fixture with the full panel. If GPU timings are unavailable, use Chrome's Performance frame track and the same bypasses.
3. **Act on the result.** If view time spikes, precompute per-kick age factors in JS, reuse height and slope for normals, and reject regions outside a ripple's useful support. A grazing miss can run 12 coarse samples plus eight probes, with up to four kicks evaluated at each, before shading. If texture cost dominates, reduce anisotropy or the finest octave only where the footprint makes it invisible. If field steps climb from one to three after a miss, test bounded catch-up with elapsed-time decay and conserved deposits. If CPU or presentation stalls dominate, inspect the main-thread trace before changing the shader.
4. **Keep output resolution steady through the hit.** Avoid reallocating targets or compiling variants at the return. If measurements still demand headroom, use the existing forecast to ease down a proven expensive secondary effect beforehand and restore it afterward. Preserve crest accuracy, kick timing and the main fleck layer. A clean trace with a visible jump sends us back to choreography.

## What would convince me

Deliver one continuous before/after loop of 31.75–32.75 and one of 43.85–44.85, plus a full-resolution crop of the shelf and a backbeat. Same seed, history, look and dimensions. Inspect the crest at normal speed and frame by frame. The surface should part, overlap and rejoin without a ruler edge, a dark stitch or crawling rows. The fake should still feel withheld. The real return should still land immediately.

For ten warm returns on the Mac, report actual cadence and resolution, worst interval, consecutive misses and count above 1.5× cadence inside each return window versus ordinary groove. Aim for no consecutive misses and under 1% late frames across the combined windows at the selected sustainable cadence. Report 60 and 120 Hz separately if available. Agent browser runs stay muted with both repository flags. Software captures establish appearance only.

**Order of work:** capture the current trace, fix the discontinuous release, isolate the ledge with the depth reference, improve intersection precision, round the snare, then optimize whichever pass the trace identifies. Keep the composition. The strongest thing about this version is that the foreground finally feels like something the music can touch.
