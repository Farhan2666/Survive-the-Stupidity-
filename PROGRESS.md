# STS checkpoint: v0.3.0-alpha / audio-prep-01
Branch: dev/roguelite-core. Main untouched.
- Parent art-01: 1f9df108d92264c6203d4c936ae14693ee82da59. Run 49077849807: asset validation, deterministic core tests and desktop release build passed. Android packager installation in progress; APK not verified.
- Added original deterministic 15-second arcade BGM loop and 11 game event sound cues as a reproducible Python WAV generator; no third-party samples or downloads. Separate audio CI generates preview WAVs and verifies format, sample counts, peaks, zero endpoints and reproducibility. New audio CI not yet verified.
- Audio is PREPARATION ONLY; not connected to gameplay, volume controls or APK yet. Independent workflow avoids cancelling ongoing Android CI. Original asset archives and runtime remain unchanged.
- Prior art-01: five original portraits, Gemoy 14 and Lurus 15 walk frames in eight directions, embedded PNG verification and frame mapping tests. Three other players, enemies and stage art still incomplete.
- Device QA, FPS, audio listening, Android audio lifecycle and runtime integration pending. Do not merge main.
