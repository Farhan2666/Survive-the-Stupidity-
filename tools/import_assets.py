#!/usr/bin/env python3
"""Verify and extract original STS asset archives without modifying assets."""
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
ARCHIVES = ASSETS / "archives"
manifest = json.loads((ASSETS / "manifest.json").read_text(encoding="utf-8"))
verified = []
for item in manifest:
    batch = item["batch"]
    name = f"STS_Asset_Batch_{batch:02}.zip"
    if item.get("parts"):
        data = b"".join((ARCHIVES / f"{name}.part{i:02}").read_bytes()
                        for i in range(1, item["parts"] + 1))
    else:
        data = (ARCHIVES / name).read_bytes()
    if len(data) != item["bytes"] or hashlib.sha256(data).hexdigest() != item["sha256"]:
        raise SystemExit(f"Integrity check failed: {name}")
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        if archive.testzip() is not None:
            raise SystemExit(f"Corrupt ZIP: {name}")
        entries = [m for m in archive.infolist() if not m.is_dir()]
        if len(entries) != item["files"]:
            raise SystemExit(f"Unexpected file count: {name}")
        dest = ASSETS / "extracted" / f"batch_{batch:02}"
        for member in entries:
            path = PurePosixPath(member.filename)
            if path.is_absolute() or ".." in path.parts or "\\" in member.filename or ":" in member.filename:
                raise SystemExit(f"Unsafe archive path: {member.filename}")
            target = dest.joinpath(*path.parts)
            if not target.resolve().is_relative_to(dest.resolve()):
                raise SystemExit(f"Unsafe output: {target}")
            content = archive.read(member)
            if target.exists() and target.read_bytes() != content:
                raise SystemExit(f"Refusing to overwrite changed file: {target}")
        verified.append((item, data))
for item, data in verified:
    dest = ASSETS / "extracted" / f'batch_{item["batch"]:02}'
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        for member in archive.infolist():
            if member.is_dir():
                continue
            target = dest.joinpath(*PurePosixPath(member.filename).parts)
            if not target.exists():
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(archive.read(member))
    print(f'OK batch {item["batch"]:02}: {item["files"]} files')
print("All six archives verified and extracted.")
