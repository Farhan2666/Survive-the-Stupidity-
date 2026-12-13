"""Offline audit/preview only; not called by the game build."""
from pathlib import Path
from PIL import Image,ImageDraw
import numpy as np,hashlib,json
import argparse
parser=argparse.ArgumentParser();parser.add_argument('--source',type=Path,required=True);parser.add_argument('--candidate',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args(); OUT=args.output; OUT.mkdir(parents=True,exist_ok=True); (OUT/'atlas').mkdir(exist_ok=True);(OUT/'gif').mkdir(exist_ok=True)
N=['pak_gemoy','pak_lurus','mas_pisang','bang_migas','si_traktor']; D=['N','NE','E','SE','S','SW','W','NW']; LABEL=['Pak Gemoy','Pak Lurus','Mas Pisang','Bang Migas','Si Traktor']
old={n:Image.open(args.source/f'{n}_walk.png').convert('RGBA') for n in N}; new={n:Image.open(args.candidate/f'{n}_walk.png').convert('RGBA') if n in N[2:] else old[n] for n in N}
def cell(im,r,f):return im.crop((128*f,128*r,128*(f+1),128*(r+1)))
def stat(im):
 k=im.width//128; rows={}
 for r,d in enumerate(D):
  aa=[np.array(cell(im,r,f)) for f in range(k)]; fs=[a.tobytes() for a in aa]; feet=[int(np.where(a[:,:,3]>0)[0].max()) for a in aa]
  delta=[np.any(aa[i]!=aa[(i+1)%k],axis=2) for i in range(k)]; rows[d]={'unique':len(set(fs)),'frame_count':k,'feet_y':[min(feet),max(feet)],'mean_changed_pixels':round(float(np.mean([d.sum() for d in delta])),1),'mean_changed_upper_body_y65_92':round(float(np.mean([d[65:93].sum() for d in delta])),1),'mean_changed_legs_y93_127':round(float(np.mean([d[93:].sum() for d in delta])),1),'loop_changed_pixels':int(delta[-1].sum())}
 return rows
stats={'baseline':{n:stat(old[n]) for n in N},'candidate':{n:stat(new[n]) for n in N}}
for n in N[2:]:
 src=args.candidate/f'{n}_walk.png'; data=src.read_bytes(); (OUT/'atlas'/src.name).write_bytes(data); dirs={d:{'row':r,'frame_count':15,'unique_frames':stats['candidate'][n][d]['unique'],'frames':[{'x':f*128,'y':r*128,'w':128,'h':128} for f in range(15)]} for r,d in enumerate(D)}
 assert all(v['unique_frames']==15 for v in dirs.values()); assert new[n].size==(1920,1024)
 assert all(x['feet_y']==[119,119] for x in stats['candidate'][n].values())
 (OUT/'atlas'/f'{n}_walk.json').write_text(json.dumps({'character':n,'animation':'walk','status':'candidate-not-integrated','frame_width':128,'frame_height':128,'frame_duration_ms':80,'anchor_px':[64,120],'directions':dirs,'sha256':hashlib.sha256(data).hexdigest()},indent=2)+'\n')
(OUT/'audit_metrics.json').write_text(json.dumps(stats,indent=2)+'\n')
# Equal cycle duration across all five. 15 frames x 80ms; originals normalized for comparison only.
def phase(im,i):return i*(im.width//128)//15
def save_gif(frames,path):
 frames[0].save(path,save_all=True,append_images=frames[1:],duration=80,loop=0,optimize=True,disposal=2)
for n,lab in zip(N,LABEL):
 frames=[]
 for f in range(15):
  canvas=Image.new('RGB',(4*144,2*160+24),'#26343d');d=ImageDraw.Draw(canvas);d.text((10,6),lab+' | '+('original reference' if n in N[:2] else 'rework candidate'),fill='white')
  for r,direction in enumerate(D):
   x=r%4*144+8;y=r//4*160+24; c=cell(new[n],r,phase(new[n],f));canvas.paste(c,(x,y),c);d.text((x+58,y+126),direction,fill='white');d.line((x+45,y+120,x+83,y+120),fill='#71818c',width=1)
  frames.append(canvas)
 save_gif(frames,OUT/'gif'/f'{n}_8arah.gif')
for tag,images in [('before',old),('candidate',new)]:
 frames=[]
 for r,direction in enumerate(D):
  for f in range(15):
   canvas=Image.new('RGB',(5*136,164),'#26343d');d=ImageDraw.Draw(canvas);d.text((8,4),f'{tag.upper()} | Direction {direction} | common cycle 1.20 s',fill='white')
   for j,n in enumerate(N):
    x=j*136+4;y=18;c=cell(images[n],r,phase(images[n],f));canvas.paste(c,(x,y),c);d.line((x+45,y+120,x+83,y+120),fill='#71818c');d.text((x+9,146),LABEL[j],fill='white')
   frames.append(canvas)
 save_gif(frames,OUT/f'comparison_{tag}.gif')
for n in N:
 print(n,'old unique',[x['unique'] for x in stats['baseline'][n].values()],'new unique',[x['unique'] for x in stats['candidate'][n].values()])
 print('upper mean',round(np.mean([x['mean_changed_upper_body_y65_92'] for x in stats['baseline'][n].values()])), '->',round(np.mean([x['mean_changed_upper_body_y65_92'] for x in stats['candidate'][n].values()])))
