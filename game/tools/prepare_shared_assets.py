#!/usr/bin/env python3
"""Validate checked-in archives and extract only required client payloads."""
import argparse, hashlib, io, json, struct, zipfile
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
def archive(name):
    item = next(x for x in json.loads((ROOT / "assets/new_asset_packs.json").read_text()) if x["name"] == name)
    data = b"".join((ROOT / p["path"]).read_bytes() for p in item["files"])
    if len(data) != item["bytes"] or hashlib.sha256(data).hexdigest() != item["sha256"]:
        raise ValueError("Archive hash mismatch: " + name)
    return zipfile.ZipFile(io.BytesIO(data))
def vfx_payloads():
    result = {}
    with archive("STS_Shared_Skill_VFX_v1.zip") as z:
        manifest = json.loads(z.read("manifest.json"))
        expected = {"meme_star", "meme_star_contact", "petir_chain", "petir_contact",
                    "aura_api_back", "aura_api_front", "meteor_fall", "meteor_blast",
                    "drone_hover", "drone_fire", "drone_pulse", "drone_contact"}
        assert {a["id"] for a in manifest["animations"]} == expected
        for a in manifest["animations"]:
            data = z.read(a["atlas"])
            assert hashlib.sha256(data).hexdigest() == a["sha256"]
            w,h = a["cell"]; n=a["frames"]; cols=a["columns"]
            assert data[:8] == b"\x89PNG\r\n\x1a\n"
            assert struct.unpack(">II",data[16:24]) == (w*cols,h*((n+cols-1)//cols))
            result["shared_" + a["id"] + ".png"] = data
    return result

def extract_vfx(out):
    for name,data in vfx_payloads().items(): (out/name).write_bytes(data)
    print("Verified 12 shared VFX sheets")
def main():
    p=argparse.ArgumentParser(); p.add_argument("--output", type=Path, required=True)
    out=p.parse_args().output; out.mkdir(parents=True, exist_ok=True)
    extract_vfx(out)
if __name__ == "__main__":
    main()
