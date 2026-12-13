# Survive the Stupidity — corrected design contract

## Original direction (restored)
- Epic + Meme, fictional Republic Absurdia, distorted meme monsters and Stupidity Energy.
- 2D pixel-art action survival roguelite, inspired by HoloCure / Vampire Survivors.
- Character selection with character-specific starting weapon and ultimate. Fictional pun names only.
- Move in eight directions, automatic attacks, manual dash and ultimate.
- Timed runs around 20 minutes, escalating enemy density, boss encounters and The Ultimate Stupidity finale.
- Defeated enemies drop collectible XP. Level up pauses the run and offers three upgrade choices; combine abilities to evolve weapons.
- Stupidity Meter triggers random meme events.
- Future permanent progression: Character Mastery, Meme Points, unlocks, skill tree, outfits, achievements.
- Future modes: Endless, Boss Rush, Daily Challenge.
- Do not turn this into There Is No Tomorrow: no crafting, food/water bars, storage-bag loop, gear/scrap grinding or manual attack buttons as the core design.

## Prototype v0.3.0 implementation choices (subject to balancing)
Five existing fictional names from the asset repository: Pak Gemoy, Pak Lurus, Mas Pisang, Bang Migas, Si Traktor.
The detailed original skill-by-character table was not recovered. Pulse, Beam, Volley, Orbit and Ram and their
ultimate labels are provisional mechanics, not claims about original art or earlier design. No new visual assets.
Five distinct attack profiles and manual ultimate effects; auto attacks use instant hit logic in this prototype.
Weapon ranks, aura, damage, haste, vitality, magnet, agility; weapon rank 5 + aura rank 3 evolves a weapon.
Regular bosses at 5, 10, 15 minutes and final boss at minute 19. Win only after 20 minutes and final defeat.
If final boss remains after 20 minutes, the battle continues without new regular spawns. Boss telegraphs can be dodged.
Three random meter events: Meme Rush, Magnet Party and Attack Frenzy; temporary speed, pickup or attack-rate changes.
These values are provisional tuning, not additional claims about agreed original details.

## Production follow-ups
Complete proper projectile animations, weapon catalogue and multiple evolution recipes, unique bosses and attacks,
permanent profile/save, character unlocks, modes and full UI. Validate and attach the original 8-direction sprites
and effects from the archive. Keep debug shapes separate from production art. No device FPS guarantee before testing.

## v0.5.0 combat
Lempar Sawit, fictional Lempar Ijazah, Pisang Boomerang, Semburan Minyak, Mini Pisang. Main plus aura, meteor, orbit, chain and drone; six passive tracks. Main evolution Weapon 5 + Aura 3; shared recipes Meteor + Expansion, Orbit + Agility, Chain + Power, Drone + Haste (5 + 3). See COMBAT_ASSETS.md.
