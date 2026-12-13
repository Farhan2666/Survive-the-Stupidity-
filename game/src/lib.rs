//! STS: deterministic, renderer-independent 60 Hz auto-survival roguelite.
//! No inventory/crafting loop. All combat is against fictional meme monsters.
use std::ops::{Add,Sub,Mul};
pub const STEP:f32=1./60.;
pub const TICKS_PER_SECOND:u32=60;
pub const RUN_SECONDS:u32=20*60;
pub const WIDTH:f32=2600.;
pub const HEIGHT:f32=1800.;
pub const ENEMY_CAP:usize=180;
pub const GEM_CAP:usize=400;
const EFFECT_CAP:usize=96;
pub const DASH_CD:f32=3.2;
const BOSS_TIMES:[u32;4]=[300,600,900,1140];

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct V{pub x:f32,pub y:f32}
impl V{
    pub const fn new(x:f32,y:f32)->Self{Self{x,y}}
    pub fn len(self)->f32{self.x.hypot(self.y)}
    pub fn length_sq(self)->f32{self.x*self.x+self.y*self.y}
    pub fn unit(self)->Self{let n=self.len();if n.is_finite()&&n>0.0001{self*(1./n)}else{Self::default()}}
    pub fn limit(self)->Self{if self.len()>1.{self.unit()}else{self}}
    pub fn dot(self,b:Self)->f32{self.x*b.x+self.y*b.y}
}
impl Add for V{type Output=Self;fn add(self,b:Self)->Self{Self::new(self.x+b.x,self.y+b.y)}}
impl Sub for V{type Output=Self;fn sub(self,b:Self)->Self{Self::new(self.x-b.x,self.y-b.y)}}
impl Mul<f32> for V{type Output=Self;fn mul(self,k:f32)->Self{Self::new(self.x*k,self.y*k)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{E,SE,S,SW,W,NW,N,NE}
impl Direction{
    pub fn from_vector(v:V)->Self{
        [Self::E,Self::SE,Self::S,Self::SW,Self::W,Self::NW,Self::N,Self::NE]
        [((v.y.atan2(v.x)/std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize]
    }
    pub fn vector(self)->V{
        match self{Self::E=>V::new(1.,0.),Self::SE=>V::new(1.,1.),Self::S=>V::new(0.,1.),
            Self::SW=>V::new(-1.,1.),Self::W=>V::new(-1.,0.),Self::NW=>V::new(-1.,-1.),
            Self::N=>V::new(0.,-1.),Self::NE=>V::new(1.,-1.)}.unit()
    }
}
fn bound(p:V,r:f32)->V{V::new(p.x.clamp(r,WIDTH-r),p.y.clamp(r,HEIGHT-r))}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Character{PakGemoy,PakLurus,MasPisang,BangMigas,SiTraktor}
pub const CHARACTERS:[Character;5]=[Character::PakGemoy,Character::PakLurus,Character::MasPisang,Character::BangMigas,Character::SiTraktor];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Style{Pulse,Beam,Volley,Orbit,Ram}
#[derive(Clone,Copy,Debug)]
pub struct CharacterSpec{pub name:&'static str,pub style:Style,pub weapon:&'static str,pub ultimate:&'static str,pub hp:f32,pub speed:f32,pub damage:f32,pub interval:f32,pub range:f32}
impl Character{
    // Names are from the existing asset catalogue. Skill labels and balance are
    // provisional prototype values, not an asserted reconstruction of lost design notes.
    pub fn spec(self)->CharacterSpec{
        match self{
            Self::PakGemoy=>CharacterSpec{name:"Pak Gemoy",style:Style::Pulse,weapon:"Pulse",ultimate:"Mega Pulse",hp:115.,speed:165.,damage:24.,interval:0.85,range:105.},
            Self::PakLurus=>CharacterSpec{name:"Pak Lurus",style:Style::Beam,weapon:"Beam",ultimate:"Overdrive Beam",hp:95.,speed:175.,damage:32.,interval:0.70,range:240.},
            Self::MasPisang=>CharacterSpec{name:"Mas Pisang",style:Style::Volley,weapon:"Volley",ultimate:"Meme Barrage",hp:90.,speed:190.,damage:19.,interval:0.55,range:225.},
            Self::BangMigas=>CharacterSpec{name:"Bang Migas",style:Style::Orbit,weapon:"Orbit",ultimate:"Energy Storm",hp:105.,speed:170.,damage:15.,interval:0.42,range:125.},
            Self::SiTraktor=>CharacterSpec{name:"Si Traktor",style:Style::Ram,weapon:"Ram",ultimate:"Titan Charge",hp:130.,speed:155.,damage:38.,interval:1.05,range:145.},
        }
    }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct Input{pub movement:V,pub dash:bool,pub ultimate:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase{Playing,Upgrade,Defeat,Victory}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Upgrade{Weapon,Aura,Power,Haste,Vitality,Magnet,Speed,Recovery,BonusDamage,BonusHealth}
impl Upgrade{
    pub fn name(self)->&'static str{match self{Self::Weapon=>"Main weapon",Self::Aura=>"Meme aura",Self::Power=>"Power",Self::Haste=>"Haste",Self::Vitality=>"Vitality",Self::Magnet=>"XP magnet",Self::Speed=>"Agility",Self::Recovery=>"Recovery",Self::BonusDamage=>"Overcharge",Self::BonusHealth=>"Resilience"}}
    pub fn description(self)->&'static str{match self{Self::Weapon=>"Increase weapon rank",Self::Aura=>"Unlock / improve automatic aura",Self::Power=>"+12% base damage per rank",Self::Haste=>"Faster auto attacks",Self::Vitality=>"+12 max HP and heal 12",Self::Magnet=>"Increase XP pickup radius",Self::Speed=>"+7 movement speed",Self::Recovery=>"Restore 30 HP",Self::BonusDamage=>"+3 weapon damage",Self::BonusHealth=>"+6 max HP and heal 6"}}
}
const RANKED:[Upgrade;7]=[Upgrade::Weapon,Upgrade::Aura,Upgrade::Power,Upgrade::Haste,Upgrade::Vitality,Upgrade::Magnet,Upgrade::Speed];
const FALLBACK:[Upgrade;3]=[Upgrade::Recovery,Upgrade::BonusDamage,Upgrade::BonusHealth];
#[derive(Clone,Debug)]
pub struct Build{pub weapon:u8,pub aura:u8,pub power:u8,pub haste:u8,pub vitality:u8,pub magnet:u8,pub speed:u8,pub evolved:bool,pub bonus_damage:f32}
impl Default for Build{fn default()->Self{Self{weapon:1,aura:0,power:0,haste:0,vitality:0,magnet:0,speed:0,evolved:false,bonus_damage:0.}}}
impl Build{
    pub fn rank(&self,u:Upgrade)->u8{match u{Upgrade::Weapon=>self.weapon,Upgrade::Aura=>self.aura,Upgrade::Power=>self.power,Upgrade::Haste=>self.haste,Upgrade::Vitality=>self.vitality,Upgrade::Magnet=>self.magnet,Upgrade::Speed=>self.speed,_=>0}}
}
#[derive(Clone,Debug)]
pub struct Player{
    pub character:Character,pub pos:V,pub facing:Direction,pub hp:f32,pub max_hp:f32,
    pub level:u32,pub xp:u32,pub build:Build,pub dash_cd:f32,pub dash_left:f32,
    pub ultimate_charge:f32,pub invul:f32,pub moving:bool,pub animation_clock:f32,
    dash_dir:V,attack_cd:f32,aura_cd:f32
}
impl Player{
    fn new(character:Character)->Self{let s=character.spec();Self{character,pos:V::new(WIDTH/2.,HEIGHT/2.),facing:Direction::S,hp:s.hp,max_hp:s.hp,level:1,xp:0,build:Build::default(),dash_cd:0.,dash_left:0.,ultimate_charge:0.,invul:0.,moving:false,animation_clock:0.,dash_dir:V::new(0.,1.),attack_cd:0.,aura_cd:0.}}
    pub fn xp_goal(&self)->u32{15u32.saturating_add(self.level.saturating_sub(1).saturating_mul(7))}
    pub fn magnet_radius(&self)->f32{78.+self.build.magnet as f32*27.}
    pub fn damage(&self)->f32{
        let b=&self.build;
        (self.character.spec().damage*(1.+0.22*(b.weapon.saturating_sub(1) as f32)+0.12*b.power as f32)+b.bonus_damage)
            *if b.evolved{1.55}else{1.}
    }
    pub fn interval(&self)->f32{(self.character.spec().interval*(1.-0.075*self.build.haste as f32)).max(0.18)}
    pub fn range(&self)->f32{self.character.spec().range+12.*self.build.weapon.saturating_sub(1) as f32+if self.build.evolved{45.}else{0.}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kind{Meme,Runner,Tank,Boss,FinalBoss}
impl Kind{
    pub fn radius(self)->f32{match self{Self::Meme=>12.,Self::Runner=>9.,Self::Tank=>20.,Self::Boss=>38.,Self::FinalBoss=>52.}}
    fn speed(self)->f32{match self{Self::Meme=>78.,Self::Runner=>137.,Self::Tank=>49.,Self::Boss=>67.,Self::FinalBoss=>74.}}
    fn hp(self)->f32{match self{Self::Meme=>24.,Self::Runner=>17.,Self::Tank=>86.,Self::Boss=>650.,Self::FinalBoss=>4200.}}
    fn damage(self)->f32{match self{Self::Meme=>8.,Self::Runner=>6.,Self::Tank=>14.,Self::Boss=>24.,Self::FinalBoss=>34.}}
    fn xp(self)->u32{match self{Self::Meme=>3,Self::Runner=>4,Self::Tank=>9,Self::Boss=>70,Self::FinalBoss=>220}}
    pub fn boss(self)->bool{matches!(self,Self::Boss|Self::FinalBoss)}
    pub fn attack_radius(self)->f32{if self==Self::FinalBoss{160.}else{112.}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BossAttack { Target, Nova, Lane }
impl BossAttack {
    pub fn name(self)->&'static str {match self{Self::Target=>"Meteor Mark",Self::Nova=>"Meme Shockwave",Self::Lane=>"Absurdity Beam"}}
}
#[derive(Clone,Debug)]
pub struct Enemy{pub pos:V,pub kind:Kind,pub hp:f32,pub max_hp:f32,pub windup:f32,pub aim:V,
    pub attack:BossAttack,pub attack_origin:V, tier:u8, attack_turn:u8,attack_cd:f32}
impl Enemy{
    fn new(pos:V,kind:Kind,seconds:u32)->Self{
        let hp=kind.hp()*(1.+seconds as f32/700.);
        let tier=if kind==Kind::FinalBoss{4}else{(seconds/300).clamp(1,3) as u8};
        Self{pos,kind,hp,max_hp:hp,windup:0.,aim:pos,attack:BossAttack::Target,attack_origin:pos,tier,attack_turn:0,attack_cd:2.}
    }
    pub fn boss_name(&self)->&'static str {match self.tier{1=>"Meme Enforcer",2=>"Absurdia Warden",3=>"Chaos Minister",_=>"The Ultimate Stupidity"}}
    pub fn hazard_radius(&self)->f32{
        match self.attack{BossAttack::Target=>self.kind.attack_radius(),BossAttack::Nova=>if self.kind==Kind::FinalBoss{205.}else{145.},BossAttack::Lane=>if self.kind==Kind::FinalBoss{48.}else{34.}}
    }
    pub fn hazard_hits(&self,pos:V)->bool{
        let nearest=if self.attack==BossAttack::Lane {
            let d=self.aim-self.attack_origin;
            let t=((pos-self.attack_origin).dot(d)/d.length_sq().max(0.001)).clamp(0.,1.);
            self.attack_origin+d*t
        }else{self.aim};
        (pos-nearest).length_sq()<=(self.hazard_radius()+15.).powi(2)
    }
    fn prepare_attack(&mut self,pos:V){
        self.attack=match self.tier {
            1=>BossAttack::Target,
            2=>[BossAttack::Nova,BossAttack::Target][self.attack_turn as usize%2],
            3=>[BossAttack::Lane,BossAttack::Target,BossAttack::Nova][self.attack_turn as usize%3],
            _=>[BossAttack::Target,BossAttack::Lane,BossAttack::Nova][self.attack_turn as usize%3],
        };
        self.attack_turn=(self.attack_turn+1)%6;
        self.attack_origin=self.pos;
        let dir=(pos-self.pos).unit();
        self.aim=match self.attack{
            BossAttack::Target=>pos,
            BossAttack::Nova=>self.pos,
            BossAttack::Lane=>self.pos+if dir.len()>0.{dir*360.}else{V::new(360.,0.)},
        };
        self.windup=match self.attack{BossAttack::Target=>0.95,BossAttack::Nova=>1.05,BossAttack::Lane=>0.85};
        self.attack_cd=if self.kind==Kind::FinalBoss{if self.hp<=self.max_hp*0.5{1.25}else{1.7}}else{2.6};
    }
}
#[derive(Clone,Debug)]
pub struct Gem{pub pos:V,pub value:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MemeEvent{EnemyRush,MagnetParty,AttackFrenzy}
impl MemeEvent{
    pub fn name(self)->&'static str{match self{Self::EnemyRush=>"Meme Rush",Self::MagnetParty=>"Magnet Party",Self::AttackFrenzy=>"Attack Frenzy"}}
}
#[derive(Clone,Copy,Debug)]
pub struct Effect{pub from:V,pub to:V,pub radius:f32,pub ttl:f32,pub ultimate:bool}
/// Transient presentation events from the last fixed simulation step.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Cues {
    pub fire:bool, pub hit:bool, pub hurt:bool, pub xp:bool,
    pub dash:bool, pub ultimate:bool, pub boss:bool, pub level:bool,
    pub victory:bool, pub defeat:bool,
}
#[derive(Clone,Debug)]
pub struct Game{
    pub player:Player,pub enemies:Vec<Enemy>,pub gems:Vec<Gem>,pub effects:Vec<Effect>,
    pub phase:Phase,pub ticks:u32,pub kills:u32,pub offers:[Upgrade;3],
    pub stupidity:f32,pub event:Option<MemeEvent>,pub event_left:f32,pub final_defeated:bool,
    pub cues:Cues,
    rng:u64,spawn_cd:f32,boss_mask:u8
}
impl Game{
    pub fn new(seed:u64,character:Character)->Self{Self{
        player:Player::new(character),enemies:Vec::with_capacity(ENEMY_CAP),
        gems:Vec::with_capacity(GEM_CAP),effects:Vec::with_capacity(EFFECT_CAP),
        phase:Phase::Playing,ticks:0,kills:0,offers:[Upgrade::Weapon,Upgrade::Aura,Upgrade::Power],
        stupidity:0.,event:None,event_left:0.,final_defeated:false,cues:Cues::default(),rng:seed.max(1),spawn_cd:0.1,boss_mask:0
    }}
    pub fn seconds(&self)->u32{self.ticks/TICKS_PER_SECOND}
    fn random(&mut self)->f32{self.rng^=self.rng<<13;self.rng^=self.rng>>7;self.rng^=self.rng<<17;((self.rng>>40) as u32)as f32/16777216.}
    fn random_index(&mut self,n:usize)->usize{((self.random()*n as f32)as usize).min(n-1)}
    fn fx(&mut self,from:V,to:V,radius:f32,ultimate:bool){
        if self.effects.len()<EFFECT_CAP{self.effects.push(Effect{from,to,radius,ttl:if ultimate{0.45}else{0.15},ultimate});}
    }
    fn hit_area(&mut self,center:V,radius:f32,damage:f32){
        for e in &mut self.enemies{if e.hp>0.&&(e.pos-center).length_sq()<=(radius+e.kind.radius()).powi(2){e.hp-=damage;self.cues.hit=true;}}
    }
    fn hit_beam(&mut self,origin:V,dir:V,length:f32,width:f32,damage:f32){
        for e in &mut self.enemies{
            if e.hp<=0.{continue;}
            let d=e.pos-origin;let t=d.dot(dir);
            if t>=0.&&t<=length+e.kind.radius()&&(d-dir*t).len()<=width+e.kind.radius(){e.hp-=damage;self.cues.hit=true;}
        }
    }
    fn nearest(&self,range:f32)->Option<usize>{
        let pos=self.player.pos;
        self.enemies.iter().enumerate().filter(|(_,e)|e.hp>0.&&(e.pos-pos).length_sq()<=(range+e.kind.radius()).powi(2))
            .min_by(|(_,a),(_,b)|(a.pos-pos).length_sq().total_cmp(&(b.pos-pos).length_sq())).map(|(i,_)|i)
    }
    fn auto_attack(&mut self){
        if self.player.attack_cd>0.{return;}
        let range=self.player.range();
        let Some(i)=self.nearest(range)else{return;};
        let origin=self.player.pos;let target=self.enemies[i].pos;
        let dir=(target-origin).unit();let dmg=self.player.damage();let evolved=self.player.build.evolved;
        let style=self.player.character.spec().style;
        self.cues.fire=true;
        self.player.attack_cd=self.player.interval()*if self.event==Some(MemeEvent::AttackFrenzy){0.65}else{1.};
        match style{
            Style::Pulse|Style::Orbit=>{
                self.hit_area(origin,range,dmg);self.fx(origin,origin,range,false);
            }
            Style::Beam=>{
                let direction=if dir.len()>0.{dir}else{self.player.facing.vector()};
                self.hit_beam(origin,direction,range,if evolved{33.}else{15.},dmg);
                self.fx(origin,origin+direction*range,0.,false);
            }
            Style::Volley=>{
                let mut hits:[Option<usize>;5]=[None;5];
                let limit=if evolved{5}else{3};
                for slot in 0..limit{
                    let idx=self.enemies.iter().enumerate().filter(|(j,e)|e.hp>0.&&!hits.contains(&Some(*j))&&(e.pos-origin).length_sq()<=(range+e.kind.radius()).powi(2))
                        .min_by(|(_,a),(_,b)|(a.pos-origin).length_sq().total_cmp(&(b.pos-origin).length_sq())).map(|(j,_)|j);
                    let Some(j)=idx else{break};hits[slot]=Some(j);
                    let to=self.enemies[j].pos;self.enemies[j].hp-=dmg;self.cues.hit=true;self.fx(origin,to,0.,false);
                }
            }
            Style::Ram=>{
                let center=origin+dir*range*0.55;
                self.hit_area(center,range*0.62,dmg);self.fx(center,center,range*0.62,false);
            }
        }
    }
    fn ultimate(&mut self){
        if self.player.ultimate_charge<99.99{return;}
        self.cues.ultimate=true;
        self.player.ultimate_charge=0.;
        let origin=self.player.pos;let damage=self.player.damage();let style=self.player.character.spec().style;
        match style{
            Style::Pulse=>{self.hit_area(origin,290.,damage*4.);self.fx(origin,origin,290.,true);self.player.hp=(self.player.hp+15.).min(self.player.max_hp);}
            Style::Beam=>{let dir=self.nearest(520.).map(|i|(self.enemies[i].pos-origin).unit()).filter(|v|v.len()>0.).unwrap_or(self.player.facing.vector());
                self.hit_beam(origin,dir,520.,65.,damage*7.);self.fx(origin,origin+dir*520.,0.,true);}
            Style::Volley=>{for e in &mut self.enemies{if (e.pos-origin).len()<=400.{e.hp-=damage*5.;self.cues.hit=true;}}
                self.fx(origin,origin,400.,true);}
            Style::Orbit=>{self.hit_area(origin,340.,damage*6.);self.fx(origin,origin,340.,true);self.player.invul=self.player.invul.max(1.5);}
            Style::Ram=>{let center=origin+self.player.facing.vector()*145.;self.hit_area(center,235.,damage*5.);
                self.fx(center,center,235.,true);self.player.dash_cd=0.;}
        }
    }
    fn spawn_enemy(&mut self,kind:Kind)->bool{
        if self.enemies.len()>=ENEMY_CAP||(!kind.boss()&&self.enemies.len()>=ENEMY_CAP-4){return false;}
        let angle=self.random()*std::f32::consts::TAU;
        let radius=if kind.boss(){440.}else{400.+self.random()*200.};
        let p=self.player.pos;
        let mut pos=bound(p+V::new(angle.cos(),angle.sin())*radius,kind.radius());
        if (pos-p).len()<230.{pos=bound(p+V::new(-angle.cos(),-angle.sin())*radius,kind.radius());}
        let seconds=self.seconds();
        self.enemies.push(Enemy::new(pos,kind,seconds));true
    }
    fn spawn_tick(&mut self){
        let secs=self.seconds();
        for (i,time) in BOSS_TIMES.iter().enumerate(){
            let bit=1u8<<i;
            if secs>=*time&&self.boss_mask&bit==0{
                let kind=if i==3{Kind::FinalBoss}else{Kind::Boss};
                if self.spawn_enemy(kind){self.boss_mask|=bit;self.cues.boss=true;}
            }
        }
        if secs>=RUN_SECONDS{return;}
        self.spawn_cd=(self.spawn_cd-STEP).max(0.);
        if self.spawn_cd>0.{return;}
        let pressure=(secs as f32/RUN_SECONDS as f32).min(1.);
        let batch=1+(secs/240).min(4);
        for _ in 0..batch{
            let roll=self.random();
            let kind=if secs>=120&&roll<0.15+pressure*0.15{Kind::Tank}else if secs>=45&&roll<0.42+pressure*0.22{Kind::Runner}else{Kind::Meme};
            if !self.spawn_enemy(kind){break;}
        }
        self.spawn_cd=(0.85-0.52*pressure)*if self.event==Some(MemeEvent::EnemyRush){0.60}else{1.};
    }
    fn add_gem(&mut self,pos:V,value:u32){
        if self.gems.len()<GEM_CAP{self.gems.push(Gem{pos,value});}
        else if let Some(g)=self.gems.iter_mut().min_by(|a,b|(a.pos-pos).length_sq().total_cmp(&(b.pos-pos).length_sq())){g.value=g.value.saturating_add(value);}
    }
    fn reap(&mut self){
        let mut i=0;
        while i<self.enemies.len(){
            if self.enemies[i].hp<=0.{
                let e=self.enemies.swap_remove(i);self.kills=self.kills.saturating_add(1);
                self.add_gem(e.pos,e.kind.xp());
                self.player.ultimate_charge=(self.player.ultimate_charge+if e.kind.boss(){18.}else{1.8}).min(100.);
                if self.event.is_none(){self.stupidity=(self.stupidity+if e.kind.boss(){15.}else{0.35}).min(100.);}
                if e.kind==Kind::FinalBoss{self.final_defeated=true;}
            }else{i+=1;}
        }
    }
    fn collect(&mut self){
        let pos=self.player.pos;
        let radius=self.player.magnet_radius()*if self.event==Some(MemeEvent::MagnetParty){3.}else{1.};
        let mut i=0;
        while i<self.gems.len(){
            let d=pos-self.gems[i].pos;let distance=d.len();
            if distance<=18.{
                let g=self.gems.swap_remove(i);self.player.xp=self.player.xp.saturating_add(g.value);self.cues.xp=true;
            }else{if distance<=radius{self.gems[i].pos=self.gems[i].pos+d.unit()*(330.*STEP).min(distance);}i+=1;}
        }
    }
    fn offer_if_ready(&mut self){
        if self.phase!=Phase::Playing||self.player.xp<self.player.xp_goal(){return;}
        let cost=self.player.xp_goal();
        self.player.xp-=cost;self.player.level=self.player.level.saturating_add(1);
        let mut pool:Vec<Upgrade>=RANKED.iter().copied().filter(|u|self.player.build.rank(*u)<5).collect();
        if pool.len()<3{pool.extend(FALLBACK);}
        for i in 0..3{let j=self.random_index(pool.len());self.offers[i]=pool.swap_remove(j);}
        self.phase=Phase::Upgrade;self.cues.level=true;
    }
    /// Only the current three offers can be chosen; gameplay and clock remain paused.
    pub fn choose(&mut self,index:usize)->bool{
        if self.phase!=Phase::Upgrade||index>=3{return false;}
        let u=self.offers[index];let p=&mut self.player;let b=&mut p.build;
        match u{
            Upgrade::Weapon=>b.weapon+=1,Upgrade::Aura=>b.aura+=1,Upgrade::Power=>b.power+=1,
            Upgrade::Haste=>b.haste+=1,Upgrade::Magnet=>b.magnet+=1,Upgrade::Speed=>b.speed+=1,
            Upgrade::Vitality=>{b.vitality+=1;p.max_hp+=12.;p.hp=(p.hp+12.).min(p.max_hp);}
            Upgrade::Recovery=>p.hp=(p.hp+30.).min(p.max_hp),
            Upgrade::BonusDamage=>b.bonus_damage=(b.bonus_damage+3.).min(10000.),
            Upgrade::BonusHealth=>{p.max_hp+=6.;p.hp=(p.hp+6.).min(p.max_hp);}
        }
        // Prototype evolution rule: max starting weapon plus rank-three aura.
        if b.weapon>=5&&b.aura>=3{b.evolved=true;}
        self.phase=Phase::Playing;self.offer_if_ready();true
    }
    fn event_tick(&mut self){
        if self.event.is_some(){
            self.event_left=(self.event_left-STEP).max(0.);
            if self.event_left<=0.{self.event=None;}
        }else{
            self.stupidity=(self.stupidity+STEP*1.35).min(100.);
            if self.stupidity>=100.{
                let roll=self.random_index(3);
                self.event=Some([MemeEvent::EnemyRush,MemeEvent::MagnetParty,MemeEvent::AttackFrenzy][roll]);
                self.stupidity=0.;self.event_left=12.;
            }
        }
    }
    fn enemy_tick(&mut self){
        let pos=self.player.pos;let speed_factor=if self.event==Some(MemeEvent::EnemyRush){1.3}else{1.};
        let mut hurt=0.;
        // Bounded linear pass. Bosses telegraph fixed-target attacks; dash grants immunity.
        for e in &mut self.enemies{
            if e.hp<=0.{continue;}
            if e.kind.boss(){
                if e.windup>0.{
                    e.windup=(e.windup-STEP).max(0.);
                    if e.windup==0.&&e.hazard_hits(pos){hurt=f32::max(hurt,e.kind.damage());}
                    continue;
                }
                e.attack_cd=(e.attack_cd-STEP).max(0.);
                if e.attack_cd<=0.&&(pos-e.pos).len()<260.{
                    e.prepare_attack(pos);continue;
                }
            }
            let d=pos-e.pos;let dist=d.len();let reach=e.kind.radius()+15.;
            if dist>reach{
                let speed=(e.kind.speed()*speed_factor*STEP).min(dist-reach);
                e.pos=bound(e.pos+d.unit()*speed,e.kind.radius());
            }
            if (pos-e.pos).len()<=reach+1.{hurt=f32::max(hurt,if e.kind.boss(){e.kind.damage()*0.5}else{e.kind.damage()});}
        }
        if hurt>0.&&self.player.invul<=0.{
            self.cues.hurt=true;self.player.hp=(self.player.hp-hurt).max(0.);self.player.invul=0.50;
        }
    }
    pub fn tick(&mut self,input:Input){
        self.cues=Cues::default();
        if self.phase!=Phase::Playing{return;}
        self.ticks=self.ticks.saturating_add(1);
        self.event_tick();
        {
            let p=&mut self.player;
            p.attack_cd=(p.attack_cd-STEP).max(0.);p.aura_cd=(p.aura_cd-STEP).max(0.);
            p.dash_cd=(p.dash_cd-STEP).max(0.);p.invul=(p.invul-STEP).max(0.);
            p.ultimate_charge=(p.ultimate_charge+STEP*0.75).min(100.);
            let raw=input.movement;
            let mov=if raw.x.is_finite()&&raw.y.is_finite()&&raw.len()>0.12{raw.limit()}else{V::default()};
            if mov.len()>0.{p.facing=Direction::from_vector(mov);}
            if input.dash&&p.dash_cd<=0.&&p.dash_left<=0.{
                self.cues.dash=true;
                p.dash_dir=if mov.len()>0.{mov.unit()}else{p.facing.vector()};
                p.dash_left=0.20;p.dash_cd=DASH_CD;p.invul=p.invul.max(0.28);
            }
            let old=p.pos;
            if p.dash_left>0.{p.facing=Direction::from_vector(p.dash_dir);p.pos=bound(old+p.dash_dir*(620.*STEP),15.);p.dash_left=(p.dash_left-STEP).max(0.);}
            else{p.pos=bound(old+mov*((p.character.spec().speed+p.build.speed as f32*7.)*STEP),15.);}
            p.moving=(p.pos-old).len()>0.01;
            if p.moving{p.animation_clock+=STEP;}else{p.animation_clock=0.;}
        }
        for fx in &mut self.effects{fx.ttl-=STEP;}
        self.effects.retain(|f|f.ttl>0.);
        self.spawn_tick();
        if input.ultimate{self.ultimate();}
        self.auto_attack();
        if self.player.build.aura>0&&self.player.aura_cd<=0.{
            let rank=self.player.build.aura as f32;let origin=self.player.pos;let radius=60.+rank*18.;
            self.player.aura_cd=0.80;self.hit_area(origin,radius,7.+rank*6.);self.fx(origin,origin,radius,false);
        }
        self.reap();self.enemy_tick();self.collect();
        if self.player.hp<=0.{self.phase=Phase::Defeat;self.cues.defeat=true;return;}
        if self.seconds()>=RUN_SECONDS&&self.final_defeated{self.phase=Phase::Victory;self.cues.victory=true;return;}
        self.offer_if_ready();
    }
}

#[cfg(test)]
mod tests;

pub mod control_layout;

// Pure, deterministic mapping for the original sprite sheets.
pub mod character_frames;
pub mod profile;
#[cfg(feature="client")]
pub mod view_camera;

#[cfg(test)]
mod cue_tests {
    use super::*;
    #[test]
    fn dash_cue_only_when_dash_is_accepted() {
        let mut g=Game::new(1,Character::PakGemoy);
        g.tick(Input{dash:true,..Input::default()});
        assert!(g.cues.dash);
        g.tick(Input{dash:true,..Input::default()});
        assert!(!g.cues.dash);
        g.phase=Phase::Upgrade;
        g.tick(Input::default());
        assert_eq!(g.cues,Cues::default());
    }
    #[test]
    fn pickup_and_level_are_real_simulation_events() {
        let mut g=Game::new(1,Character::PakGemoy);
        g.gems.push(Gem{pos:g.player.pos,value:g.player.xp_goal()});
        g.tick(Input::default());
        assert!(g.cues.xp && g.cues.level);
        assert_eq!(g.phase,Phase::Upgrade);
    }
    #[test]
    fn ultimate_cue_requires_full_charge() {
        let mut g=Game::new(1,Character::PakLurus);
        g.tick(Input{ultimate:true,..Input::default()});
        assert!(!g.cues.ultimate);
        g.player.ultimate_charge=100.;
        g.tick(Input{ultimate:true,..Input::default()});
        assert!(g.cues.ultimate);
    }
}
