# v0.5.2-alpha / directional-walk-draft-01
Branch dev/roguelite-core; main unchanged.
- v0.5.1 CI 49087160635 passed.
- Added generated draft locomotion sheets for Mas Pisang, Bang Migas, Si Traktor: 8 directions x 16 frames each (384 cells), original pose pixels, independent leg movement and anchored body. Existing Pak Gemoy/Lurus sheets unchanged. Missing W/rear diagonals for Migas/Traktor derived, not original artwork.
- Runtime loads all five sheets; added frame mapping coverage, draft CI artifact and existing APK verifier covers generated PNGs. v0.5.2 CI and visual/device validation pending.
- Cast/ultimate sheets, companion motion, and dedicated weapon SFX remain open. Do not regenerate completed walk work; review artifact and fix visual defects first.
