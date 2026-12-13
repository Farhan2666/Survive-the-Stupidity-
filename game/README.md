# STS Rust v0.3.0 — corrected roguelite core

The native Rust + Macroquad prototype follows DESIGN.md, not the abandoned inventory RPG branch.
Choose one of five characters, move to survive automatically attacking hordes, collect XP and choose upgrades.
Manual dash and charged ultimate. Survive twenty minutes and defeat the final boss.

## Desktop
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
APK, device runtime and sustained 60 FPS still require validation. Original pixel-art archives are untouched;
all shapes in this build are diagnostic, not finished visuals.

## Architecture
- src/lib.rs: deterministic fixed-step core, character configuration, auto attacks, boss and event timers,
  XP gems, upgrades, evolution and victory state. Bounded enemy, gem and effect arrays.
- src/tests.rs: 18 gameplay regression tests, to be verified by CI.
- src/main.rs: Macroquad input, camera, debug presentation and UI. No gameplay authority.
- DESIGN.md: original design contract, provisional balancing decisions and remaining work.

## Custom touch controls (controls-01)
Tap CONTROLS in selection or during gameplay (desktop: F2). Drag a control, select SMALLER/BIGGER, RESET, CANCEL or SAVE. SAVE applies for the current session; restarting the app resets defaults. The simulation is paused in the editor. See root PROGRESS.md and NEXT_TASK.md for verified status.

### Persistent touch controls (controls-02)
Save stores the layout in the Android app-private files directory or desktop per-user config directory. Invalid settings fall back to defaults; storage failure keeps the session layout and displays a notice. Force-stop/relaunch and multitouch QA remain required. CI publishes STS-Verified-Asset-Index; actual sprite integration is pending.
