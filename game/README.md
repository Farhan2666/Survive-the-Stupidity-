# STS Rust v0.2.0 - inventory and progression

An engine-independent survival roguelite simulation and a Macroquad diagnostic client.
This is not the finished game or a production visual build. Existing archives remain unchanged.
The real art will be bound to the simulation only after sprite metadata and directional frames
are validated; the rectangles and circles are deliberate debug shapes.

## Run on desktop (Rust toolchain and platform graphics libraries required)
```sh
cd game
cargo test --no-default-features --lib
cargo check --all-targets
cargo run --release
```

Keyboard: WASD/arrows, Shift to run, Space to attack, Q for area skill, E to consume
medkit, R to restart after death, I to open/close the paused bag. Touch: left joystick and independent right-hand
buttons; multi-touch capture holds the joystick finger until released. Run in landscape
for the intended test layout. Button position customization is not implemented.

Inventory: tap medkits or energy drinks to consume; scrap buys five levels of weapon and armor. Every level grants a talent point to spend on power, vitality or agility. Full bags do not consume world drops. The run freezes while the inventory is open.

## Android build experiment
Install Docker and follow https://macroquad.rs/articles/android/.
From the game directory:
```sh
docker run --rm -v "$PWD:/root/src" -w /root/src notfl3/cargo-apk cargo quad-apk build --release
```
The expected output directory is target/android-artifacts/release/apk.
The upstream Docker image/toolchain compatibility, activity orientation, Android SDK
requirements, APK signing and physical-device FPS are not verified yet. Do not claim
Android support as a tested deliverable until an actual APK is built and installed.
For development, use a recent compatible cargo-quad-apk toolchain if the upstream image
cannot resolve dependencies. This project does not include production signing keys.

## Architecture
- src/lib.rs: deterministic 60 Hz simulation with no graphics dependencies when built
  without the client feature. Owns world, fixed-step movement, combat, resources,
  enemy spawn and steering, boss waves, loot, XP, level and death.
- src/main.rs: platform input, camera, basic debug rendering and HUD. The simulation
  owns all gameplay state; the client only samples input and renders.
- Bounded enemy/loot pools and frame catch-up; pairwise separation is O(n^2) with a
  hard cap of 72. No allocations of art assets yet. Not a measured 60 FPS guarantee.
- No persistence or network I/O. Future save format must be versioned. Map/navigation,
  story/NPCs, item equipment, character selection, real sprites and audio remain open.

## Validation checklist
Eighteen unit tests cover the movement octants, normalized speed, collision, stamina recovery,
healing, combat/XP, boss spawning, deterministic spawn, pickup/level and death.
The original ten passed CI; the eight new regressions require verification on the v0.2.0 branch.
First CI/desktop check is a required gate before merge to main. Android touch layout,
pause/resume, rotation, sound, and profiling require real-device tests.
