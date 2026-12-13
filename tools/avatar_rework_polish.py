#!/usr/bin/env python3
"""Polished directional walk art from original poses and moving reference frames."""
import argparse
import io
import hashlib
import json
from pathlib import Path
import numpy as np
from PIL import Image
from avatar_rework_candidate import cell, seam_donor, shirt_info, center_head, skin_rgb, garment_rgb, rear, NAMES, TARGETS, NECKS

REF_NECK=(63,65,66,66,69,68,65,64)
CUT={
 'mas_pisang':(60,60,60,60,62,61,60,60),
 'bang_migas':(59,59,61,61,62,61,61,59),
 'si_traktor':(60,59,60,62,63,62,60,59),
}
BADGE_WINDOWS={2:(57,77),3:(46,80),4:(58,82),5:(54,74),6:(49,69)}
DIRECTIONS=("N","NE","E","SE","S","SW","W","NW")
PIXEL_HASH={
    "mas_pisang":"ca3ac08cb57e35bbb6658e4f68fdc05519757f269eac03e07c8fe8c2f32273e8",
    "bang_migas":"9f3b630a77fd1c0d2661d734dfb723e15c7dc404098e547ac218bea3f251be75",
    "si_traktor":"3de99e73536b5f3bfc0a829983877c253c89f4028581a7364da9a846985bfe64",
}

def clean_badge(a,row,sn,dw):
    if row not in BADGE_WINDOWS:return a.copy()
    out=a.copy();rgb=a[:,:,:3].astype(int);r,g,b=rgb.transpose(2,0,1);al=a[:,:,3]
    lo,hi=BADGE_WINDOWS[row]
    seed=(r>125)&(r-g>55)&(r-b>45)&(r-g>2.2*(g-b)+22)&(al>128)
    seed[:sn+3]=False;seed[min(91,dw+1):]=False;seed[:,:lo]=False;seed[:,hi+1:]=False
    cloth=(al>128)&garment_rgb(rgb)&(r-g<27)
    mask=np.zeros_like(seed)
    for y,x in np.argwhere(seed):
        local=cloth[max(0,y-3):y+4,max(0,x-3):x+4]
        if local.sum()>=7:
            mask[max(sn+3,y-1):min(dw+1,y+2),max(lo,x-1):min(hi+1,x+2)]=True
    mask &= (al>0)&((r-g>28)&(r-b>18)&(r-g>1.8*(g-b)+16))
    good=cloth&~mask
    for y,x in np.argwhere(mask):
        yy,xx=np.where(good[max(0,y-4):y+5,max(0,x-5):x+6]);yy+=max(0,y-4);xx+=max(0,x-5)
        if len(xx):
            rank=np.argsort((xx-x)**2+2*(yy-y)**2)[:5];out[y,x,:3]=np.median(a[yy[rank],xx[rank],:3],axis=0).astype(np.uint8)
    return out

def components(mask,diagonal=True):
    remaining=set(map(tuple,np.argwhere(mask)))
    offsets=((-1,0),(1,0),(0,-1),(0,1),(-1,-1),(-1,1),(1,-1),(1,1)) if diagonal else ((-1,0),(1,0),(0,-1),(0,1))
    while remaining:
        first=remaining.pop();group=[first];stack=[first]
        while stack:
            y,x=stack.pop()
            for dy,dx in offsets:
                p=(y+dy,x+dx)
                if p in remaining:remaining.remove(p);stack.append(p);group.append(p)
        yield group

def remove_residue(out,row,tn):
    if row not in BADGE_WINDOWS:return
    rgb=out[:,:,:3].astype(int);r,g,b=rgb.transpose(2,0,1);alpha=out[:,:,3]
    warm=(r>g+12)&(r>b+12)&(alpha>128);warm[:tn+4]=False
    cloth=garment_rgb(rgb)&(alpha>128)&(r-g<20)
    lo,hi=BADGE_WINDOWS[row]
    for group in components(warm):
        if len(group)>30:continue
        ys,xs=np.array(group).T
        if ys.min()<tn+5 or ys.max()>tn+24 or xs.min()<lo-2 or xs.max()>hi+2:continue
        if not any((r[y,x]-g[y,x])>23 for y,x in group):continue
        for y,x in group:
            y0=max(0,y-3);x0=max(0,x-3);samples=rgb[y0:y+4,x0:x+4][cloth[y0:y+4,x0:x+4]]
            if len(samples)>=10:out[y,x,:3]=np.median(samples,axis=0).astype(np.uint8)

def close_neck_seam(out,tn):
    lo=max(0,tn-12);hi=min(128,tn+10)
    opaque=out[:,:,3]>128
    band=opaque[lo:hi]
    for group in components(~band,diagonal=False):
        if len(group)>40 or any(y==0 or y==hi-lo-1 or x==0 or x==127 for y,x in group):continue
        for yy,x in group:
            y=yy+lo
            above=next((out[y-i,x] for i in range(1,5) if y-i>=0 and opaque[y-i,x]),None)
            below=next((out[y+i,x] for i in range(1,5) if y+i<128 and opaque[y+i,x]),None)
            if above is None or below is None:continue
            out[y,x]=above if int(above[:3].sum())<int(below[:3].sum()) else below
            out[y,x,3]=255
    for group in components(out[:,:,3]>128):
        if len(group)<=4:
            for y,x in group:out[y,x]=0

def head_only(t,cut,row):
    h=t.copy();h[cut+2:]=0
    if row in (2,3,4,5,6):
        rgb=t[:,:,:3].astype(int);skin=skin_rgb(rgb)&(t[:,:,3]>0)
        near=skin.copy()
        for oy,ox in ((1,0),(-1,0),(0,1),(0,-1),(1,1),(-1,-1),(1,-1),(-1,1)):
            near |= np.roll(np.roll(skin,oy,0),ox,1)
        for y in range(cut-5,cut+2):
            cloth=garment_rgb(rgb[y])
            h[y,cloth&~near[y]]=0
            if y>=cut-1:h[y,~near[y]]=0
    else:
        for y in range(cut-2,cut+2):h[y,garment_rgb(t[y,:,:3])]=0
    return h

def retarget(d,t,back,n,row,neck):
    sn=seam_donor(d);dw,dm=shirt_info(d,sn);tw,tm=shirt_info(t,neck)
    cut=CUT[n][row];dy=sn-REF_NECK[row];tn=neck+dy
    dc=center_head(d,sn);tc=center_head(t,neck);dx=round(dc-tc)
    scale={'mas_pisang':.96,'bang_migas':1.02,'si_traktor':1.06}[n]
    clean=clean_badge(d,row,sn,dw)
    out=np.zeros((128,128,4),np.uint8)
    start=max(0,tn-4)
    for y in range(start,120):
        sy=round(sn+(y-tn)*(119-sn)/(119-tn))
        if not 0<=sy<128:continue
        line=clean[sy].copy();rgb=line[:,:3].astype(int);r,g,b=rgb.T
        cloth=garment_rgb(rgb)&(line[:,3]>0)
        if sy<=dw+2:
            central=np.abs(np.arange(128)-dc)<(15 if row in (0,4) else 13)
            if sy<sn+1:line[central & ~cloth]=0
            if n=='mas_pisang':
                v=rgb[cloth].mean(axis=1);line[cloth,:3]=np.stack([v*.72+3,v*.79+5,v*.93+4],axis=1).clip(0,255).astype(np.uint8)
            for x in np.where(cloth)[0]:
                u=x-dm; ty=round(neck+(sy-sn)/max(1,dw-sn)*(tw-neck));tx=round(tm+u)
                if sy<sn+5 or abs(u)>11 or not(0<=ty<128 and 0<=tx<128):continue
                if t[ty,tx,3]>128 and garment_rgb(t[ty,tx,:3]):
                    w=.48*max(0,min(1,(11-abs(u))/3));line[x,:3]=np.round(line[x,:3]*(1-w)+t[ty,tx,:3]*w).astype(np.uint8)
        elif y>tn+25:
            dark=(line[:,3]>0)&~skin_rgb(rgb)&(rgb.max(axis=1)<130)
            line[dark,:3]=np.stack([r[dark]*.85,g[dark]*.96,b[dark]*1.05],axis=1).clip(0,255).astype(np.uint8)
        xx=np.rint(64+(np.arange(128)-64)/scale).astype(int);valid=(xx>=0)&(xx<128);out[y,valid]=line[xx[valid]]
    remove_residue(out,row,tn)
    if n!='mas_pisang' and row in (3,4,5):
        rgb=t[:,:,:3].astype(int);r,g,b=rgb.transpose(2,0,1)
        gold=(r>135)&(g>83)&(r>b+35)&(g>b+13)&(t[:,:,3]>128);gold[:neck+4]=False;gold[neck+17:]=False;gold &= np.abs(np.arange(128)[None,:]-tm)<13
        for ty,tx in np.argwhere(gold):
            x=round(64+(dm+tx-tm-64)*scale);y=round(tn+(ty-neck)*(dw-sn)/max(1,tw-neck)*(119-tn)/max(1,119-sn))
            if 0<=x<128 and 0<=y<128 and out[y,x,3]>0 and garment_rgb(out[y,x,:3]):out[y,x,:3]=t[ty,tx,:3]
    if n!='mas_pisang' and row in (1,7):
        h=rear(d,back,n,row,neck,sn,tn)
        for y in range(max(0,tn-3),128):h[y,garment_rgb(h[y,:,:3])]=0
    else:
        h=head_only(t,cut,row);h=np.roll(np.roll(h,dy,axis=0),dx,axis=1)
        if dy>0:h[:dy]=0
        elif dy<0:h[dy:]=0
        if dx>0:h[:,:dx]=0
        elif dx<0:h[:,dx:]=0
    mask=h[:,:,3]>0;out[mask]=h[mask]
    if row in (2,3,4,5,6):
        for sy in range(cut-1,min(neck+8,cut+10)):
            y=sy+dy
            if not 0<=y<128:continue
            width=12 if row==4 else 10
            for sx in range(128):
                x=sx+dx
                if not 0<=x<128 or not t[sy,sx,3] or abs(sx-tc)>width:continue
                if out[y,x,3] or h[max(0,y-1),x,3] or h[max(0,y-2),x,3]:
                    if sy<=cut+2 or abs(sx-tc)<=width-2:
                        out[y,x]=t[sy,sx]
    close_neck_seam(out,tn)
    return out

def render_atlas(reference,target,name):
    if name not in TARGETS or reference.size!=(1920,1024) or target.size!=(2048,1024):
        raise ValueError("Unexpected reference atlas")
    atlas=Image.new('RGBA',(1920,1024));back=cell(target,0,0)
    for row in range(8):
        t=cell(target,row,0)
        for f in range(15):
            atlas.paste(Image.fromarray(retarget(cell(reference,row,f),t,back,name,row,NECKS[name][row])),(f*128,row*128))
    buf=io.BytesIO();atlas.save(buf,format="PNG")
    return buf.getvalue()

def metadata(png,name):
    im=Image.open(io.BytesIO(png)).convert("RGBA")
    if im.size!=(1920,1024):raise ValueError("Invalid polished atlas dimensions")
    pixel_hash=hashlib.sha256(im.tobytes()).hexdigest()
    if pixel_hash!=PIXEL_HASH[name]:
        raise ValueError(f"{name}: generated pixels differ from locally reviewed polish v2")
    directions={}
    for row,direction in enumerate(DIRECTIONS):
        seen=set()
        for f in range(15):
            a=cell(im,row,f);seen.add(a.tobytes())
            ys,xs=np.where(a[:,:,3]>0)
            if not len(ys) or int(ys.max())!=119 or xs.min()==0 or xs.max()==127:
                raise ValueError(f"{name}/{direction}/{f}: empty, clipped, or foot pivot invalid")
            opaque=a[:,:,3]>128
            if sum(1 for _ in components(opaque))!=1:
                raise ValueError(f"{name}/{direction}/{f}: disconnected silhouette")
            oy,ox=np.where(opaque)
            crop=np.pad(opaque[oy.min():oy.max()+1,ox.min():ox.max()+1],1)
            holes=sum(len(g) for g in components(~crop,diagonal=False)
                      if not any(y==0 or x==0 or y==crop.shape[0]-1 or x==crop.shape[1]-1 for y,x in g))
            if holes>2:raise ValueError(f"{name}/{direction}/{f}: transparent interior holes")
        if len(seen)!=15:raise ValueError(f"{name}/{direction}: duplicate frames")
        directions[direction]={"row":row,"frame_count":15,"unique_frames":15,
            "frames":[{"x":f*128,"y":row*128,"w":128,"h":128} for f in range(15)]}
    return {"character":name,"animation":"walk","frame_width":128,"frame_height":128,
            "frame_duration_ms":80,"anchor_px":[64,120],"directions":directions,
            "sha256":hashlib.sha256(png).hexdigest(),"pixel_sha256":pixel_hash,
            "status":"polished-walk-device-qa-pending"}

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--source',required=True,type=Path);parser.add_argument('--output',required=True,type=Path);args=parser.parse_args()
    if args.source.resolve()==args.output.resolve():parser.error('Do not overwrite originals')
    args.output.mkdir(parents=True,exist_ok=True)
    imgs={n:Image.open(args.source/f'{n}_walk.png').convert('RGBA') for n in NAMES}
    for n in TARGETS:
        data=render_atlas(imgs['pak_lurus'],imgs[n],n)
        meta=metadata(data,n)
        (args.output/f'{n}_walk.png').write_bytes(data)
        (args.output/f'{n}_walk.json').write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8')
if __name__=='__main__':main()
