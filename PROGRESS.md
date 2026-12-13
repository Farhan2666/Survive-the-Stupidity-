# STS checkpoint: v0.4.2-alpha / archive-boss-01
Branch: dev/roguelite-core. Main unchanged.
- Verified v0.4.1 CI run 49079555948: core tests, desktop build, Android ARM32/ARM64 build, signing and asset verification all passed; APK artifact 16662320188. Actual phone orientation/FPS/multitouch/audio remain unverified.
- Added Absurdia Archive: spend Meme Points on three capped permanent talents (HP, weapon damage, starting ultimate); touch and F3 entry; all five existing characters remain selectable. Six achievements are derived from saved runs. V1 profiles migrate in place to V2, no previous records lost; unreadable profiles still protected.
- Added tiered boss attack rotation: fixed target mark, centered shockwave, fixed-direction beam with matching telegraphs and hit geometry; final boss cooldown accelerates below half HP. Global boss HUD added. Existing original assets/audio retained, no new directional sprites or boss art claimed.
- Added six regression tests covering V1 migration, talents, achievements, hazard geometry, dodge and enrage. New CI and physical QA pending at commit authoring.
