# Shared skill VFX and open arena asset packs

Four original ZIP archives, preserved byte-for-byte. All expected blobs, lengths and SHA-256 checksums are in `assets/new_asset_packs.json`. Reconstruct and validate from repository root:

```sh
python tools/restore_new_asset_packs.py --output restored_assets
```

- Shared Skill VFX V1: Bintang/Benteng Meme, Petir Rakyat, Aura Api, Meteor Janji, Drone Pengawas; 12 spritesheets and 216 unique frames.
- Environment V1: 95 object sprites and 80 ground tiles; SD, Kopdes, MBG, sawit, props and vehicles. Retained as original source.
- Open Arena V2: 211 assets, with 2600 x 1800 native and 5200 x 3600 XL layouts; preferred for integration. Includes collision/placement metadata, tiles, decorations and previews.

This is an asset-only delivery. No runtime renderer, collision system, skills, damage or APK changes. Keep the existing original `assets/manifest.json` and extraction pipeline unchanged. Integrate V2 and the VFX separately; validate actual gameplay and Android performance before merging into main. Aura preview uses a mannequin; align front/back layers to each original avatar before claiming final visual integration.

## Enemy walking draft V1

- Original ZIP: `assets/archives/STS_Enemy_Asset_Pack_V1.zip`.
- Three fictional enemy types: mahasiswa, ojol, masyarakat. Three transparent 1664x1024 atlases; 13 columns x 8 directions, 128x128 cells, 312 total walk cells. N, NE, E, SE, S, SW, W, NW; foot anchor (64,120); 12 FPS proposed.
- ZIP and per-atlas checksums verified locally. Restore using the same command above. This is an archive-only checkpoint; preview GIF is not a runtime asset. No separate idle, run, attack, hurt or death art. Integrate and visually test without changing player sprites, map navigation or combat behavior.

## Enemy animation V2
- Reconstruct `STS_Enemy_Asset_Pack_V2.zip` using the existing restoration tool; nine ordered binary chunks are registered in the manifest. V2 preserves original walk atlases and adds idle, run, attack, hurt and death, with per-state metadata and QA. Runtime integration remains pending; do not imply APK changes.
