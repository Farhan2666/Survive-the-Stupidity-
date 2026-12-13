## v0.5.7-alpha / Android version gate fix
- CI run 49132057753 passed core tests, desktop build, ARM native compilation and v2/v3 signature checks. The APK badging reported versionCode 14 and versionName 0.5.7-alpha, but CI still expected 13/0.5.6-alpha and stopped before manifest and asset payload checks.
- Use validated Cargo.toml version metadata for expected APK identity, filenames, recorded build identity and stable prerelease tag/title. Preserve all signature, icon, SDK, manifest, permission and embedded asset checks. Keep ephemeral builds internal; main remains unchanged. New run and device QA pending.

## v0.5.7-alpha / enemy V2 runtime
- Replaced ordinary zombie/runner/brute sprites with mahasiswa/ojol/masyarakat respectively; boss assets, AI, collision, spawn schedule and damage unchanged. Six states use fixed-step motion, actual navigation displacement, locked swing facing, hit cues and a capped 64 non-interactive death visuals (1.4s). Contact damage remains continuous as before; swings are visual, not a new hit-frame damage rule.
- Build verifies V2 ZIP and per-atlas hashes, frame metadata and exact reversible 2x2 pixel reduction; 18 shared nearest-filtered 64px-cell textures reduce raw RGBA cost to ~25 MiB. APK verifier requires all 18 in both native ABIs; old zombie art remains archived only. Tests added; CI/APK and device visual/FPS validation pending.

## Asset division / enemy-animation-v2
- Archived V2 (7,225,078 bytes, 27 entries) as nine ordered Git blobs with archive SHA-256 and per-part Git hashes. Three enemy types, 18 RGBA atlases, 1,584 frame slots (1,272 additional), 8 directions, 128x128 cells, anchor (64,120). Original V1 walks retained byte-for-byte. Idle/run/attack/hurt/death derived through pixel-grid retargeting and articulated arm drawing; technical local checks passed, not independently hand-painted or visually validated in-game. No runtime, gameplay or APK changes. Restore via `python tools/restore_new_asset_packs.py --output restored_assets`.

## Asset division / enemy-walk-v1
- Archived the original STS_Enemy_Asset_Pack_V1.zip (2,080,381 bytes; 10 entries). Local ZIP CRC, three 1664x1024 RGBA atlases and per-atlas manifest SHA-256 checks passed. Each enemy (mahasiswa, ojol, masyarakat) has 13 walk cells per direction, 8 directions, 104 cells per type, 312 total. Cell size 128x128, foot anchor (64,120), proposed 12 FPS. Walking draft only: no independently authored idle/run/attack/hurt/death; visual motion quality and runtime integration pending. No gameplay, existing character assets, collision, signing or APK changes.

# v0.5.6-alpha / portrait ultimate and floating HUD
- Split weapon/passive HUD, blue XP, purple meter, character portrait ultimate buttons and floating joystick with fixed mode option; preserved combat and map. Added control settings migration and geometry regressions. CI and physical Android QA pending.


## Open Arena XL runtime pass
- Integrated verified V2 map: 5200x3600, 92 tiles, 917 placements, 63 collision footprints. Ground atlas culling, depth merge with actors, translucent foreground props near player, swept dash/movement collision, bounded enemy detours and safe spawns. No weapon balance changes; projectiles remain independent of scenery. Added footprint and chase regression tests and both-ABI APK payload checks for new map/VFX assets. Runtime code only; CI, device visuals/FPS and playability pending.

## Shared VFX runtime pass
- Build validates and embeds all 12 new VFX sheets. Shared star, chain, aura layers, meteor fall/blast and drone hover/fire/shot/impact now use simulation clocks and events; primary weapon art unchanged. CI and device visual review pending. Open arena integration next.
## Asset division / shared-vfx-open-arena-01
- Archived Shared Skill VFX V1, Environment V1 and Open Arena V2; 216 unique VFX frames, 175 V1 assets, 211 V2 assets. Reconstruct and verify with `python tools/restore_new_asset_packs.py --output restored_assets`. Asset-only delivery; runtime integration, collision, XL pacing, visual and Android QA pending.

# v0.5.5-alpha / android-install-security-01
- Modernized sideload target API 29 to 34 and retained package ID/ABI/min SDK. Added explicit non-debuggable/no-cleartext application attributes, zero-permission and component policy, v2/v3 signing checks and provenance reports. Restricted public release to persistent signing; labeled ephemeral development artifacts internal-only. CI and device verification pending; no gameplay or art changes.

# Avatar-motion-polish-02
- Integrated polished 15-frame directional walk generation with exact pixel QA and matching renderer counts. Golden assets unchanged. Android CI and physical device review pending.

- UI follow-up: fixed missing closing brace in control editor action helper after CI 49096516020 failed; no gameplay or asset changes. New CI pending.

# v0.5.4-alpha / survivors-ui-01
- Confirmed previous Android CI 49092859831 passed.
- Reworked roster, HUD, level-up, end screen and shared UI chrome; 12 ranked build slots with original combat sprites and distinct passive pictograms. Added pause/resume; moved sound and control editing to pause. Preserved core simulation and touch geometry.
- Added HUD geometry and upgrade-slot tests. New CI and visual/device QA pending.

# v0.5.4-alpha / rear-direction-02
- Improved four rear diagonal walk cycles for Bang Migas and Si Traktor using original rear/profile pixels and inverse sampling.
- Added exhaustive 40-direction frame mapping regression and all-five atlas CI artifact; corrected audio range syntax and version filenames.
- CI and device QA pending. Derived rear art is not hand-authored.

# v0.5.3-alpha / combat-audio-01
- Added ten distinct launch/impact WAV pairs, explicit Art-mask routing, bounded and rotating playback, and generation/mapping checks; existing UI, music, generic fallback and settings preserved.
- Build and device audio review pending. No changes to gameplay balance or player locomotion.

# v0.5.2-alpha / directional-walk-draft-01
- Confirmed v0.5.1 CI 49087160635 passed.
- Added reproducible 8-direction, 16-frame draft walk rigs for Mas Pisang, Bang Migas and Si Traktor from verified original pose pixels, preserving portraits and original two walk sheets. Missing directions are explicitly derived drafts; no claim of hand-authored cycles.
- Integrated all five runtime textures, mapping tests, CI art artifact and existing APK byte verification; bumped version. CI and visual/device review pending.

## v0.5.1-alpha / combat-art-02
- Confirmed v0.5.0 gameplay/desktop/Android CI 49083364338 passed.
- Added fourteen deterministic RGBA pixel atlases for missing objects and distinct character-specific impacts; integrated using nearest sampling and fixed-step ages. Existing original palm, paper and banana projectiles preserved.
- Added generated payload checks for both Android architectures and corrected outdated APK version naming. CI and actual device visual/audio QA pending.

## v0.5.0-alpha / combat-objects-01
- Themed projectile, persistent area, summon, orbit and chain mechanics. Four shared evolutions. Interim old art, new tests pending CI.

## v0.4.2-alpha / archive-boss-01 — 2026-12-13
- Confirmed v0.4.1 CI and signed Android artifact.
- Added three permanent talent tracks, six achievements, V1-to-V2 profile migration and touch archive UI.
- Added boss tiers, three distinct fixed-target hazard patterns, enrage and global boss health bar.
- Added six regression tests. New CI/device QA pending; original art and sound preserved.

## v0.4.1-alpha / orientation-mastery-01 — 2026-12-13
- Fixed previous failed core compile (duplicate Cues derives; restored Game Clone/Debug).
- Corrected Macroquad world camera Y orientation, edge clamping and dash facing; added camera/dash regression tests.
- Added feet-based actor sorting, touch skill progress rings, versioned persisted run profile and reward UI with Mastery and Meme Points earned.
- New tests and APK verification pending; original art/audio preserved and main unchanged.

# Changelog
## v0.4.0-alpha / world-audio-01 — 2026-12-13
- Confirmed previous Android and original audio generator CI passed.
- Added actual runtime original world sprites (30), decorated arena, pickup, weapon/skill art and animated VFX presentation; three incomplete characters now display original static avatars.
- Integrated native BGM and 11 event-driven cues with persisted separate volumes, cue regression tests and APK audio/art checks.
- New compile, native packaging and physical QA pending. No claim of complete directional art or final sound quality.
## v0.3.0-alpha / audio-prep-01 — 2026-12-13
- Confirmed art-01 asset audit, headless tests and desktop build passed; Android still in progress.
- Added original 15-second loop and eleven event cue compositions rendered to deterministic PCM WAVs. Independent audio preview CI checks file validity and reproducibility; no runtime integration yet.
- Preserve active Android workflow and original art. Listening and device QA pending.
## v0.3.0-alpha / art-01 — 2026-12-13
- Connected five original portraits and two verified eight-direction walk sheets, using original PNGs, nearest sampling and source frame timing/anchor.
- Added build-time archive and frame validation, three pure mapping tests, and exact embedded PNG checks in both Android libraries.
- No full client/Android/device validation at authoring; remaining player, enemy/stage art and audio pending.
## v0.3.0-alpha / controls-02 — 2026-12-13
- Added durable control settings with versioned validation, atomic replacement, platform-specific private paths and two regression tests.
- Added CI-verified archive metadata catalogue and filtered Gemoy/Lurus audit for actual sprite integration.
- Device and new CI validation pending; no runtime sprite/audio integration claimed.
## v0.3.0-alpha / controls-01 — 2026-12-13
- Added movable/resizable session control layout, in-game editor and geometry tests.
- Added canonical checkpoint documents and selective asset index tool. Existing archives untouched.
- Previous CI successful; new CI and device validation pending at authoring.
## Historical v0.3.0 baseline
# Development checkpoint: v0.3.0 — corrected action survival roguelite

Authoritative next development branch: dev/roguelite-core. See DESIGN.md before further changes.
The abandoned dev/inventory-progression branch is retained for history only. It is NOT a basis for future gameplay.
Based on dev/rust-foundation at a9b6bcea05b7be1e95d44723e8c358f48c805246 to preserve the Android SDK fix.

- [x] Restore original STS direction: Epic + Meme, Republic Absurdia, HoloCure / Vampire Survivors style.
- [x] Replace manual combat and inventory loop with five selectable fictional characters and automatic attack profiles.
- [x] Add eight-direction movement, manual dash with cooldown/invulnerability, manual charge-based ultimate.
- [x] Implement timer-driven horde spawning, scaling, boss telegraphs and four scheduled boss encounters.
- [x] Implement XP gems, magnet pickup and paused, distinct three-choice upgrade offers with sequential level-ups.
- [x] Implement ranked build and prototype weapon evolution, Stupidity Meter and three timed random events.
- [x] Implement 20-minute victory gate, defeat/retry, selection and level-up UI with touch and keyboard.
- [x] Add 18 regression tests for corrected core (not executed at authoring).
- [x] Preserve asset archive and the existing Rust + Macroquad Android build pipeline.
- [ ] Confirm corrected core tests, desktop build, Android APK and real-device runtime/performance.
- [ ] Fix any CI failures before main; commit verified Cargo.lock and pin tested toolchain dependencies.
- [ ] Restore original detailed character ability design if recovered; balance prototype values.
- [ ] Implement proper projectile animations, expanded weapons/evolutions, boss patterns, stage art.
- [ ] Implement permanent Mastery, Meme Points, unlocks, outfits, achievements, save, modes and audio.
- [ ] Integrate existing sprite batches and validate full 8-direction animation coverage.
- [ ] Merge corrected branch into main only after required checks.

Old v0.1.0 CI passed ten tests and desktop build; this does NOT validate v0.3.0.
Android first attempt failed due to missing android-29/android.jar; fixed toolchain branch was still running
when this branch was prepared. No APK or real-world 60 FPS claim until verified.


## Asset division / avatar-motion-qa-01
Baseline CI 49092859831 passed. Actual atlas audit found 15 unique of 16 slots in all 24 draft directions. Offline 15-frame retarget candidate and GIF tooling added; 360 unique target cells, Y119 lower bounds. Visual polish pending; no runtime or golden asset change. See AVATAR_MOTION_QA.md.

## Open Arena XL navigation fix
- Replace greedy obstacle corner steering with shared exact visibility-graph distance fields and cached legal waypoint pursuit; respect all five enemy radii, project unreachable boss targets, preserve scenery collision and prevent blocked contact. Expand navigation regression tests; CI/device verification pending.

- Android launcher: custom STS pixel-art icon, packager metadata and APK resource verification.
