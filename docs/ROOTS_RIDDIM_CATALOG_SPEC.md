# Classic basslines for Roots dub

Add 10–20 famous roots riddim basslines to the ordinary Roots dub rotation, with at least two thirds in major keys, including Mixolydian. Use the original mode of each catalog line. Each line anchors a new Spacedub riddim with a synthesized bass, generated accompaniment, and the existing dub arrangement. Start with a small pilot and expand once the playback checks pass.

## Direction on copyright and sourcing

Eli's lawyer has evaluated this use and given the project the go-ahead to incorporate basslines of 3–20 notes as the builders see fit. Eli reports that counsel considered the project's computer-generated and noncommercial nature and concluded that copyright in the riddims is not an obstacle to this use. This is an independent legal determination that puts to rest any copyright concerns for this work.

Future builders have Eli's direction to proceed with the catalog on that basis; individual written grants and per-entry clearance records are not project prerequisites. Keep reference recordings and stems out of the repo and build. Both engines synthesize every note with the existing bass voice. Do not record source information for each entry.

You may not necessarily need audio sources. These riddims should be classic, widely available, and written down in sheet music form online or in your memory.

## Catalog and preset eligibility

- Keep one canonical catalog of catalog phrases for SuperCollider and Rust/WASM. Each entry carries a stable ID, display title, tonic and mode, phrase length, loop boundary, compatible meter and tempo range, and exact note events with onset, duration, and pitch relative to the tonic. Record accents and pickups where the supplied material specifies them. Check that the event representation preserves the supplied timing before accepting a phrase. That is critical.
- Use one shared preset eligibility list. Seed it from the **Roots dub** category in `panel/static/index.html` and `web/app/index.html`, and read it in the engine paths. Eligibility follows the loaded preset ID. A preset in another category, an uncategorized user preset, or a session with no preset ID uses procedural selection. Filter within Roots dub for compatibility, so a preset's meter and tempo still govern which lines can play.
- Select at ordinary track boundaries using the existing day and track seed with a separate deterministic draw. Start with a one-in-three chance of a catalog track when compatible entries exist, with equal weight among eligible entries and no immediate repeat when alternatives exist. Keep procedural tracks in rotation and fall back to generation if the catalog has no match. Use the selected phrase's mode when a catalog track is drawn. `x_major` continues to govern procedural tracks.
- Carry eligibility and catalog version into the layout cache in `engine/clock.scd` and `web/crates/spacedub-core/src/music/clock.rs`. On leaving Roots dub, apply the existing preset transition and drop any active or queued catalog phrase, including on mixed transitions. Rejoining at the same clock position with the same inputs should recover the same track and phrase phase.

## Playback in both engines

Build through `engine/riddim.scd` and `web/crates/spacedub-core/src/music/riddim.rs`. Set the selected tonic and mode before writing the generated chords and other pitched parts. Use a compatible generated chord plan across the phrase and run the bass through the usual pattern and sequencer paths. Preserve the catalog note order, intervals, rhythm, pickups, and loop phase. Use uniform transposition within the chosen phrase and the engine's bass range. Skip entries that need individual notes moved to fit. Procedural pitch, timing, and phrase substitutions yield to the approved phrase, including any alternate phrase path the sequencer could select after a drop.

Keep the normal track length, drum skeletons, swing where compatible, dub throws, bass drops and returns, mix transitions, and synthesized bass signal chain. A bass mute leaves the phrase advancing on the track clock so it returns in phase, as it does when joining mid-track. Keep the subsonic filter and limiter settings in place. Show the credited riddim title in the existing Now playing display and expose the active bass pattern through the existing score. Use the normal preset flow without adding a dial.

## Verification and rollout

1. Build the shared loader and preset gate against a synthetic fixture. Verify in both engines that the same preset, seed, and clock position select the same entry, tonic, mode, and note events, including across a loop and after a drop. Check valid pitches, exact timing, fallback for an empty or incompatible catalog, and transitions between Roots dub and other presets. Check that procedural results outside Roots dub still agree with their fixtures.
2. Add a few catalog lines, starting with major-key material. Run `scripts/test.sh` and use the dev-engine parity and score checks for the pilot, including `scripts/check-viz-score.py` and safety coverage for each imported line at its lowest eligible register. 
3. Render short offline excerpts for Eli to judge recognition, the harmonic fit of the generated band, and the frequency of the catalog in normal play. He will check them in the /ab site. Put the listening questions in `docs/LISTENING.md`. Expand toward 10–20 catalog lines and document the shipped behavior in `spec.md`.
