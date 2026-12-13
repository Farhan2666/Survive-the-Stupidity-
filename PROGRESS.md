# STS checkpoint: v0.3.0-alpha / art-01
Branch: dev/roguelite-core. Main untouched.
Parent controls-02: edfefeaf16ba6badc05d0153937a351df9eaa408. Run 49077522847 asset audit and headless tests passed; desktop/Android full result was not yet complete when work began. Verified catalogue artifact 16660269645 contains 213 original archive entries.
- Inspected both original Batch 03 walk sheets and JSON metadata. Gemoy 14 and Lurus 15 frames per direction, 8 directions, 128px cells, 80ms timing, anchor [64,120]. No invented frames.
- Implemented five original Batch 01 portraits and two real directional walk sheets using nearest-filtered embedded PNG textures; direction and animation clock driven by existing deterministic core. Idle uses first facing frame; three other players and enemy/stage art still diagnostic.
- Build-time Python extraction verifies source archive hashes, entry counts, PNG dimensions and every frame rectangle. Headless core remains asset-independent. Three pure mapping tests added; APK verifier checks all seven exact PNGs in both ARM native libraries.
- Previous persistent control layout and gameplay unchanged. New compile, Android packaging, physical QA and audio still pending. Do not merge main until checks pass.
