#!/usr/bin/env python3
"""Inspect original archive metadata without extracting or re-encoding images."""
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import struct
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"

def index():
    manifest = json.loads((ASSETS / "manifest.json").read_text(encoding="utf-8"))
    records = []
    for item in manifest:
        name = f'STS_Asset_Batch_{item["batch"]:02}.zip'
        src = ASSETS / "archives" / name
        data = (b"".join(src.with_name(f"{name}.part{i:02}").read_bytes()
                         for i in range(1, item["parts"] + 1))
                if item.get("parts") else src.read_bytes())
        if len(data) != item["bytes"] or hashlib.sha256(data).hexdigest() != item["sha256"]:
            raise ValueError(f"Archive hash mismatch: {name}")
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            entries = [m for m in z.infolist() if not m.is_dir()]
            if len(entries) != item["files"]:
                raise ValueError(f"Entry count mismatch: {name}")
            for m in entries:
                p = PurePosixPath(m.filename)
                if p.is_absolute() or ".." in p.parts or "\\" in m.filename or ":" in m.filename:
                    raise ValueError(f"Unsafe path: {m.filename}")
                row = {"batch": item["batch"], "path": m.filename,
                       "bytes": m.file_size, "extension": p.suffix.lower()}
                if row["extension"] == ".png":
                    with z.open(m) as f:
                        header = f.read(24)
                    if len(header) == 24 and header[:8] == b"\x89PNG\r\n\x1a\n" and header[12:16] == b"IHDR":
                        row["width"], row["height"] = struct.unpack(">II", header[16:24])
                records.append(row)
    return records

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--contains", default="", help="Filter paths case-insensitively")
    parser.add_argument("--output", type=Path, help="Optional JSON destination")
    args = parser.parse_args()
    rows = [r for r in index() if args.contains.casefold() in r["path"].casefold()]
    payload = json.dumps(rows, indent=2, ensure_ascii=False) + "\n"
    if args.output:
        args.output.write_text(payload, encoding="utf-8")
    else:
        print(payload, end="")

if __name__ == "__main__":
    main()
