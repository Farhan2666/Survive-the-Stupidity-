# Production combat art contract
| Skill | Mechanism | Required art |
|---|---|---|
| Lempar Sawit | projectile + AoE | rotating palm 16 frames, soil impact 16, rain 32 |
| Lempar Ijazah | piercing | fictional paper tumble 16, fragments 12, barrage 32 |
| Pisang Boomerang | outbound and return | spin 16, peel impact 12, Mio ultimate 32 |
| Semburan Minyak | projectile + persistent zone | liquid travel 16, splash 16, puddle loop 24, wave 32 |
| Mini Pisang | summon | walk 16 x 8, attack 16 x 8, impact 12 |
| Meteor Janji | delayed AoE | falling 16, explosion 24 |
| Benteng Meme | orbit | contact blade 16 loop |
| Petir Rakyat | chain | lightning 16, sparks 12 |
| Drone Pengawas | summon | hover 16, shots 16 |
Each character requires a distinct 16-frame cast in eight directions, consistent avatar proportions and fixed feet pivot. RGBA transparent sheets, uniform cells, nearest sampling, no captions, independent launch/contact events. Separate launch/impact WAV cues for every weapon. Current renderer uses verified old textures only, including stand-ins for bike/drone; not final frame art. New audio not yet integrated.

## v0.5.1 combat pixel atlas integration
New dedicated authored pixel sheets: Mio scooter, Mini Pisang companion and its shot, surveillance drone and its shot, oil droplet and 24-frame puddle, seven themed 16-frame hit sheets (palm soil, paper fragments, banana peel, mini, oil, bike, drone). Original palm, paper and boomerang travel art retained. No final cast or eight-direction helper art claim; remaining required art and per-weapon sound cues are open. Verify via build and device QA.

## v0.5.2 directional walking checkpoint
The three missing player walk sheets are now generated draft rigs (384 cells total) from verified pose references. This is locomotion only, not character-specific casting or ultimate art. Bang Migas and Si Traktor rear diagonals need final authored sprites. All casts, companion cycles and distinct sound cues remain open.

## v0.5.3 combat audio checkpoint
Ten Art types now have separate synthesized launch and impact cues (20 new WAVs, 31 SFX overall). Runtime uses the existing deterministic Art event masks, including shared weapons and Mio, with bounded playback. Audio CI, APK embedding and device listening still need verification. No new cast, ultimate or companion sprites claimed.

## v0.5.4 rear-direction checkpoint
All five characters retain eight mapped walk directions. Bang Migas and Si Traktor rear diagonals now use inverse-sampled original back pixels with matching side-profile silhouette depth. Derived rear-view improvements, not final hand-authored sprites. Cast/ultimate/companion art unchanged. Device QA pending.
