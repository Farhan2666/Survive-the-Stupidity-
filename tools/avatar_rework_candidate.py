#!/usr/bin/env python3
"""Offline motion-retargeting candidate; NOT a production asset builder.
Requires Pillow and numpy. Input: five prepared *_walk.png atlases.
"""
import argparse
from pathlib import Path
from PIL import Image
import numpy as np
NAMES=['pak_gemoy','pak_lurus','mas_pisang','bang_migas','si_traktor']
TARGETS=NAMES[2:]
NECKS={'mas_pisang':[62,62,61,61,63,62,62,62], 'bang_migas':[61,61,62,62,63,62,62,61], 'si_traktor':[62,61,61,63,64,63,61,61]}
def cell(im,r,f): return np.array(im.crop((f*128,r*128,(f+1)*128,(r+1)*128)).convert('RGBA'))

def seam_donor(a):
 r,g,b,al=[a[:,:,i].astype(int) for i in range(4)]; w=(al>128)&(b>100)&(r>85)&(b-r>-35)&(r-g<45)&(g-b<45)
 return next(y for y in range(54,88) if w[y].sum()>=8)

def center_head(a,neck):
 ys,xs=np.where(a[:neck-4,:,3]>128)
 return (xs.min()+xs.max())/2

def skin_rgb(rgb):
 r,g,b=np.moveaxis(rgb.astype(int),-1,0)
 return (r>g+19)&(r>b+36)&(g>b+7)

def garment_rgb(rgb):
 r,g,b=np.moveaxis(rgb.astype(int),-1,0)
 return (b>70)&(r<b+40)&(g<b+35)

def shirt_info(a,neck):
 mask=(a[:,:,3]>128)&garment_rgb(a[:,:,:3]); rows=mask.sum(1)
 waist=max(y for y in range(neck+9,min(99,neck+34)) if rows[y]>=6)
 xx=np.where(mask[neck+5:waist+1])[1]; cen=float(np.median(xx))
 return waist,cen

def rear(d,back,n,row,neck,sn,tn):
    res=np.zeros((128,128,4),np.uint8)
    top=int(np.where(d[:sn,:,3]>128)[0].min());bt=int(np.where(back[:neck,:,3]>128)[0].min())
    bx=np.where(back[bt:neck-7,:,3]>128)[1];blo,bhi=bx.min(),bx.max()
    dx=np.where(d[top:sn-5,:,3]>128)[1];dlo,dhi=dx.min(),dx.max();dc=(dlo+dhi)/2
    bm=(back[:,:,3]>128)&~skin_rgb(back[:,:,:3]);bm[neck-4:]=False;coords=np.argwhere(bm)
    for sy in range(top,sn+1):
      y=round(tn+(sy-sn)*(neck-bt)/(sn-top))
      if not 0<=y<128:continue
      for x in range(128):
       pix=d[sy,x];r,g,b,a=map(int,pix)
       if not a:continue
       face=sy>top+15 and ((row==1 and x>dc+1) or (row==7 and x<dc-1)) and r>g+19 and r>b+36 and g>b+7
       if face:
        if n=='bang_migas':pix=np.array([min(255,r+2),max(0,g-4),max(0,b-4),a],np.uint8)
       elif r+g+b>105 and not (sy>=sn-2 and b>105):
        xx=round(blo+(x-dlo)*(bhi-blo)/max(1,dhi-dlo));yy=round(bt+(sy-top)*(neck-5-bt)/max(1,sn-top))
        if 0<=yy<128 and 0<=xx<128 and bm[yy,xx]:p=back[yy,xx]
        else:
         near=coords[np.argmin((coords[:,0]-yy)**2+(coords[:,1]-xx)**2)];p=back[tuple(near)]
        pix=np.array([int(p[0]),int(p[1]),int(p[2]),a],np.uint8)
       res[y,x]=pix
    return res

def candidate(d,t,back,n,row,neck):
    sn=seam_donor(d);dc=center_head(d,sn);tc=center_head(t,neck);ref_sn=[63,65,66,66,69,68,65,64][row];dy=sn-ref_sn;tn=neck+dy
    dw,dm=shirt_info(d,sn);tw,tm=shirt_info(t,neck)
    scale={'mas_pisang':.96,'bang_migas':1.02,'si_traktor':1.06}[n]
    out=np.zeros((128,128,4),np.uint8)
    # Store original garment insignia as a tiny patch, with its exact colors and placement.
    rr,gg,bb=[t[:,:,k].astype(int) for k in range(3)]
    gold=(rr>135)&(gg>83)&(rr>bb+35)&(gg>bb+13)&(t[:,:,3]>128)
    gold[:neck+4]=False;gold[neck+17:]=False
    xx0=np.arange(128)[None,:];gold &= abs(xx0-tm)<13
    if n=='mas_pisang' or row in (0,1,2,6,7):gold[:]=False
    gy,gx=np.where(gold)
    for y in range(max(0,tn-1),120):
     sy=round(sn+(y-tn)*(119-sn)/(119-tn))
     if not sn-1<=sy<128:continue
     line=d[sy].copy();rgb=line[:,:3].astype(int);r,g,b=rgb.T;alpha=line[:,3]>0;skin=skin_rgb(rgb)
     if sn-1<=sy<=dw+2:
      # Remove the donor's red chest emblem and piping. Sample neighboring cloth, not hand pixels.
      for x in range(128):
       if not alpha[x]:continue
       central=abs(x-dm)<(12 if row in (0,4) else 10 if row in (1,3,5,7) else 8)
       red=central and r[x]>g[x]+20 and r[x]>b[x]+13 and sn+3<=sy<=sn+18
       if red:
        # Avoid removing a passing fist: only replace isolated warm pixels surrounded by cloth.
        near=d[max(sn,sy-2):min(dw+1,sy+3),max(0,x-3):min(128,x+4)]
        cloth=near[(near[:,:,3]>128)&garment_rgb(near[:,:,:3])]
        if len(cloth)>=6:
         line[x,:3]=np.median(cloth[:,:3],axis=0).astype(np.uint8)
       if n=='mas_pisang' and garment_rgb(line[x,:3]):
        v=sum(map(int,line[x,:3]))/3;line[x,:3]=[min(255,int(v*.72+3)),min(255,int(v*.79+5)),min(255,int(v*.93+4))]
       # Subtle panel and pocket detail from original shirt. Blend only cloth and use a soft one-pixel edge.
       if central and garment_rgb(line[x,:3]) and sy>=sn+4:
        ty=round(neck+(sy-sn)/max(1,dw-sn)*(tw-neck));tx=round(tm+(x-dm))
        if 0<=tx<128 and t[ty,tx,3]>128 and garment_rgb(t[ty,tx,:3]):
         w=.62*max(0,min(1,(12-abs(x-dm))/3));line[x,:3]=np.round(line[x,:3]*(1-w)+t[ty,tx,:3]*w).astype(np.uint8)
      # Cover the original donor's chin/neck color: target collar will supply these pixels.
      if sy<=sn+1:
       for x in range(128):
        if skin[x] and abs(x-dc)<14:line[x]=0
     elif y>tn+25:
      for x in range(128):
       if alpha[x] and not skin[x] and max(rgb[x])<130:line[x,:3]=[max(0,int(r[x]*.85)),max(0,int(g[x]*.96)),min(255,int(b[x]*1.05))]
     for x in range(128):
      sx=round(64+(x-64)/scale)
      if 0<=sx<128:out[y,x]=line[sx]
    # Transfer the target's own small gold crest, only onto visible chest fabric, not in front of a swinging hand.
    for ty,tx in zip(gy,gx):
     x=round(64+(dm+tx-tm-64)*scale);y=round(tn+(ty-neck)*(dw-sn)/max(1,tw-neck)*(119-tn)/max(1,119-sn))
     if 0<=x<128 and 0<=y<128 and out[y,x,3]>0 and garment_rgb(out[y,x,:3]):out[y,x,:3]=t[ty,tx,:3]
    dx=round(dc-tc)
    if n!='mas_pisang' and row in (1,7):
     h=rear(d,back,n,row,neck,sn,tn);mask=h[:,:,3]>0;out[mask]=h[mask]
    else:
     for sy in range(neck+4):
      y=sy+dy
      if not 0<=y<128:continue
      for x in range(128):
       nx=x+dx
       if 0<=nx<128 and t[sy,x,3]>0:out[y,nx]=t[sy,x]
    return out
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source',required=True,type=Path)
    parser.add_argument('--output',required=True,type=Path)
    args=parser.parse_args();args.output.mkdir(parents=True,exist_ok=True)
    if args.source.resolve()==args.output.resolve():
        parser.error("Candidate output must not overwrite the source atlas directory")
    imgs={n:Image.open(args.source/f'{n}_walk.png').convert('RGBA') for n in NAMES}
    for n in TARGETS:
        out=Image.new('RGBA',(15*128,8*128));back=cell(imgs[n],0,0)
        for r in range(8):
            t=cell(imgs[n],r,0)
            for f in range(15):
                a=candidate(cell(imgs['pak_lurus'],r,f),t,back,n,r,NECKS[n][r]);out.paste(Image.fromarray(a),(f*128,r*128))
        out.save(args.output/f'{n}_walk.png')
if __name__=='__main__':main()
