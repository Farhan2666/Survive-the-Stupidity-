# Development checkpoint: v0.1.0 Foundation + Android CI
- [x] Add Rust crate with isolated deterministic simulation and optional Macroquad client.
- [x] Implement 8-direction facing and normalized analog movement, walls, stamina recovery.
- [x] Implement directional attack, area skill, cooldown, health and medkit use.
- [x] Implement enemy waves, three regular enemy archetypes, boss every fifth wave.
- [x] Implement random drops (including no drop), pickup, scrap, XP and level progression.
- [x] Implement death/retry, test arena, camera, touch joystick and keyboard input.
- [x] Author unit tests and development instructions.
- [x] Add GitHub Actions gameplay test, desktop compile, native APK packaging, signing, payload checks, artifact upload and gated main-only prerelease.
- [x] Set Android API 23 minimum, landscape, ARMv7 and ARM64 testing targets.
- [ ] Execute tests and compile desktop client; inspect first CI run and correct errors.
- [ ] Confirm Android APK build, inspect signature and native payload verification, install on device.
- [ ] Verify multitouch, pause/resume, rotation, 60 FPS performance on physical Android.
- [ ] Commit verified Cargo.lock and pin tested Android builder image digest after first successful run.
- [ ] Validate archived art metadata and bind animation state/direction to actual sprites.
- [ ] Implement real map, navigation, inventory/equipment, story, NPC, save, settings and audio.
- [ ] Merge to main only after compile/test verification.
Existing asset batches are not modified. Do not mark pending checks as passed.
