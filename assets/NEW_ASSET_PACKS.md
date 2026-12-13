# Shared skill VFX and open arena asset packs

Three original ZIP archives, preserved byte-for-byte. All expected blobs, lengths and SHA-256 checksums are in `assets/new_asset_packs.json`. Reconstruct and validate from repository root:

```sh
python tools/restore_new_asset_packs.py --output restored_assets
```

- Shared Skill VFX V1: Bintang/Benteng Meme, Petir Rakyat, Aura Api, Meteor Janji, Drone Pengawas; 12 spritesheets and 216 unique frames.
- Environment V1: 95 object sprites and 80 ground tiles; SD, Kopdes, MBG, sawit, props and vehicles. Retained as original source.
- Open Arena V2: 211 assets, with 2600 x 1800 native and 5200 x 3600 XL layouts; preferred for integration. Includes collision/placement metadata, tiles, decorations and previews.

This is an asset-only delivery. No runtime renderer, collision system, skills, damage or APK changes. Keep the existing original `assets/manifest.json` and extraction pipeline unchanged. Integrate V2 and the VFX separately; validate actual gameplay and Android performance before merging into main. Aura preview uses a mannequin; align front/back layers to each original avatar before claiming final visual integration.
