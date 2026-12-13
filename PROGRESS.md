# STS checkpoint: v0.4.1-alpha / orientation-mastery-01
Branch: dev/roguelite-core. Main unchanged.
- Prior world-audio-01 CI run 49079124713 failed in deterministic core: duplicate Clone/Debug derives on Cues and missing Game Clone. Corrected derives; Android job had been skipped.
- Fixed Macroquad 0.4.16 direct-screen camera double Y inversion. Explicit positive Y zoom, aspect-preserving viewport and arena-edge clamp. Added tests against the actual camera matrix, view bounds and dash facing.
- Render actors in feet-depth order with bounded stack storage; original world sprites, pickups, props and audio from v0.4.0 retained. Dash/ultimate show cooldown/charge rings.
- Added versioned local profile, per-character mastery XP and best run records, aggregate kills/wins and earned Meme Points. One award per completed run; atomic profile storage, unreadable files preserved. Character selection and results display rewards. Points spending/unlocks not implemented.
- Added six regression tests in source (three profile, two camera, one dash). New CI and physical Android QA pending at commit authoring; no verified new APK yet.
