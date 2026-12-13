//! Deterministic bounded attack entities. Renderer never applies damage.
use super::*;
pub const SHOT_CAP:usize=192;pub const ZONE_CAP:usize=48;pub const HELPER_CAP:usize=16;pub const IMPACT_CAP:usize=96;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(u8)]
pub enum Art{Palm,Paper,Banana,Oil,Mini,Meteor,Blade,Lightning,Drone,Bike}
impl Art{pub fn bit(self)->u16{1u16<<(self as u8)}}
#[derive(Clone,Debug)]
pub struct Shot{pub art:Art,pub pos:V,pub dir:V,pub age:f32,pub ttl:f32,pub radius:f32,pub returning:bool,speed:f32,damage:f32,pierce:u8,blast:f32,turn:f32,hits:[u64;16],count:usize}
impl Shot{
 fn new(art:Art,pos:V,dir:V,speed:f32,ttl:f32,radius:f32,damage:f32,pierce:u8,blast:f32,turn:f32)->Self{Self{art,pos,dir:dir.unit(),age:0.,ttl,radius,returning:false,speed,damage,pierce,blast,turn,hits:[0;16],count:0}}
 fn remember(&mut self,id:u64)->bool{if self.count==16||self.hits[..self.count].contains(&id){false}else{self.hits[self.count]=id;self.count+=1;true}}
}
#[derive(Clone,Copy,Debug)]
pub struct Zone{pub art:Art,pub pos:V,pub radius:f32,pub age:f32,pub delay:f32,pub ttl:f32,pub drift:V,damage:f32,period:f32,next:f32}
#[derive(Clone,Copy,Debug)]
pub struct Helper{pub art:Art,pub pos:V,pub age:f32,pub ttl:f32,pub angle:f32,pub radius:f32,pub fire_age:f32,pub fire_dir:V,damage:f32,cd:f32,period:f32}
#[derive(Clone,Copy,Debug)]
pub struct Impact{pub art:Art,pub pos:V,pub from:V,pub radius:f32,pub ttl:f32,pub life:f32}
#[derive(Clone,Debug)]
pub struct Combat{pub shots:Vec<Shot>,pub zones:Vec<Zone>,pub helpers:Vec<Helper>,pub impacts:Vec<Impact>,next_id:u64,cd:[f32;4]}
impl Default for Combat{fn default()->Self{Self{shots:Vec::with_capacity(SHOT_CAP),zones:Vec::with_capacity(ZONE_CAP),helpers:Vec::with_capacity(HELPER_CAP),impacts:Vec::with_capacity(IMPACT_CAP),next_id:1,cd:[0.;4]}}}
fn segment(p:V,a:V,b:V)->f32{let d=b-a;let t=((p-a).dot(d)/d.length_sq().max(0.00001)).clamp(0.,1.);(p-a-d*t).length_sq()}
fn rotate(v:V,a:f32)->V{V::new(v.x*a.cos()-v.y*a.sin(),v.x*a.sin()+v.y*a.cos())}
fn target(es:&[Enemy],p:V,r:f32)->Option<V>{es.iter().filter(|e|e.hp>0.&&(e.pos-p).length_sq()<=(r+e.kind.radius()).powi(2)).min_by(|a,b|(a.pos-p).length_sq().total_cmp(&(b.pos-p).length_sq())).map(|e|e.pos)}
fn mark(c:&mut Combat,art:Art,from:V,pos:V,radius:f32){if c.impacts.len()<IMPACT_CAP{let life=match art{Art::Meteor=>0.552,Art::Lightning=>0.304,Art::Blade|Art::Drone=>0.264,_=>if radius>40.{0.42}else{0.22}};c.impacts.push(Impact{art,pos,from,radius,ttl:life,life});}}
fn area(es:&mut [Enemy],q:&mut Cues,art:Art,p:V,r:f32,dmg:f32){for e in es{if e.hp>0.&&(e.pos-p).length_sq()<=(r+e.kind.radius()).powi(2){e.take_damage(dmg);q.hit=true;q.combat_impact|=art.bit();}}}
fn shot(c:&mut Combat,q:&mut Cues,s:Shot){if c.shots.len()<SHOT_CAP{q.fire=true;q.combat_fire|=s.art.bit();c.shots.push(s);}}
fn zone(c:&mut Combat,q:&mut Cues,art:Art,pos:V,radius:f32,damage:f32,delay:f32,duration:f32,period:f32,drift:V){if c.zones.len()<ZONE_CAP{c.zones.push(Zone{art,pos,radius,age:0.,delay,ttl:delay+duration,drift,damage,period,next:delay});q.fire=true;q.combat_fire|=art.bit();}}
fn helper(c:&mut Combat,q:&mut Cues,art:Art,pos:V,angle:f32,radius:f32,damage:f32,ttl:f32,period:f32){if c.helpers.len()<HELPER_CAP{c.helpers.push(Helper{art,pos,age:0.,ttl,angle,radius,fire_age:10.,fire_dir:V::new(0.,1.),damage,cd:0.18,period});q.fire=true;q.combat_fire|=art.bit();}}
impl Game{
 pub(super) fn combat_tick(&mut self,ultimate:bool){
    for e in &mut self.enemies{if e.id==0{e.id=self.combat.next_id;self.combat.next_id=self.combat.next_id.saturating_add(1);}}
    self.advance_objects();if ultimate{self.special();}self.primary();self.shared();
 }
 fn primary(&mut self){
    if self.player.attack_cd>0.{return;}
    let p=self.player.pos;let Some(t)=target(&self.enemies,p,self.player.range())else{return;};
    let d=(t-p).unit();let d=if d.len()>0.{d}else{self.player.facing.vector()};
    let dmg=self.player.damage();let b=&self.player.build;let rank=b.weapon;let evo=b.evolved;let scale=b.area_scale();
    self.player.attack_cd=self.player.interval()*if self.event==Some(MemeEvent::AttackFrenzy){0.65}else{1.};
    let c=&mut self.combat;let q=&mut self.cues;
    match self.player.character{
     Character::PakGemoy=>{let n=1+u8::from(rank>=2)+u8::from(rank>=5);for i in 0..n{shot(c,q,Shot::new(Art::Palm,p,rotate(d,(i as f32-(n-1) as f32*0.5)*0.2),460.,0.95,15.,dmg,1,(if rank>=3{55.}else{28.})*scale,0.));}if evo{zone(c,q,Art::Palm,t,78.*scale,dmg*0.85,0.55,0.9,0.4,V::default());}}
     Character::PakLurus=>{let n=1+u8::from(rank>=3)+u8::from(evo);for i in 0..n{shot(c,q,Shot::new(Art::Paper,p,rotate(d,(i as f32-(n-1) as f32*0.5)*0.18),550.,0.92,10.,dmg,2+rank/2+u8::from(evo)*2,0.,0.));}}
     Character::MasPisang=>{let n=1+u8::from(rank>=3)+u8::from(evo);for i in 0..n{shot(c,q,Shot::new(Art::Banana,p,rotate(d,(i as f32-(n-1) as f32*0.5)*0.32),410.,1.65,12.,dmg,16,0.,0.55));}}
     Character::BangMigas=>{shot(c,q,Shot::new(Art::Oil,p,d,360.,0.7,15.,dmg*0.5,1,(28.+rank as f32*5.)*scale,0.));if evo{zone(c,q,Art::Oil,t,85.*scale,dmg*0.6,0.35,2.8,0.38,V::default());}}
     Character::SiTraktor=>{let cap=1+rank as usize/2+usize::from(evo);if c.helpers.iter().filter(|h|h.art==Art::Mini).count()<cap{helper(c,q,Art::Mini,p+d*50.,d.y.atan2(d.x),55.,dmg*0.55,4.5,0.65);}}
    }
 }
 fn special(&mut self){
    if self.player.ultimate_charge<99.99{return;}
    self.player.ultimate_charge=0.;self.cues.ultimate=true;
    let p=self.player.pos;let dmg=self.player.damage();let scale=self.player.build.area_scale();let d=self.player.facing.vector();let c=&mut self.combat;let q=&mut self.cues;
    match self.player.character{
     Character::PakGemoy=>{zone(c,q,Art::Palm,p,112.*scale,dmg*2.4,0.3,0.12,1.,V::default());for i in 0..8{let a=i as f32*std::f32::consts::TAU/8.;zone(c,q,Art::Palm,bound(p+V::new(a.cos(),a.sin())*150.,18.),100.*scale,dmg*2.4,0.35+i as f32*0.07,0.12,1.,V::default());}self.player.hp=(self.player.hp+15.).min(self.player.max_hp);}
     Character::PakLurus=>{for i in 0..12{shot(c,q,Shot::new(Art::Paper,p,rotate(d,i as f32*std::f32::consts::TAU/12.),650.,1.2,14.,dmg*2.2,10,0.,0.));}}
     Character::MasPisang=>{for i in 0..6{shot(c,q,Shot::new(Art::Bike,p,rotate(d,i as f32*std::f32::consts::TAU/6.),520.,1.35,26.,dmg*2.4,10,0.,0.));}}
     Character::BangMigas=>{for i in 0..5{let a=rotate(d,(i as f32-2.)*0.42);zone(c,q,Art::Oil,p+a*48.,105.*scale,dmg*0.85,0.,3.,0.48,a*85.);}self.player.invul=self.player.invul.max(1.5);}
     Character::SiTraktor=>{for i in 0..5{let a=i as f32*std::f32::consts::TAU/5.;helper(c,q,Art::Mini,p+V::new(a.cos(),a.sin())*70.,a,85.,dmg*1.1,5.,0.22);}self.player.dash_cd=0.;}
    }
 }
 fn shared(&mut self){
    let p=self.player.pos;let b=&self.player.build;let scale=b.area_scale();let haste=1.-0.075*b.haste as f32;let power=1.+0.12*b.power as f32;
    let ranks=[b.meteor,b.orbit,b.chain,b.drone];let evo=[b.extra_evolved(Upgrade::Meteor),b.extra_evolved(Upgrade::Orbit),b.extra_evolved(Upgrade::Chain),b.extra_evolved(Upgrade::Drone)];
    let c=&mut self.combat;let q=&mut self.cues;
    for j in 0..4{c.cd[j]=(c.cd[j]-STEP).max(0.);if ranks[j]==0||c.cd[j]>0.{continue;}let rank=ranks[j];let n=rank as f32;
     match j{
      0=>{let Some(t)=target(&self.enemies,p,520.)else{continue;};zone(c,q,Art::Meteor,t,(42.+n*10.)*scale,(16.+n*9.)*power,0.55,if evo[j]{1.5}else{0.15},0.45,V::default());c.cd[j]=2.6*haste;}
      1=>{if !c.helpers.iter().any(|h|h.art==Art::Blade){let count=1+rank/2+u8::from(evo[j]);for i in 0..count{let a=i as f32*std::f32::consts::TAU/count as f32;let radius=(70.+n*9.)*scale;helper(c,q,Art::Blade,p+V::new(a.cos(),a.sin())*radius,a,radius,(10.+n*5.)*power,3.3,0.27);}c.cd[j]=3.5*haste;}}
      2=>{let mut from=p;let mut visited=[0u64;8];let count=(1+rank+u8::from(evo[j])*2).min(8) as usize;for i in 0..count{let max:f32=if i==0{340.}else{135.+n*8.};let Some(e)=self.enemies.iter_mut().filter(|e|e.hp>0.&&!visited[..i].contains(&e.id)&&(e.pos-from).length_sq()<=max*max).min_by(|a,b|(a.pos-from).length_sq().total_cmp(&(b.pos-from).length_sq()))else{break;};visited[i]=e.id;e.take_damage((16.+n*7.)*power);q.fire=true;q.hit=true;q.combat_fire|=Art::Lightning.bit();q.combat_impact|=Art::Lightning.bit();mark(c,Art::Lightning,from,e.pos,22.);from=e.pos;}c.cd[j]=1.5*haste;}
      _=>{if !c.helpers.iter().any(|h|h.art==Art::Drone){let count=1+u8::from(rank>=4)+u8::from(evo[j]);for i in 0..count{let a=i as f32*std::f32::consts::TAU/count as f32;helper(c,q,Art::Drone,p+V::new(a.cos(),a.sin())*85.,a,85.,(9.+n*5.)*power,4.2,if evo[j]{0.28}else{0.55});}c.cd[j]=4.5*haste;}}
     }
    }
 }
 fn advance_objects(&mut self){
    let p=self.player.pos;let c=&mut self.combat;let es=&mut self.enemies;let q=&mut self.cues;
    for f in &mut c.impacts{f.ttl-=STEP;}c.impacts.retain(|f|f.ttl>0.);
    let mut i=0;while i<c.shots.len(){
     let mut s=c.shots[i].clone();s.age+=STEP;s.ttl-=STEP;
     if s.turn>0.&&s.age>=s.turn&&!s.returning{s.returning=true;s.count=0;}
     if s.returning{let to=p-s.pos;if to.len()<=s.speed*STEP+12.{c.shots.swap_remove(i);continue;}s.dir=to.unit();}
     let old=s.pos;s.pos=s.pos+s.dir*(s.speed*STEP);let mut dead=s.ttl<=0.||s.pos.x<0.||s.pos.y<0.||s.pos.x>WIDTH||s.pos.y>HEIGHT;let mut collision=None;
     if !dead{let mut order=[0usize;ENEMY_CAP];let mut count=0;for (j,e) in es.iter().enumerate(){if count==ENEMY_CAP{break;}if e.hp>0.&&segment(e.pos,old,s.pos)<=(s.radius+e.kind.radius()).powi(2){order[count]=j;count+=1;}}order[..count].sort_unstable_by(|a,b|(es[*a].pos-old).dot(s.dir).total_cmp(&(es[*b].pos-old).dot(s.dir)).then(a.cmp(b)));
      for &j in &order[..count]{if !s.remember(es[j].id){continue;}let at=es[j].pos;collision=Some(at);if s.blast<=0.{es[j].take_damage(s.damage);q.hit=true;q.combat_impact|=s.art.bit();mark(c,s.art,old,at,22.);}if s.turn<=0.{s.pierce=s.pierce.saturating_sub(1);if s.pierce==0{dead=true;break;}}}
     }
     if dead{let at=collision.unwrap_or_else(||bound(s.pos,1.));if s.blast>0.{area(es,q,s.art,at,s.blast,s.damage);mark(c,s.art,old,at,s.blast);if s.art==Art::Oil&&c.zones.len()<ZONE_CAP{c.zones.push(Zone{art:Art::Oil,pos:at,radius:s.blast,age:0.,delay:0.15,ttl:2.15,drift:V::default(),damage:s.damage*0.8,period:0.35,next:0.15});}}c.shots.swap_remove(i);}else{c.shots[i]=s;i+=1;}
    }
    for z in &mut c.zones{z.age+=STEP;z.ttl-=STEP;if z.age>=z.delay{z.pos=bound(z.pos+z.drift*STEP,1.);}if z.age+0.0001>=z.next&&z.ttl>=0.{z.next+=z.period;area(es,q,z.art,z.pos,z.radius,z.damage);if z.art==Art::Meteor&&c.impacts.len()<IMPACT_CAP{let life=0.552;c.impacts.push(Impact{art:z.art,pos:z.pos,from:z.pos,radius:z.radius,ttl:life,life});}}}c.zones.retain(|z|z.ttl>0.);
    let mut emitted:[Option<Shot>;HELPER_CAP]=std::array::from_fn(|_|None);let mut count=0;
    for h in &mut c.helpers{h.age+=STEP;h.fire_age+=STEP;h.ttl-=STEP;h.cd=(h.cd-STEP).max(0.);if h.ttl<=0.{continue;}h.angle+=STEP*if h.art==Art::Blade{3.8}else{1.3};let dest=bound(p+V::new(h.angle.cos(),h.angle.sin())*h.radius,10.);h.pos=if h.art==Art::Blade{dest}else{let d=dest-h.pos;h.pos+d.unit()*(230.*STEP).min(d.len())};if h.cd>0.{continue;}if h.art==Art::Blade{let hit=target(es,h.pos,18.);area(es,q,h.art,h.pos,18.,h.damage);if let Some(at)=hit{if c.impacts.len()<IMPACT_CAP{let life=0.264;c.impacts.push(Impact{art:Art::Blade,pos:at,from:h.pos,radius:18.,ttl:life,life});}}h.cd=h.period;}else if let Some(t)=target(es,h.pos,350.){if count<HELPER_CAP{let d=(t-h.pos).unit();emitted[count]=Some(Shot::new(h.art,h.pos,d,490.,0.8,9.,h.damage,1,0.,0.));h.fire_age=0.;h.fire_dir=d;count+=1;}h.cd=h.period;}}
    c.helpers.retain(|h|h.ttl>0.);for s in emitted.into_iter().flatten(){shot(c,q,s);}
 }
}
