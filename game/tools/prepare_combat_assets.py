"""Original pixel combat atlases. Standard library only; no external images.

Each cell is 48x48 RGBA, transparent, anchored at its center. Eight columns.
These are authored raster shapes and animations, not character portraits.
"""
import argparse
import math
import struct
import zlib
from pathlib import Path

S = 48
COLS = 8
INK = (20, 24, 35, 255)
CLEAR = (0, 0, 0, 0)
def rgba(rgb):
    return (*rgb, 255)
def image():
    return bytearray(S*S*4)
def put(a, x, y, c):
    if 0 <= x < S and 0 <= y < S:
        p = (y*S+x)*4
        a[p:p+4] = bytes(c)
def rect(a, x, y, w, h, c):
    for yy in range(y, y+h):
        for xx in range(x, x+w):
            put(a, xx, yy, c)
def ellipse(a, x, y, rx, ry, c):
    if rx <= 0 or ry <= 0:
        return
    for yy in range(math.floor(y-ry), math.ceil(y+ry)+1):
        for xx in range(math.floor(x-rx), math.ceil(x+rx)+1):
            if ((xx-x)/rx)**2+((yy-y)/ry)**2 <= 1:
                put(a, xx, yy, c)
def poly(a, pts, c):
    for y in range(math.floor(min(p[1] for p in pts)), math.ceil(max(p[1] for p in pts))+1):
        for x in range(math.floor(min(p[0] for p in pts)), math.ceil(max(p[0] for p in pts))+1):
            inside = False
            px, py = x+.5, y+.5
            for i, (ax, ay) in enumerate(pts):
                bx, by = pts[i-1]
                if (ay > py) != (by > py) and px < (bx-ax)*(py-ay)/(by-ay)+ax:
                    inside = not inside
            if inside:
                put(a,x,y,c)
def line(a, x, y, xx, yy, r, c):
    n = max(1, math.ceil(max(abs(xx-x),abs(yy-y))))
    for i in range(n+1):
        ellipse(a,round(x+(xx-x)*i/n),round(y+(yy-y)*i/n),r,r,c)

def bike(f):
    a=image(); t=f*math.tau/16
    # Scooter, with silhouette, steel rims, turquoise fairing, lamp, seat and exhaust.
    y=round(math.sin(t)*1)
    for x in (12,36):
        ellipse(a,x,33+y,8,8,INK)
        ellipse(a,x,33+y,6,6,rgba((52,60,72)))
        ellipse(a,x,33+y,4,4,rgba((154,170,181)))
        for j in range(4):
            q=t+j*math.pi/2
            line(a,x,33+y,x+round(math.cos(q)*4),33+y+round(math.sin(q)*4),1,rgba((66,85,100)))
        ellipse(a,x,33+y,1,1,rgba((228,236,238)))
    poly(a,[(5,26+y),(8,19+y),(19,18+y),(25,24+y),(31,23+y),(30,15+y),(34,12+y),(42,15+y),(43,23+y),(39,29+y),(24,32+y),(13,30+y)],INK)
    poly(a,[(8,25+y),(10,21+y),(19,20+y),(24,26+y),(32,25+y),(33,18+y),(40,17+y),(41,23+y),(37,27+y),(23,30+y),(13,28+y)],rgba((23,126,133)))
    poly(a,[(10,21+y),(18,20+y),(22,23+y),(20,25+y),(10,25+y)],rgba((60,201,188)))
    poly(a,[(32,18+y),(39,17+y),(40,20+y),(36,22+y),(32,22+y)],rgba((83,221,201)))
    line(a,34,21+y,36,32+y,2,rgba((155,173,177)))
    rect(a,13,28+y,14,2,rgba((79,105,118)))
    poly(a,[(9,19+y),(12,15+y),(23,15+y),(26,19+y),(21,21+y),(10,21+y)],INK)
    rect(a,12,16+y,10,2,rgba((88,78,89)))
    rect(a,34,10+y,2,5,INK); rect(a,32,10+y,8,2,INK)
    rect(a,37,15+y,4,3,rgba((255,232,133)))
    rect(a,7,24+y,3,3,rgba((216,72,68)))
    rect(a,10,31+y,11,3,rgba((120,132,145)))
    rect(a,11,31+y,8,1,rgba((207,217,219)))
    rect(a,6,31+y,4,2,INK)
    for j in range(3):
        x=5-((f+j*3)%5)
        rect(a,x,32+y+(j%2),2,1,rgba((106,135,143)))
    return a

def mini(f):
    a=image(); t=f*math.tau/16; b=round(abs(math.sin(t))*2)
    # Curved little banana creature, cap, eyes, booted feet, animated walk and arms.
    line(a,19,34-b,17+round(3*math.sin(t)),40,2,INK)
    line(a,28,34-b,30-round(3*math.sin(t)),40,2,INK)
    rect(a,13+round(3*math.sin(t)),40,8,3,rgba((75,49,39)))
    rect(a,27-round(3*math.sin(t)),40,8,3,rgba((75,49,39)))
    pts=[(12,8-b),(17,11-b),(17,19-b),(22,26-b),(30,25-b),(34,18-b),(35,11-b),(40,9-b),(41,14-b),(37,28-b),(31,35-b),(23,37-b),(15,33-b),(10,24-b),(9,15-b)]
    poly(a,pts,INK)
    poly(a,[(12,12-b),(15,14-b),(15,20-b),(22,29-b),(30,28-b),(35,21-b),(37,12-b),(39,13-b),(36,27-b),(30,33-b),(23,35-b),(17,31-b),(12,24-b)],rgba((221,151,35)))
    poly(a,[(12,14-b),(15,14-b),(16,21-b),(22,27-b),(29,27-b),(33,23-b),(35,16-b),(35,25-b),(29,31-b),(22,32-b),(15,27-b)],rgba((255,221,91)))
    line(a,14,16-b,17,25-b,1,rgba((255,244,169)))
    rect(a,10,8-b,5,3,rgba((92,123,61))); rect(a,36,8-b,4,3,rgba((99,75,39)))
    rect(a,21,24-b,2,3,INK); rect(a,27,24-b,2,3,INK)
    rect(a,24,29-b,3,1,rgba((109,62,41)))
    arm=round(3*math.sin(t))
    line(a,17,30-b,9,30-b+arm,2,INK); ellipse(a,9,30-b+arm,2,2,rgba((255,222,101)))
    line(a,30,30-b,39,29-b-arm,2,INK); ellipse(a,39,29-b-arm,2,2,rgba((255,222,101)))
    return a

def drone(f):
    a=image(); t=f*math.tau/16; b=round(math.sin(t)*1)
    for x,y in ((10,10+b),(38,10+b),(10,35+b),(38,35+b)):
        line(a,24,23+b,x,y,3,INK)
        line(a,24,23+b,x,y,1,rgba((108,130,142)))
        ellipse(a,x,y,7,5,INK);ellipse(a,x,y,5,3,rgba((78,108,121)))
        for q in (t,t+math.pi):
            line(a,x,y,x+round(6*math.cos(q)),y+round(4*math.sin(q)),1,rgba((179,219,221)))
        ellipse(a,x,y,2,2,rgba((53,66,80)))
    poly(a,[(14,19+b),(20,13+b),(29,13+b),(35,19+b),(35,28+b),(28,34+b),(20,34+b),(13,27+b)],INK)
    poly(a,[(16,19+b),(21,15+b),(28,15+b),(32,20+b),(32,27+b),(27,31+b),(21,31+b),(16,26+b)],rgba((69,96,112)))
    poly(a,[(17,20+b),(22,16+b),(28,16+b),(31,20+b),(26,23+b),(19,23+b)],rgba((134,173,177)))
    rect(a,20,24+b,9,5,INK);rect(a,22,25+b,5,3,rgba((77,234,202)))
    rect(a,24,25+b,2,1,rgba((219,255,227)))
    return a

def oil_drop(f):
    a=image(); t=f*math.tau/16; x=round(math.sin(t)*2)
    poly(a,[(25+x,5),(31+x,15),(38+x,26),(35+x,35),(29+x,40),(17+x,40),(10+x,34),(10+x,25),(18+x,15)],INK)
    poly(a,[(25+x,10),(29+x,18),(35+x,27),(32+x,34),(27+x,37),(18+x,37),(13+x,32),(13+x,26),(20+x,17)],rgba((48,43,62)))
    poly(a,[(24+x,14),(21+x,22),(17+x,28),(19+x,32),(23+x,33),(26+x,30),(21+x,28),(24+x,23)],rgba((97,82,110)))
    rect(a,18+x,27,3,2,rgba((156,137,150)))
    return a

def oil_pool(f):
    a=image(); t=f*math.tau/24
    pts=[]
    for j in range(32):
        q=j*math.tau/32
        r=1+.08*math.sin(q*5+t)+.06*math.cos(q*3-t)
        pts.append((24+21*r*math.cos(q),24+18*r*math.sin(q)))
    poly(a,pts,(17,16,25,220))
    poly(a,[(24+(x-24)*.88,24+(y-24)*.88) for x,y in pts],(55,45,68,235))
    for j in range(3):
        q=t+j*2.1;x=round(24+11*math.cos(q));y=round(24+9*math.sin(q))
        ellipse(a,x,y,4,2,(110,91,125,220))
        ellipse(a,x+1,y+1,3,1,(53,44,69,240))
    line(a,11,17,17,13,1,(157,132,147,180))
    line(a,29,33,35,29,1,(106,101,133,190))
    return a

def mini_shot(f):
    a=image();t=f*math.tau/16
    ellipse(a,24,24,12,5,INK)
    ellipse(a,24,24,10,3,rgba((238,177,42)))
    rect(a,20,22,8,2,rgba((255,237,147)))
    rect(a,33,23,3,2,rgba((121,79,35)))
    rect(a,5+(f%4),24,5,1,rgba((234,198,70)))
    return a

def drone_shot(f):
    a=image()
    poly(a,[(7,23),(22,18),(37,20),(42,24),(37,28),(22,30),(7,25)],INK)
    poly(a,[(11,24),(24,20),(37,22),(39,24),(37,26),(24,28)],rgba((29,151,143)))
    rect(a,23,23,13,2,rgba((182,255,222))); rect(a,4+f%5,24,4,1,rgba((78,189,179)))
    return a

def fragments(kind,f):
    a=image(); t=f/15
    # Theme-specific particles with original palettes, radii and silhouettes.
    palettes={
        "palm":((91,58,38),(163,105,61),(69,146,65),(158,193,82)),
        "paper":((144,151,163),(240,230,205),(255,253,232),(151,112,73)),
        "banana":((151,103,33),(248,188,52),(255,236,128),(114,144,61)),
        "mini":((114,77,39),(222,149,39),(255,225,97),(139,163,70)),
        "bike":((67,77,88),(110,137,145),(79,205,188),(214,226,222)),
        "drone":((53,67,81),(100,146,152),(75,225,191),(220,249,224)),
        "oil":((30,24,41),(68,54,83),(118,98,136),(163,133,151)),
    }
    c=palettes[kind]; alpha=round(255*(1-.78*t))
    def col(i):return (*c[i],alpha)
    if kind in ("palm","oil","bike"):
        r=round(4+13*math.sin(t*math.pi/2))
        ellipse(a,24,25,r,max(2,round(r*.53)),col(0))
        ellipse(a,24,24,max(1,r-3),max(1,round(r*.36)),col(1))
        if kind=="oil":
            for j in range(5):
                q=j*math.tau/5+.3
                x=round(24+math.cos(q)*(3+16*t));y=round(24+math.sin(q)*(3+13*t))
                ellipse(a,x,y,2,3,col(2));put(a,x,y-1,col(3))
    for j in range(9):
        q=j*math.tau/9+.31; r=3+17*t
        x=round(24+math.cos(q)*r);y=round(24+math.sin(q)*r*.85)
        if kind=="paper":
            poly(a,[(x-2,y-2),(x+2,y-3),(x+3,y+2),(x-1,y+3)],col(0))
            poly(a,[(x-1,y-2),(x+2,y-2),(x+2,y+1),(x,y+2)],col(2))
        elif kind in ("banana","mini"):
            poly(a,[(x-3,y-2),(x-1,y+1),(x+2,y),(x+3,y-3),(x+3,y+2),(x,y+3),(x-3,y+1)],col(1))
            put(a,x,y,col(2))
        elif kind=="palm":
            if j%2:
                poly(a,[(x-3,y+1),(x,y-3),(x+4,y-1),(x+1,y+2)],col(2))
                put(a,x,y,col(3))
            else:rect(a,x-1,y-1,3,3,col(1))
        else:
            ellipse(a,x,y,max(1,3-round(t*2)),max(1,2-round(t)),col(2))
            put(a,x,y,col(3))
    return a

def chunk(kind, data):
    return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data)&0xffffffff)
def atlas(frames):
    assert len(frames)%COLS==0 and len(set(bytes(f) for f in frames))>=4
    assert all(len(f)==S*S*4 and any(f[3::4]) and f[3]==0 for f in frames)
    w,h=S*COLS,S*(len(frames)//COLS)
    out=bytearray()
    for y in range(h):
        out.append(0)
        for c in range(COLS):
            f=frames[(y//S)*COLS+c]; start=(y%S)*S*4
            out.extend(f[start:start+S*4])
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,6,0,0,0))+chunk(b"IDAT",zlib.compress(bytes(out),9))+chunk(b"IEND",b"")
def generate():
    jobs={"bike":(16,bike),"mini":(16,mini),"drone":(16,drone),"oil_drop":(16,oil_drop),"oil_pool":(24,oil_pool),
          "mini_shot":(16,mini_shot),"drone_shot":(16,drone_shot)}
    for kind in ("palm","paper","banana","mini","bike","drone","oil"):
        jobs[kind+"_hit"]=(16,lambda f,k=kind:fragments(k,f))
    # Repeated rotor/spoke poses are intentional, so only assert 4 unique frames for loops.
    return {"combat_"+name+".png":atlas([fn(i) for i in range(n)]) for name,(n,fn) in jobs.items()}
def main():
    p=argparse.ArgumentParser();p.add_argument("--output",required=True,type=Path);a=p.parse_args()
    a.output.mkdir(parents=True,exist_ok=True)
    for name,data in generate().items():
        (a.output/name).write_bytes(data)
    print("Generated original combat atlases")
if __name__=="__main__":
    main()
