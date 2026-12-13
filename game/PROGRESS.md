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
- [x] First CI run 49069531158: ten unit tests passed with and without client; desktop release build passed (Rust 1.100.1).
- [x] Diagnosed first Android failure: Docker SDK lacked android-29/android.jar; replaced legacy Docker packager with pinned compatible fork, explicit SDK 35, NDK r28 and Rust 1.95.0. Retry pending.
- [ ] Confirm Android APK build, inspect signature and native payload verification, install on device.
- [ ] Verify multitouch, pause/resume, rotation, 60 FPS performance on physical Android.
- [ ] Commit verified Cargo.lock after first successful Android run. Packager source revision and NDK already pinned.
- [ ] Validate archived art metadata and bind animation state/direction to actual sprites.
- [ ] Implement real map, navigation, inventory/equipment, story, NPC, save, settings and audio.
- [ ] Merge to main only after complete Android workflow verification.
Existing asset batches are not modified. Do not mark pending checks as passed.
