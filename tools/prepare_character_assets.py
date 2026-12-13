#!/usr/bin/env python3
"""Extract only the original, verified character PNGs for embedding in the native client."""
import argparse
import hashlib
import io
import json
import struct
import zipfile
from pathlib import Path
from prepare_directional_walks import generate_walk

ROOT = Path(__file__).resolve().parents[1]
CHARACTERS = ("pak_gemoy", "pak_lurus", "mas_pisang", "bang_migas", "si_traktor")
WALKS = {"pak_gemoy": 14, "pak_lurus": 15}
DRAFT_WALKS = ("mas_pisang", "bang_migas", "si_traktor")
DIRECTIONS = ("N", "NE", "E", "SE", "S", "SW", "W", "NW")


def verified_archive(root, batch):
    manifest = json.loads((root / "assets/manifest.json").read_text(encoding="utf-8"))
    item, = (x for x in manifest if x["batch"] == batch)
    path = root / "assets/archives" / f"STS_Asset_Batch_{batch:02}.zip"
    data = (b"".join(path.with_name(f"{path.name}.part{i:02}").read_bytes()
                     for i in range(1, item["parts"] + 1))
            if item.get("parts") else path.read_bytes())
    if len(data) != item["bytes"] or hashlib.sha256(data).hexdigest() != item["sha256"]:
        raise ValueError(f"Original archive hash mismatch: {path.name}")
    z = zipfile.ZipFile(io.BytesIO(data))
    entries = [x.filename for x in z.infolist() if not x.is_dir()]
    if len(entries) != item["files"] or len(entries) != len(set(entries)):
        z.close()
        raise ValueError(f"Archive entry count or uniqueness mismatch: {path.name}")
    return z


def check_png(data, width, height):
    if (len(data) < 33 or data[:8] != b"\x89PNG\r\n\x1a\n"
            or data[12:16] != b"IHDR"
            or struct.unpack(">II", data[16:24]) != (width, height)):
        raise ValueError(f"Expected original PNG dimensions {width}x{height}")


def check_walk(meta, character, count):
    expected = {"character": character, "animation": "walk", "frame_width": 128,
                "frame_height": 128, "frame_duration_ms": 80, "anchor_px": [64, 120]}
    for key, value in expected.items():
        if meta.get(key) != value:
            raise ValueError(f"{character}: unexpected {key}")
    dirs = meta["directions"]
    if set(dirs) != set(DIRECTIONS):
        raise ValueError(f"{character}: incomplete eight-direction metadata")
    for row, name in enumerate(DIRECTIONS):
        d = dirs[name]
        frames = [{"x": x * 128, "y": row * 128, "w": 128, "h": 128}
                  for x in range(count)]
        if (d["row"] != row or d["frame_count"] != count
                or d["unique_frames"] != count or d["frames"] != frames):
            raise ValueError(f"{character}: unexpected frame mapping for {name}")


# Selected original world sprites; names and dimensions checked against art-01 verified catalogue.
WORLD = {
  4: [
    [
      "enemies/zombie_official.png",
      "enemies_zombie_official.png",
      96
    ],
    [
      "enemies/mutant_runner.png",
      "enemies_mutant_runner.png",
      96
    ],
    [
      "enemies/mutant_brute.png",
      "enemies_mutant_brute.png",
      96
    ],
    [
      "items/coin_token.png",
      "items_coin_token.png",
      64
    ],
    [
      "items/gold_bars.png",
      "items_gold_bars.png",
      64
    ]
  ],
  5: [
    [
      "bosses/armored_mutant.png",
      "bosses_armored_mutant.png",
      160
    ],
    [
      "bosses/throne_titan.png",
      "bosses_throne_titan.png",
      160
    ],
    [
      "props/fountain.png",
      "props_fountain.png",
      96
    ],
    [
      "props/round_tree.png",
      "props_round_tree.png",
      96
    ],
    [
      "props/tall_tree.png",
      "props_tall_tree.png",
      96
    ],
    [
      "props/small_palm.png",
      "props_small_palm.png",
      96
    ],
    [
      "props/market_stall.png",
      "props_market_stall.png",
      96
    ],
    [
      "props/wood_crate.png",
      "props_wood_crate.png",
      96
    ],
    [
      "props/stone_well.png",
      "props_stone_well.png",
      96
    ],
    [
      "props/ore_rock.png",
      "props_ore_rock.png",
      96
    ],
    [
      "ui/warning.png",
      "ui_warning.png",
      64
    ],
    [
      "ui/weapon.png",
      "ui_weapon.png",
      64
    ],
    [
      "ui/trophy.png",
      "ui_trophy.png",
      64
    ],
    [
      "ui/settings.png",
      "ui_settings.png",
      64
    ],
    [
      "ui/crown.png",
      "ui_crown.png",
      64
    ]
  ],
  6: [
    [
      "vfx/arc_violet_gold.png",
      "vfx_arc_violet_gold.png",
      128
    ],
    [
      "vfx/blue_wave.png",
      "vfx_blue_wave.png",
      128
    ],
    [
      "vfx/fire_burst.png",
      "vfx_fire_burst.png",
      128
    ],
    [
      "vfx/gold_impact.png",
      "vfx_gold_impact.png",
      128
    ],
    [
      "vfx/violet_tornado.png",
      "vfx_violet_tornado.png",
      128
    ],
    [
      "weapons/gavel.png",
      "weapons_gavel.png",
      96
    ],
    [
      "weapons/diploma_stack.png",
      "weapons_diploma_stack.png",
      96
    ],
    [
      "weapons/banana_weapon.png",
      "weapons_banana_weapon.png",
      96
    ],
    [
      "weapons/fuel_nozzle.png",
      "weapons_fuel_nozzle.png",
      96
    ],
    [
      "weapons/palm_mace.png",
      "weapons_palm_mace.png",
      96
    ]
  ]
}


def load_assets(root=ROOT, *, draft_reference=False):
    result = {}
    with verified_archive(root, 1) as portraits:
        for character in CHARACTERS:
            data = portraits.read(f"{character}/avatar.png")
            check_png(data, 128, 128)
            result[f"{character}_avatar.png"] = data
    with verified_archive(root, 3) as walks:
        for character, count in WALKS.items():
            meta = json.loads(walks.read(f"{character}/walk.json"))
            check_walk(meta, character, count)
            data = walks.read(f"{character}/walk.png")
            check_png(data, count * 128, 8 * 128)
            result[f"{character}_walk.png"] = data
        for character in DRAFT_WALKS:
            meta = json.loads(walks.read(f"{character}/pose.json"))
            data = generate_walk(walks.read(f"{character}/pose.png"), meta, character)
            check_png(data, 16 * 128, 8 * 128)
            result[f"{character}_walk.png"] = data
    if not draft_reference:
        from PIL import Image
        from avatar_rework_polish import render_atlas, metadata
        reference = Image.open(io.BytesIO(result["pak_lurus_walk.png"])).convert("RGBA")
        for character in DRAFT_WALKS:
            key = f"{character}_walk.png"
            target = Image.open(io.BytesIO(result[key])).convert("RGBA")
            result[key] = render_atlas(reference, target, character)
            check_png(result[key], 15 * 128, 8 * 128)
            check_walk(metadata(result[key], character), character, 15)
    for batch, entries in WORLD.items():
        with verified_archive(root, batch) as archive:
            for path, output, size in entries:
                data = archive.read(path)
                check_png(data, size, size)
                result[output] = data
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--draft-reference", action="store_true", help="Offline QA: extract the old pose-derived baseline")
    args = parser.parse_args()
    assets = load_assets(draft_reference=args.draft_reference)
    args.output.mkdir(parents=True, exist_ok=True)
    for name, data in assets.items():
        (args.output / name).write_bytes(data)
        print(f"Verified and prepared {name}: {len(data):,} bytes")
    if not args.draft_reference:
        from avatar_rework_polish import metadata
        for character in DRAFT_WALKS:
            meta = metadata(assets[f"{character}_walk.png"], character)
            (args.output / f"{character}_walk.json").write_text(json.dumps(meta, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
