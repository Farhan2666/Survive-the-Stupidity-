#!/usr/bin/env python3
"""Extract only the original, verified character PNGs for embedding in the native client."""
import argparse
import hashlib
import io
import json
import struct
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CHARACTERS = ("pak_gemoy", "pak_lurus", "mas_pisang", "bang_migas", "si_traktor")
WALKS = {"pak_gemoy": 14, "pak_lurus": 15}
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


def load_assets(root=ROOT):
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
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    assets = load_assets()
    args.output.mkdir(parents=True, exist_ok=True)
    for name, data in assets.items():
        (args.output / name).write_bytes(data)
        print(f"Verified and prepared {name}: {len(data):,} bytes")


if __name__ == "__main__":
    main()
