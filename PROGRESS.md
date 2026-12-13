# v0.5.4-alpha / survivors-ui-01
Branch dev/roguelite-core; main unchanged.
- Previous v0.5.4 Android CI run 49092859831 succeeded. Rear walk drafts still need device/visual review; no character asset changes here.
- Compact edge HUD, full-width XP, separate boss/kill/event indicators, six weapon plus six passive slots with ranks/evolution state, original weapon sprites and distinct passive pictograms; survivor roster, upgrade choices, result screen and consistent matte arcade UI.
- Pause/resume; sound and controls accessible while paused. Retained customizable touch layout, fixed-step simulation and auto-attack. Added HUD bounds/non-overlap and ranked-slot tests.
- UI CI 49096516020 failed at client compile: missing closing brace in control editor action helper. Corrected on top of parallel asset checkpoint; rerun CI, APK and actual landscape/touch visual QA pending. Cast/ultimate and companion motion remain open.

## Asset division / avatar-motion-qa-01
Baseline CI 49092859831 passed. Actual atlas audit found 15 unique of 16 slots in all 24 draft directions. Offline 15-frame retarget candidate and GIF tooling added; 360 unique target cells, Y119 lower bounds. Visual polish pending; no runtime or golden asset change. See AVATAR_MOTION_QA.md.
