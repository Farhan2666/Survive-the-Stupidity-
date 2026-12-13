# STS Rust v0.3.0 — corrected roguelite core

The native Rust + Macroquad prototype follows DESIGN.md, not the abandoned inventory RPG branch.
Choose one of five characters, move to survive automatically attacking hordes, collect XP and choose upgrades.
Manual dash and charged ultimate. Survive twenty minutes and defeat the final boss.

## Desktop
Python 3 is required for client builds to verify and embed original PNGs; set STS_PYTHON if needed. Headless core tests do not require Python.
```sh
cd game
cargo test --no-default-features --lib
cargo check --all-targets
cargo run --release
```
Select character with 1–5 or click/tap. Move with WASD / arrows or left touch joystick.
Space or DASH for dash; Q or ULT for ultimate when charged. At level-up choose 1–3 or tap an upgrade.
On victory or defeat tap or R to return to character selection. Touch layout assumes landscape.
Auto-attack needs no input. No inventory or crafting loop.

## Android
See BUILD_ANDROID.md for the GitHub Actions workflow. The modern SDK/NDK fix is retained.
APK, device runtime and sustained 60 FPS still require validation. Original archives are untouched. Five portraits and two eight-direction player walk sheets are embedded; other player sprites, enemies and stage visuals remain diagnostic.

## Architecture
- src/lib.rs: deterministic fixed-step core, character configuration, auto attacks, boss and event timers,
  XP gems, upgrades, evolution and victory state. Bounded enemy, gem and effect arrays.
- src/tests.rs: 18 gameplay regression tests, to be verified by CI.
- src/main.rs: Macroquad input, camera, debug presentation and UI. No gameplay authority.
- DESIGN.md: original design contract, provisional balancing decisions and remaining work.

## Custom touch controls (controls-01)
Tap CONTROLS in selection or during gameplay (desktop: F2). Drag a control, select SMALLER/BIGGER, RESET, CANCEL or SAVE. SAVE applies the new layout; persistent storage was added in controls-02. The simulation is paused in the editor. See root PROGRESS.md and NEXT_TASK.md for verified status.

### Persistent touch controls (controls-02)
Save stores the layout in the Android app-private files directory or desktop per-user config directory. Invalid settings fall back to defaults; storage failure keeps the session layout and displays a notice. Force-stop/relaunch and multitouch QA remain required. CI publishes STS-Verified-Asset-Index; original character integration is described below.

### Original character art (art-01)
- Selection uses all five original Batch 01 portraits.
- Pak Gemoy: 14 frames/direction; Pak Lurus: 15 frames/direction. Eight directions, original 128 px cells, 80 ms frame time, source anchor [64,120] and nearest filtering.
- Idle uses the first frame in the last facing direction; a dedicated idle animation is still pending. Remaining three characters retain explicit diagnostic gameplay sprites until full directional assets exist.
- Build verifies archive SHA-256, PNG dimensions and every directional frame rectangle; embeds the unchanged PNGs at compile time. No runtime archive extraction or network is required.
- APK verification checks the seven original PNGs in each ARM library. New CI/device QA pending.


### Absurdia Archive and boss tiers (v0.4.2)
From character selection tap TALENTS (or F3); earned Meme Points purchase capped starting bonuses. Achievements reflect completed runs. Existing profile.v1 storage is migrated by its version header, and all existing characters remain available. Bosses rotate fixed-target marks, centered shockwaves and fixed-direction beams; move out of the red telegraphs or dash. Final boss becomes faster below half HP.
