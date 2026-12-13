# Next: verify corrected v0.5.7-alpha CI run (version gate now derived from Cargo metadata). Check final manifest and all 18 enemy textures in both ABIs, then physical Android install/animation/FPS with Play Protect enabled. Persistent signing remains owner-provisioned; ephemeral APK is internal only.

# Next: verify v0.5.7 enemy V2 build and physical Android gameplay. Mahasiswa appear immediately, ojol from 45s, masyarakat from 120s (existing archetype schedule). Verify all six states, boss preservation, crowded XL paths, APK texture payloads and FPS. Contact swing is cosmetic; no change to damage balance. Do not release before device QA.

# Next: verify v0.5.6 Android CI, HUD and all five ultimate portraits, multitouch, floating/fixed persistence and XL navigation. Do not release before device QA.

# Next task
0. P0 Android install/security: check v0.5.5 Android CI and manifest evidence; owner provisions persistent STS signing secrets per game/BUILD_ANDROID.md. Test exact signed APK on the affected Android phone with Play Protect enabled; if blocked capture warning and audit/appeal. Do not claim acceptance or publish before device QA.
1. Check survivors-ui-01 follow-up Android CI after control editor delimiter fix; visually test new HUD, settings, pause/resume, upgrade and result screen on real landscape APK including touch and customized controls. Fix verified clipping/art defects; verify ranks and evolved slots.
2. Review v0.5.4 all-five walk artifact and actual APK; preserve original walk assets and avoid redundant regeneration.
3. Add character-specific directional cast/ultimate cycles and companion animations per COMBAT_ASSETS.md using existing combat events.
4. Balance and device FPS/touch QA before main.

## Asset division parallel checkpoint
Check avatar-motion-polish-02 CI and new atlas artifact, then test actual Android movement and idle transition; preserve Gemoy/Lurus. Remaining cast/ultimate/hit/death and companions pending.

## Asset division / shared-vfx-open-arena-01
- Restore new asset packs and integrate VFX / open arena V2 separately. Preserve current gameplay; test eight-direction movement, dash, spawn pacing and actual Android rendering.

- Validate shared VFX runtime build and visual timing; integrate Open Arena V2 next.

- Open Arena XL and shared VFX runtime code are integrated. Check latest CI (headless collision tests, client compile, APK asset payloads); test on physical Android with all five skills and crowded waves, school/MBG/Kopdes/sawit movement, canopy fade and boss detours. Fix verified issues before main.

- P0 XL navigation follow-up: check new core test run and APK pipeline; test all enemy types around SD, Kopdes, MBG and sawit, moving player and dense waves. Verify initial lazy graph cost and 180-enemy FPS on Android. Enemy-enemy separation remains a separate tuning task; preserve open map and existing combat.

- Enemy walking V1: restore and verify the new archive; integrate three shared atlases with eight-way velocity-based playback and foot anchor while preserving existing enemy archetypes, AI, collision, pacing and bosses. Add regression checks for atlas cells/direction mapping and Android payload; review actual motion and dense-wave FPS. Remaining enemy animation states require separate art. Do not release before physical Android QA.

- Verify launcher icon in next Android CI and on physical device; retain existing signing requirements.

- Enemy V2 supersedes V1 for runtime integration: restore verified V2 archive, use per-type animation.json and state atlases, preserve existing AI/collision/bosses/damage timing. Replace ordinary zombie visuals with mahasiswa, ojol and masyarakat; direction from movement/locked attack facing, shared textures, state transitions, non-looping hurt/attack/death. Validate all 18 textures and APK payloads, Android dense-wave FPS and motion before release. Preview art and generator are QA only.
