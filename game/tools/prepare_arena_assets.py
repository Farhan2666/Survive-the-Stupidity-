#!/usr/bin/env python3
"""Prepare verified atlas payloads and static XL placement data from the original pack."""
import argparse, json, struct
from pathlib import Path
from prepare_shared_assets import archive, ROOT

def png_size(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise ValueError("Invalid PNG")
    return struct.unpack(">II", data[16:24])

def floats(values):
    return "[" + ",".join(f"{float(x):.6f}" for x in values) + "]"

def prepare():
    with archive("STS_Open_Arena_Asset_Pack_v2.zip") as z:
        layout = json.loads(z.read("maps/arena_xl/layout.json"))
        sprite_meta = json.loads(z.read("sprites.json"))
        sprites = sprite_meta["sprites"]
        tiles = json.loads(z.read("tileset.json"))
        objects = layout["objects"]
        assert layout["world_size"] == [5200,3600]
        assert layout["player_spawn"] == [2600,1800]
        assert (layout["tile_size"],layout["width"],layout["height"]) == (32,163,113)
        assert len(objects)==917 and len(sprites)==119 and len(tiles["tiles"])==92
        ground = z.read("maps/arena_xl/ground.u8")
        expected = bytes(tiles["tiles"][name]["index"] for row in layout["ground"] for name in row)
        assert ground==expected and len(ground)==163*113 and max(ground)<92
        atlas=z.read(sprite_meta["atlas"]);tile_atlas=z.read(tiles["atlas"])
        assert png_size(atlas)==(1024,1024) and png_size(tile_atlas)==(256,384)
        for t in tiles["tiles"].values():
            i=t["index"]
            assert t["rect"]==[(i%8)*32,(i//8)*32,32,32]
        groups={"ground":[],"objects":[]}
        rects=[]
        for o in objects:
            s=sprites[o["asset"]];x,y=o["x"],o["y"];scale=o["scale"]
            sx,sy,w,h=s["atlas_rect"];ax,ay=s["anchor"]
            assert s["size"]==[w,h] and sx>=0 and sy>=0 and sx+w<=1024 and sy+h<=1024
            assert 0<scale<=2 and 0<=x<=5200 and 0<=y<=3600
            if o["solid"]:
                assert o["layer"]=="objects"
                rects.append(o["collision_rect"])
            if o["flip_x"]: ax=w-ax
            dest=[x-ax*scale,y-ay*scale,w*scale,h*scale]
            groups[o["layer"]].append((y,"    Prop{depth:"+f"{float(y):.6f}"+",dest:"+floats(dest)+",src:"+floats([sx,sy,w,h])+",flip:"+str(o["flip_x"]).lower()+"},\n"))
        assert len(groups["ground"])==782 and len(groups["objects"])==135 and len(rects)==63
        # The headless core has no Python dependency. Ensure its checked-in data
        # matches the source layout exactly before compiling the client.
        footprints="// Generated from Open Arena V2 XL; build-time check rejects divergence.\nconst FOOTPRINTS:[[f32;4];63]=[\n"
        footprints+="".join("    ["+",".join(f"{n}." for n in q)+"],\n" for q in rects)+"];\n"
        assert footprints==(ROOT/"game/src/arena_footprints.rs").read_text(), "Core collision data diverged from map"
        rows=[]
        for layer,ident in [("ground","GROUND_PROPS"),("objects","SCENE_PROPS")]:
            group=sorted(groups[layer],key=lambda v:v[0])
            rows.append(f"static {ident}:[Prop;{len(group)}]=[\n"+"".join(v[1] for v in group)+"];\n")
        return {"arena_tiles.png":tile_atlas,"arena_props.png":atlas,"arena_ground.u8":ground,
                "arena_scene.rs":"".join(rows).encode("utf-8")}

def main():
    parser=argparse.ArgumentParser();parser.add_argument("--output",type=Path,required=True)
    out=parser.parse_args().output;out.mkdir(parents=True,exist_ok=True)
    for name,data in prepare().items(): (out/name).write_bytes(data)
    print("Verified XL: 92 tiles, 917 placements, 63 collision footprints")
if __name__=="__main__": main()
