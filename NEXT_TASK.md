# Next task — prioritized
1. Check art-01 Android run 49077849807 (commit 1f9df108d92264c6203d4c936ae14693ee82da59). Asset audit, core tests and desktop build passed. Android packager installation was running when audio work started; inspect exact failed steps if needed. Verify APK signing and both ARM libraries before sharing a test APK.
2. Check STS Original Audio Assets run for current audio-prep-01 checkpoint. Download preview, listen to the original BGM and 11 cues; revise if needed. Integrate through Macroquad audio feature and native packaging only once art-01 Android run has finished; add persisted BGM/SFX volume and mute, rate-limit overlapping cues, pause/resume music and verify on device.
3. On Android verify Gemoy/Lurus eight directions, frame alignment, idle/dash, portrait layout, sustained FPS, multitouch and persisted control layout after force-stop.
4. Inspect asset metadata and previews for remaining three players, enemies and stage tiles. Build genuine missing directional frames (Gemoy still needs at least one more per direction) and integrate without guessing.
5. Extend projectiles, weapons/evolution, bosses, permanent Mastery/Meme Points, unlocks, outfits, achievements and save. Preserve 20-minute auto-survival loop.
6. Device QA before main; record actual FPS and signing/update compatibility. Retain verified dependency lock.
