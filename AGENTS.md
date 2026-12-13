# STS development rules
- Start with AGENTS.md, PROGRESS.md and NEXT_TASK.md. GAME_DESIGN.md is canonical; game/DESIGN.md retains the corrected original contract.
- Continue dev/roguelite-core; never revive dev/inventory-progression. Main remains unchanged until required tests and device QA pass.
- Inspect only relevant source and metadata, never dump assets, binaries, base64 or full build logs. Use ASSET_INDEX.json and filtered tools/index_assets.py.
- Epic + Meme fictional satire; HoloCure/Vampire Survivors-inspired auto-attack survival roguelite, not There Is No Tomorrow. Keep eight-way movement, character-specific weapons, bosses, XP choices, dash and ultimate.
- Maintain pixel art, animation and audio quality. Integrate genuine assets; debug graphics are not final art. Preserve original archives and verify hashes. Use Drive for large assets only if build retrieval is reproducible and authorized.
- Keep deterministic fixed-step core independent from renderer; bounded simulation, pause during upgrades and control editing. Preserve Android and desktop compatibility.
- Customize Android control positions and sizes. Test actual multitouch, orientation and device FPS before claiming support/performance.
- Add regression tests; use GitHub Actions and inspect failed steps only. Never claim CI/APK/push/device success without evidence.
- At each checkpoint update compact PROGRESS.md, NEXT_TASK.md, ASSET_INDEX.json as needed and append history to CHANGELOG.md. Use git log for the current commit (a commit cannot contain its own hash).
