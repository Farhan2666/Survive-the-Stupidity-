# STS checkpoint: v0.4.0-alpha / world-audio-01
Branch: dev/roguelite-core. Main unchanged.
- Previous art-01 Android run 49077849807 passed desktop tests, native ARM build and APK verification; artifact 16660898257. Audio generator run 49078296984 passed reproducibility checks.
- Integrated 30 original world sprites from batches 4–6: five enemies/bosses, eight props, five VFX, five weapons, five UI icons and two pickups. Original archive hashes and dimensions checked at build time. Arena now uses deterministic textured floor decoration and original boundary props, not collision-changing obstacles.
- Replaced diagnostic character boxes with genuine static avatars for the three unfinished characters. Two existing 8-direction walk sheets unchanged. Static enemies have visual bob only, not full animation sheets.
- Enabled Macroquad native audio: 15-second BGM and eleven original WAV cues, exact fixed-step combat events and rate limiting, independent persisted BGM/SFX volume (100/50/0), music stops during upgrade/control editing/end and restarts on resume. Three new cue regression tests. APK verifier checks all original PNG/WAV payloads in both ARM libraries.
- New v0.4.0 CI, physical audio/visual QA and Android FPS pending. No new APK verified at commit time. Do not merge main.
