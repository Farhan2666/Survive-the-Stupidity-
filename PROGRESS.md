# STS checkpoint: v0.3.0-alpha / controls-01
Branch: dev/roguelite-core. Main untouched.
Base verified commit: 29150b3399cb8ba0ffd5e1eed5385f160d44b579
Previous CI: run 49073455345 passed gameplay tests, desktop build and Android APK verification. Artifact 16659407377. Physical device testing not done.
This checkpoint (find its exact SHA using git log -1):
- Implemented session-scoped drag-and-resize editor for joystick, dash and ultimate; independent size, reset/cancel/save; normalized positions, reserved HUD, collision rejection; pauses simulation and clears queued input on exit.
- Added five renderer-independent layout regression tests; actual CI for this checkpoint pending at commit creation.
- Added root checkpoint documents and asset metadata indexing tool; original archives unchanged. No sprites or audio integrated in runtime by this checkpoint.
- Existing roguelite systems and Rust/Macroquad pipeline retained. No claim of new APK, device quality or 60 FPS.
Remaining: verify CI; physical multitouch/editor testing; persistent settings across restarts; asset validation/real sprite integration; audio; progression and balance. See NEXT_TASK.md.
