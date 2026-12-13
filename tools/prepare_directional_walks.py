"""Draft directional walk atlases made from the original Batch 03 pose pixels.

No new dependency, network access, portrait replacement, or whole-sprite rotation.
Original directions are kept. W is mirrored from E; missing rear diagonals
use inverse pixel sampling of the original north pose and east silhouette.
Derived art still needs visual QA.
"""
import math
import struct
import zlib

CELL = 128
FRAMES = 16
DIRS = ("N", "NE", "E", "SE", "S", "SW", "W", "NW")
VECTORS = ((0,-1),(.707,-.707),(1,0),(.707,.707),(0,1),(-.707,.707),(-1,0),(-.707,-.707))
SIGNATURE = b"\x89PNG\r\n\x1a\n"


def _paeth(a, b, c):
    p = a + b - c
    da, db, dc = abs(p-a), abs(p-b), abs(p-c)
    return a if da <= db and da <= dc else b if db <= dc else c


def decode_rgba(png):
    if not png.startswith(SIGNATURE):
        raise ValueError("Invalid PNG")
    pos, chunks, size = 8, [], None
    while pos + 12 <= len(png):
        n = struct.unpack_from(">I", png, pos)[0]
        kind = png[pos+4:pos+8]
        data = png[pos+8:pos+8+n]
        if len(data) != n or pos+12+n > len(png):
            raise ValueError("Truncated PNG")
        crc = struct.unpack_from(">I", png, pos+8+n)[0]
        if zlib.crc32(kind+data) != crc:
            raise ValueError("PNG checksum mismatch")
        if kind == b"IHDR":
            w,h,depth,color,comp,filt,interlace = struct.unpack(">IIBBBBB", data)
            if (depth,color,comp,filt,interlace) != (8,6,0,0,0):
                raise ValueError("Expected noninterlaced 8-bit RGBA pose art")
            if w != CELL or h not in (5*CELL, 8*CELL):
                raise ValueError("Unexpected original pose dimensions")
            size = (w,h)
        elif kind == b"IDAT":
            chunks.append(data)
        elif kind == b"IEND":
            break
        pos += n+12
    if size is None:
        raise ValueError("Missing PNG IHDR")
    w,h = size
    pitch = w*4
    raw = zlib.decompress(b"".join(chunks))
    if len(raw) != (pitch+1)*h:
        raise ValueError("Unexpected PNG data length")
    rows, prev = [], bytearray(pitch)
    for y in range(h):
        start = y*(pitch+1)
        typ = raw[start]
        row = bytearray(raw[start+1:start+1+pitch])
        if typ not in range(5):
            raise ValueError("Unknown PNG filter")
        if typ:
            for x in range(pitch):
                a = row[x-4] if x >= 4 else 0
                b = prev[x]
                c = prev[x-4] if x >= 4 else 0
                pred = a if typ == 1 else b if typ == 2 else (a+b)//2 if typ == 3 else _paeth(a,b,c)
                row[x] = (row[x]+pred)&255
        rows.append(bytes(row))
        prev = row
    return rows


def _chunk(kind, data):
    return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))


def encode_rgba(rows, width):
    if any(len(row) != width*4 for row in rows):
        raise ValueError("Invalid row width")
    header = struct.pack(">IIBBBBB",width,len(rows),8,6,0,0,0)
    data = zlib.compress(b"".join(b"\0"+bytes(row) for row in rows), 9)
    return SIGNATURE+_chunk(b"IHDR",header)+_chunk(b"IDAT",data)+_chunk(b"IEND",b"")


def _mirror(rows):
    return [b"".join(row[x:x+4] for x in range((CELL-1)*4,-1,-4)) for row in rows]


def _bounds(row):
    xs = [x for x in range(CELL) if row[4*x+3] > 0]
    return (xs[0], xs[-1]) if xs else None


def _rear_three_quarter(back, east, sign):
    """Use original rear pixels with the matching profile's silhouette depth.

    Inverse nearest sampling preserves pixel colors and avoids holes caused by
    forward compression. Taper the perspective offset to the original feet.
    """
    if sign not in (-1, 1):
        raise ValueError("Rear direction sign must be -1 or 1")
    result = []
    for y, row in enumerate(back):
        bounds = _bounds(row)
        out = bytearray(CELL*4)
        if bounds is None:
            result.append(bytes(out))
            continue
        lo, hi = bounds
        width = hi-lo+1
        profile = _bounds(east[y])
        depth = profile[1]-profile[0]+1 if profile else width*.72
        shift = abs((profile[0]+profile[1])*.5-64.) if profile else 0.
        taper = max(0., min(1., (120-y)/38.))
        projected = max(1, min(CELL, round(width*(1-.26*taper)+depth*.26*taper)))
        center = (lo+hi)*.5 + sign*taper*max(1., min(5., 2.+shift*.25))
        left = max(0, min(CELL-projected, round(center-(projected-1)*.5)))
        for dx in range(projected):
            sx = lo + min(width-1, int((dx+.5)*width/projected))
            out[4*(left+dx):4*(left+dx)+4] = row[4*sx:4*sx+4]
        result.append(bytes(out))
    return result


def _put(row,x,pixel,shade=1.0):
    if not 0 <= x < CELL or not pixel[3]:
        return
    if shade != 1.0:
        pixel = bytes((round(pixel[0]*shade),round(pixel[1]*shade),round(pixel[2]*shade),pixel[3]))
    row[4*x:4*x+4] = pixel


def _stride(pose, direction, frame):
    if frame == 0:
        return pose
    theta = 2*math.pi*frame/FRAMES
    phase, lift = math.sin(theta), math.cos(theta)
    vx,vy = VECTORS[direction]
    bob = -round(abs(phase)*2)
    out = [bytearray(CELL*4) for _ in range(CELL)]
    hip = 90
    height = 29
    # Infer actual trouser bounds from the archived original, not the canvas.
    xs = [x for y in range(97,120) for x in range(CELL) if pose[y][x*4+3] > 48]
    if not xs:
        raise ValueError("Original pose has no lower-body pixels")
    mid = (min(xs)+max(xs))//2
    side = direction in (2,6)
    # Far leg first; separate front/back legs, duplicate the overlapping
    # side-view leg behind the near leg. Move joints, not the entire portrait.
    order = (-1,1) if vx >= 0 else (1,-1)
    for sign in order:
        swing = sign*phase
        foot_x = 8*vx*swing + 1.5*sign*abs(phase)
        foot_y = 5*vy*swing - 3*max(0.,sign*lift)*abs(phase)
        far = side and sign == order[0]
        shade = .83 if far else 1.
        scale = (height+foot_y-bob)/height
        # Inverse sampling keeps each leg connected without skipped scanlines.
        for y in range(max(0,hip+bob),min(CELL,math.ceil(hip+bob+height*scale)+2)):
            sy = hip+round((y-hip-bob)/scale)
            if not hip <= sy < CELL:
                continue
            w = max(0.,min(1.,(sy-hip)/height))
            shift = round(foot_x*w)
            for x in range(CELL):
                if not side and ((sign < 0 and x > mid+1) or (sign > 0 and x < mid-1)):
                    continue
                pixel = pose[sy][x*4:x*4+4]
                _put(out[y],x+shift,pixel,shade)
    # Original head, upper torso and sleeves; modest opposite arm swing
    # and bob, anchored to the same pelvis. No palette or face replacements.
    for y in range(hip+2):
        ty = y+bob
        if not 0 <= ty < CELL:
            continue
        for x in range(CELL):
            pixel = pose[y][x*4:x*4+4]
            if not pixel[3]:
                continue
            arm = max(0.,min(1.,(y-70)/17))*max(0.,min(1.,(abs(x-mid)-12)/10))
            shift = round(2*arm*phase*(-1 if x<mid else 1)*vx)
            _put(out[ty],x+shift,pixel)
    return [bytes(row) for row in out]


def generate_walk(png, meta, character):
    expected = {"character":character,"animation":"pose","frame_width":CELL,
                "frame_height":CELL,"anchor_px":[64,120]}
    for key,value in expected.items():
        if meta.get(key) != value:
            raise ValueError(f"{character}: unexpected pose {key}")
    dirs = meta["directions"]
    expected_dirs = set(DIRS) if character == "mas_pisang" else {"N","E","SE","S","SW"}
    if set(dirs) != expected_dirs:
        raise ValueError(f"{character}: changed original directions")
    rows = decode_rgba(png)
    if len(rows) != len(dirs)*CELL:
        raise ValueError(f"{character}: changed pose sheet height")
    poses = {}
    seen = set()
    for direction,d in dirs.items():
        row = d["row"]
        if row in seen or not 0 <= row < len(dirs) or d["frames"] != [{"x":0,"y":row*CELL,"w":CELL,"h":CELL}]:
            raise ValueError(f"{character}: unexpected original pose mapping")
        seen.add(row)
        poses[direction] = rows[row*CELL:(row+1)*CELL]
    if "W" not in poses:
        poses["W"] = _mirror(poses["E"])
        poses["NE"] = _rear_three_quarter(poses["N"],poses["E"],1)
        poses["NW"] = _rear_three_quarter(poses["N"],poses["E"],-1)
    if len({b"".join(poses[name]) for name in DIRS}) != len(DIRS):
        raise ValueError(f"{character}: duplicate directional poses")
    atlas = []
    for direction,name in enumerate(DIRS):
        frames = [_stride(poses[name],direction,f) for f in range(FRAMES)]
        if len({b"".join(frame) for frame in frames}) < 8:
            raise ValueError(f"{character}/{name}: insufficient distinct stride frames")
        if any(not any(row[3::4] and any(row[3::4]) for row in frame) for frame in frames):
            raise ValueError(f"{character}/{name}: blank stride frame")
        for y in range(CELL):
            atlas.append(b"".join(frame[y] for frame in frames))
    return encode_rgba(atlas,CELL*FRAMES)
