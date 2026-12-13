#!/usr/bin/env python3
"""Validate original V2 and losslessly extract 2x pixel-grid runtime sheets."""
import argparse, hashlib, io, json, zipfile
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
NAME = "STS_Enemy_Asset_Pack_V2.zip"
TYPES = ("mahasiswa", "ojol", "masyarakat")
DIRECTIONS = ("N", "NE", "E", "SE", "S", "SW", "W", "NW")
STATES = {"idle": (8, 7, True), "walk": (13, 12, True), "run": (13, 18, True),
          "attack": (14, 18, False), "hurt": (6, 15, False), "death": (12, 13, False)}

def enemy_payloads(root=ROOT):
    entry = next(x for x in json.loads((root/"assets/new_asset_packs.json").read_text()) if x["name"] == NAME)
    chunks = []
    for part in entry["files"]:
        blob = (root/part["path"]).read_bytes()
        if len(blob) != part["bytes"] or hashlib.sha1(b"blob "+str(len(blob)).encode()+b"\0"+blob).hexdigest() != part["git_blob_sha"]:
            raise ValueError("Enemy V2 blob mismatch: "+part["path"])
        chunks.append(blob)
    data = b"".join(chunks)
    if len(data) != entry["bytes"] or hashlib.sha256(data).hexdigest() != entry["sha256"]:
        raise ValueError("Enemy V2 archive mismatch")
    result = {}
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        if len(z.namelist()) != entry["zip_entries"] or len(set(z.namelist())) != len(z.namelist()) or z.testzip() is not None:
            raise ValueError("Enemy V2 ZIP invalid")
        manifest = json.loads(z.read("manifest.json"))
        assert set(manifest["types"]) == set(TYPES)
        assert manifest["frame_size"] == [128,128] and manifest["anchor_px"] == [64,120]
        assert tuple(manifest["direction_order"]) == DIRECTIONS
        for kind in TYPES:
            info = manifest["types"][kind]
            meta = json.loads(z.read(info["metadata"]))
            assert meta["id"] == kind and meta["rows"] == 8
            assert (meta["frame_width"],meta["frame_height"]) == (128,128)
            assert meta["anchor_px"] == [64,120] and tuple(meta["direction_order"]) == DIRECTIONS
            assert set(meta["animations"]) == set(info["states"]) == set(STATES)
            for state,(n,fps,loop) in STATES.items():
                a = meta["animations"][state]
                assert (a["frames_per_direction"],a["fps"],a["loop"]) == (n,fps,loop)
                assert a["sheet"] == state+".png"
                for row,d in enumerate(DIRECTIONS):
                    assert a["frames"][d] == [[128*i,128*row,128,128] for i in range(n)]
                raw = z.read("enemies/"+kind+"/"+a["sheet"])
                assert hashlib.sha256(raw).hexdigest() == a["sha256"] == info["states"][state]["sha256"]
                with Image.open(io.BytesIO(raw)) as image:
                    assert image.mode == "RGBA" and image.size == (128*n,1024)
                    # Every source pixel is a 2x2 block; reject any lossy reduction.
                    small = image.resize((64*n,512), Image.Resampling.NEAREST)
                    assert small.resize(image.size,Image.Resampling.NEAREST).tobytes() == image.tobytes()
                    for row in range(8):
                        for col in range(n):
                            assert small.crop((64*col,64*row,64*(col+1),64*(row+1))).getchannel("A").getbbox()
                    out = io.BytesIO()
                    small.save(out,format="PNG",compress_level=6)
                    result["enemy_"+kind+"_"+state+".png"] = out.getvalue()
    assert len(result) == 18
    return result

def main():
    p=argparse.ArgumentParser();p.add_argument("--output",required=True,type=Path)
    out=p.parse_args().output;out.mkdir(parents=True,exist_ok=True)
    for name,data in enemy_payloads().items(): (out/name).write_bytes(data)
    print("Verified 18 enemy V2 textures (lossless 64px runtime cells)")
if __name__ == "__main__": main()
