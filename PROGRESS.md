# STS checkpoint: v0.3.0-alpha / controls-02
Branch: dev/roguelite-core. Main untouched.
Parent: 62bc4da8ada6e45c1469e964d4acf61fc2a23275 (controls-01). Its CI run 49076902639 was in progress when this checkpoint began; previous verified baseline run 49073455345 passed gameplay, desktop build and APK verification.
- Implemented versioned control layout save/load, bounded parsing, safe default fallback, temporary-file replacement and two regression tests. Android resolves the private files directory through the existing Miniquad Activity JNI; desktop uses per-user settings directories.
- Added visible save/fallback feedback. Draft cancel/reset and geometry rules retained. Physical Android persistence/multitouch and new compile/CI are not yet verified.
- Added CI archive hash/entry/PNG metadata audit and downloadable STS-Verified-Asset-Index. Original assets unchanged; no sprite or audio integrated yet.
- Preserve original roguelite game, fixed-step simulation and previous asset archives. Next: check exact CI status; inspect filtered asset metadata and integrate original sprite frames without guessing.
