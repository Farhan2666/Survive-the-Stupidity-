# Next task — prioritized
1. Check GitHub Actions for the latest dev/roguelite-core SHA; inspect only failed job/step if needed. Verify APK and desktop; do not merge main.
2. Test control editor physically: drag each control, resize independently, cancel/reset, simultaneous movement/dash/ultimate, pause, landscape aspect ratios. Persist settings using verified Android app-private storage; current Save applies only to this session.
3. Inspect archive metadata selectively with tools/index_assets.py --contains gemoy (and lurus); validate PNG sheet frame layout and direction ordering from original metadata. Integrate one full 8-direction character and selection portrait into runtime with nearest filtering, verify APK asset packaging; then expand to remaining characters and actual enemy/stage art. No fabricated frame counts.
4. Add actual BGM/SFX with asset licensing, volume and mute settings; test Android audio lifecycle and performance.
5. Continue projectile effects, weapon catalogue/evolution, boss patterns, permanent Mastery/Meme Points, unlocks, outfits, achievements and save. Preserve 20-minute auto-survival loop.
6. Device QA before main; record actual FPS and signing/update compatibility. Retain verified dependency lock.
