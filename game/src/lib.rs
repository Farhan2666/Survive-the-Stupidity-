//! Deterministic, renderer-independent simulation. World units are logical pixels.
use std::ops::{Add, Sub, Mul};

pub const STEP: f32 = 1.0 / 60.0;
pub const WIDTH: f32 = 1800.0;
pub const HEIGHT: f32 = 1200.0;
pub const ENEMY_CAP: usize = 72;
pub const LOOT_CAP: usize = 96;
pub const ATTACK_RANGE: f32 = 78.0;
pub const SKILL_RANGE: f32 = 135.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V { pub x: f32, pub y: f32 }
impl V {
    pub const fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn len(self) -> f32 { self.x.hypot(self.y) }
    pub fn unit(self) -> Self {
        let n = self.len();
        if n > 0.0001 && n.is_finite() { self * (1.0 / n) } else { Self::default() }
    }
    pub fn limit(self) -> Self { if self.len() > 1.0 { self.unit() } else { self } }
    pub fn dot(self, rhs: Self) -> f32 { self.x * rhs.x + self.y * rhs.y }
}
impl Add for V { type Output = Self; fn add(self, b: Self) -> Self { Self::new(self.x+b.x,self.y+b.y) } }
impl Sub for V { type Output = Self; fn sub(self, b: Self) -> Self { Self::new(self.x-b.x,self.y-b.y) } }
impl Mul<f32> for V { type Output = Self; fn mul(self, k: f32) -> Self { Self::new(self.x*k,self.y*k) } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { E, SE, S, SW, W, NW, N, NE }
impl Direction {
    pub fn from_vector(v: V) -> Self {
        use Direction::*;
        let octant = ((v.y.atan2(v.x) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8);
        [E,SE,S,SW,W,NW,N,NE][octant as usize]
    }
    pub fn vector(self) -> V {
        use Direction::*;
        match self { E=>V::new(1.,0.), SE=>V::new(1.,1.), S=>V::new(0.,1.), SW=>V::new(-1.,1.),
            W=>V::new(-1.,0.), NW=>V::new(-1.,-1.), N=>V::new(0.,-1.), NE=>V::new(1.,-1.) }.unit()
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Input { pub movement: V, pub sprint: bool, pub attack: bool, pub skill: bool, pub heal: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const WALLS: [Wall; 6] = [
    Wall{x:360.,y:260.,w:140.,h:100.}, Wall{x:1260.,y:230.,w:180.,h:100.},
    Wall{x:280.,y:780.,w:180.,h:120.}, Wall{x:1290.,y:800.,w:130.,h:160.},
    Wall{x:680.,y:190.,w:260.,h:72.}, Wall{x:850.,y:910.,w:250.,h:78.},
];
fn blocked(p: V, r: f32) -> bool {
    if p.x-r < 0. || p.y-r < 0. || p.x+r > WIDTH || p.y+r > HEIGHT { return true; }
    WALLS.iter().any(|w| {
        let near = V::new(p.x.clamp(w.x,w.x+w.w),p.y.clamp(w.y,w.y+w.h));
        (p-near).len() < r
    })
}
fn move_body(p: V, delta: V, radius: f32) -> V {
    let mut p = p;
    let x = p+V::new(delta.x,0.);
    if !blocked(x,radius) { p.x=x.x; }
    let y = p+V::new(0.,delta.y);
    if !blocked(y,radius) { p.y=y.y; }
    p
}
#[derive(Clone, Debug)]
pub struct Player {
    pub pos: V, pub facing: Direction, pub hp: f32, pub max_hp: f32, pub stamina: f32,
    pub level: u32, pub xp: u32, pub medkits: u32, pub scrap: u32, pub moving: bool,
    pub running: bool, pub animation_clock: f32, pub attack_flash: f32, pub skill_flash: f32,
    pub attack_cd: f32, pub skill_cd: f32, pub heal_cd: f32, pub hurt_cd: f32,
    exhausted: bool,
}
impl Player {
    fn new() -> Self { Self { pos:V::new(WIDTH/2.,HEIGHT/2.), facing:Direction::S,
        hp:100.,max_hp:100.,stamina:100.,level:1,xp:0,medkits:2,scrap:0,
        moving:false,running:false,animation_clock:0.,attack_flash:0.,skill_flash:0.,
        attack_cd:0.,skill_cd:0.,heal_cd:0.,hurt_cd:0.,exhausted:false } }
    pub fn xp_goal(&self) -> u32 { 40 + self.level.saturating_mul(20) }
    fn award_xp(&mut self, amount: u32) {
        self.xp=self.xp.saturating_add(amount);
        while self.xp>=self.xp_goal() {
            self.xp-=self.xp_goal(); self.level+=1; self.max_hp+=8.;
            self.hp=(self.hp+20.).min(self.max_hp);
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Grunt, Runner, Tank, Boss }
impl Kind {
    pub fn radius(self) -> f32 { match self {Self::Grunt=>13.,Self::Runner=>10.,Self::Tank=>21.,Self::Boss=>34.} }
    fn speed(self) -> f32 { match self {Self::Grunt=>76.,Self::Runner=>128.,Self::Tank=>46.,Self::Boss=>57.} }
    fn hp(self) -> f32 { match self {Self::Grunt=>38.,Self::Runner=>25.,Self::Tank=>100.,Self::Boss=>360.} }
    fn damage(self) -> f32 { match self {Self::Grunt=>8.,Self::Runner=>6.,Self::Tank=>15.,Self::Boss=>22.} }
    fn xp(self) -> u32 { match self {Self::Grunt=>12,Self::Runner=>15,Self::Tank=>28,Self::Boss=>150} }
}
#[derive(Clone, Debug)]
pub struct Enemy { pub pos: V, pub kind: Kind, pub hp: f32, pub max_hp: f32, pub hit_cd: f32 }
impl Enemy { fn new(pos: V, kind: Kind, wave: u32) -> Self {
    let hp = kind.hp()*(1.+0.12*(wave.saturating_sub(1).min(100) as f32));
    Self { pos,kind,hp,max_hp:hp,hit_cd:0. }
}}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item { Medkit, Scrap }
#[derive(Clone, Debug)]
pub struct Drop { pub pos: V, pub item: Item, pub ttl: f32 }

#[derive(Clone, Debug)]
pub struct Game {
    pub player: Player, pub enemies: Vec<Enemy>, pub loot: Vec<Drop>,
    pub wave: u32, pub kills: u32, pub elapsed: f32, pub dead: bool,
    pub pending: u32, pub wave_delay: f32, spawn_cd: f32, boss_pending: bool, rng: u64,
}
impl Game {
    pub fn new(seed: u64) -> Self {
        Self { player:Player::new(), enemies:Vec::with_capacity(ENEMY_CAP),
            loot:Vec::with_capacity(LOOT_CAP), wave:1,kills:0,elapsed:0.,dead:false,
            pending:8,wave_delay:1.,spawn_cd:0.,boss_pending:false,rng:seed.max(1) }
    }
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 7; self.rng ^= self.rng << 17;
        ((self.rng >> 40) as u32) as f32 / 16777216.0
    }
    fn spawn(&mut self) -> bool {
        if self.enemies.len()>=ENEMY_CAP || self.pending==0 { return false; }
        let kind = if self.boss_pending { Kind::Boss } else {
            let roll=self.random();
            if self.wave>=3 && roll<0.18 { Kind::Tank }
            else if self.wave>=2 && roll<0.44 { Kind::Runner } else { Kind::Grunt }
        };
        for _ in 0..24 {
            let angle=self.random()*std::f32::consts::TAU;
            let distance=360.+self.random()*170.;
            let pos=self.player.pos+V::new(angle.cos(),angle.sin())*distance;
            if !blocked(pos,kind.radius()) && self.enemies.iter().all(|e|(e.pos-pos).len()>e.kind.radius()+kind.radius()) {
                self.enemies.push(Enemy::new(pos,kind,self.wave));
                self.pending-=1;
                self.boss_pending=false;
                return true;
            }
        }
        false
    }
    fn drop_item(&mut self, pos: V, boss: bool) {
        if self.loot.len()>=LOOT_CAP { return; }
        let roll=self.random();
        let item=if boss || roll<0.20 { Some(Item::Medkit) }
            else if roll<0.68 { Some(Item::Scrap) } else { None };
        if let Some(item)=item { self.loot.push(Drop{pos,item,ttl:40.}); }
    }
    /// Exactly one fixed simulation tick. No wall clock or graphics dependencies.
    pub fn tick(&mut self, input: Input) {
        if self.dead { return; }
        let dt=STEP;
        self.elapsed+=dt;
        {
            let p=&mut self.player;
            p.attack_cd=(p.attack_cd-dt).max(0.);
            p.skill_cd=(p.skill_cd-dt).max(0.);
            p.heal_cd=(p.heal_cd-dt).max(0.);
            p.hurt_cd=(p.hurt_cd-dt).max(0.);
            p.attack_flash=(p.attack_flash-dt).max(0.);
            p.skill_flash=(p.skill_flash-dt).max(0.);
            let raw=input.movement;
            let movement=if raw.x.is_finite()&&raw.y.is_finite()&&raw.len()>0.12 { raw.limit() } else {V::default()};
            if movement.len()>0. { p.facing=Direction::from_vector(movement); }
            if p.exhausted && p.stamina>=25. { p.exhausted=false; }
            let wants_run=input.sprint && movement.len()>0. && !p.exhausted;
            if wants_run {
                p.stamina=(p.stamina-32.*dt).max(0.);
                if p.stamina==0. { p.exhausted=true; }
            } else { p.stamina=(p.stamina+24.*dt).min(100.); }
            let old=p.pos;
            p.pos=move_body(old,movement*if wants_run { 235.*dt } else { 145.*dt },15.);
            p.moving=(p.pos-old).len()>0.01;
            p.running=p.moving&&wants_run;
            if p.moving { p.animation_clock+=dt*if p.running {1.6}else{1.}; } else {p.animation_clock=0.;}
            if input.heal && p.heal_cd<=0. && p.medkits>0 && p.hp<p.max_hp-1. {
                p.medkits-=1; p.hp=(p.hp+35.).min(p.max_hp); p.heal_cd=1.0;
            }
            let attack=input.attack&&p.attack_cd<=0.;
            let skill=input.skill&&p.skill_cd<=0.;
            if attack {p.attack_cd=0.38;p.attack_flash=0.14;}
            if skill {p.skill_cd=5.;p.skill_flash=0.28;}
            if attack||skill {
                let facing=p.facing.vector();
                for e in &mut self.enemies {
                    let offset=e.pos-p.pos; let d=offset.len();
                    if attack && d<=ATTACK_RANGE+e.kind.radius() && (d<1.||facing.dot(offset.unit())>=0.15) {
                        e.hp-=24.+p.level as f32*3.;
                    }
                    if skill && d<=SKILL_RANGE+e.kind.radius() {e.hp-=45.+p.level as f32*5.;}
                }
            }
        }
        let mut i=0;
        while i<self.enemies.len() {
            if self.enemies[i].hp<=0. {
                let e=self.enemies.swap_remove(i); self.kills+=1;
                self.player.award_xp(e.kind.xp()); self.drop_item(e.pos,e.kind==Kind::Boss);
            } else { i+=1; }
        }
        let pos=self.player.pos;
        for e in &mut self.enemies {
            e.hit_cd=(e.hit_cd-dt).max(0.);
            let offset=pos-e.pos; let reach=e.kind.radius()+15.+5.;
            if offset.len()>reach {
                let delta=offset.unit()*e.kind.speed()*dt;
                let old=e.pos;
                e.pos=move_body(old,delta,e.kind.radius());
                // Minimal obstacle steering; replace with navigation grid for production maps.
                if (e.pos-old).len()<0.01 {
                    let side=V::new(-delta.y,delta.x);
                    let moved=move_body(old,side,e.kind.radius());
                    e.pos=if (moved-old).len()>0.01 {moved} else {move_body(old,side*(-1.),e.kind.radius())};
                }
            }
            if (pos-e.pos).len()<=reach && e.hit_cd<=0. && self.player.hurt_cd<=0. {
                self.player.hp=(self.player.hp-e.kind.damage()).max(0.);
                self.player.hurt_cd=0.32; e.hit_cd=0.9;
            }
        }
        // Pairwise separation is bounded by ENEMY_CAP. Prevent enemy stacks without
        // letting separation tunnel through the environment.
        for a in 0..self.enemies.len() {
            for b in a+1..self.enemies.len() {
                let (left,right)=self.enemies.split_at_mut(b);
                let e=&mut left[a]; let f=&mut right[0];
                let delta=f.pos-e.pos; let distance=delta.len();
                let overlap=e.kind.radius()+f.kind.radius()-distance;
                if overlap>0. {
                    let n=if distance>0.001 {delta.unit()}else{V::new(1.,0.)};
                    let push=n*(overlap*0.25).min(3.);
                    e.pos=move_body(e.pos,push*(-1.),e.kind.radius());
                    f.pos=move_body(f.pos,push,f.kind.radius());
                }
            }
        }
        for item in &mut self.loot {
            item.ttl-=dt;
            if item.ttl>0. && (item.pos-pos).len()<=30. {
                match item.item {Item::Medkit=>self.player.medkits+=1,Item::Scrap=>self.player.scrap+=1}
                item.ttl=0.;
            }
        }
        self.loot.retain(|d|d.ttl>0.);
        if self.player.hp<=0. {self.dead=true;return;}
        if self.wave_delay>0. {self.wave_delay=(self.wave_delay-dt).max(0.);}
        else if self.pending>0 {
            self.spawn_cd=(self.spawn_cd-dt).max(0.);
            if self.spawn_cd<=0. {
                self.spawn_cd=if self.spawn(){(0.72-0.025*self.wave as f32).max(0.22)}else{0.15};
            }
        } else if self.enemies.is_empty() {
            self.wave+=1; self.pending=(6+self.wave.saturating_mul(2)).min(72);
            self.boss_pending=self.wave%5==0; self.wave_delay=2.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn advance(g:&mut Game,input:Input,n:usize){for _ in 0..n{g.tick(input)}}
    #[test] fn all_eight_directions() {
        for direction in [Direction::E,Direction::SE,Direction::S,Direction::SW,Direction::W,Direction::NW,Direction::N,Direction::NE] {
            assert_eq!(Direction::from_vector(direction.vector()),direction);
        }
    }
    #[test] fn diagonal_speed_is_normalized(){
        let mut a=Game::new(1);let mut b=a.clone();
        a.tick(Input{movement:V::new(1.,0.),..Input::default()});
        b.tick(Input{movement:V::new(1.,1.),..Input::default()});
        let start=V::new(WIDTH/2.,HEIGHT/2.);
        assert!(((a.player.pos-start).len()-(b.player.pos-start).len()).abs()<0.001);
    }
    #[test] fn collision_blocks_boundary_and_wall(){
        assert_eq!(move_body(V::new(15.,100.),V::new(-3.,0.),15.).x,15.);
        assert_eq!(move_body(V::new(345.,300.),V::new(4.,0.),15.).x,345.);
    }
    #[test] fn exhaustion_recovers(){
        let mut g=Game::new(7);g.player.stamina=0.1;
        let input=Input{movement:V::new(1.,0.),sprint:true,..Input::default()};
        g.tick(input);assert!(g.player.exhausted);
        g.tick(input);assert!(!g.player.running);
        advance(&mut g,Input::default(),90);
        g.tick(input);assert!(g.player.running);assert!(!g.player.exhausted);
    }
    #[test] fn heal_consumes_once_and_clamps(){
        let mut g=Game::new(1);g.player.hp=80.;
        g.tick(Input{heal:true,..Input::default()});
        assert_eq!(g.player.hp,100.);assert_eq!(g.player.medkits,1);
        g.tick(Input{heal:true,..Input::default()});assert_eq!(g.player.medkits,1);
    }
    #[test] fn attack_awards_xp_only_once(){
        let mut g=Game::new(1);g.player.facing=Direction::E;
        let mut e=Enemy::new(g.player.pos+V::new(55.,0.),Kind::Grunt,1);e.hp=1.;
        g.enemies.push(e);g.tick(Input{attack:true,..Input::default()});
        assert_eq!(g.kills,1);assert_eq!(g.player.xp,12);assert!(g.enemies.is_empty());
        g.tick(Input{attack:true,..Input::default()});assert_eq!(g.kills,1);
    }
    #[test] fn wave_five_boss(){
        let mut g=Game::new(1);g.wave=4;g.pending=0;g.wave_delay=0.;
        g.tick(Input::default());assert_eq!(g.wave,5);assert!(g.boss_pending);
        g.wave_delay=0.;g.tick(Input::default());
        assert!(g.enemies.iter().any(|e|e.kind==Kind::Boss));
    }
    #[test] fn automatic_spawn_and_seeded_simulation(){
        let mut a=Game::new(5);let mut b=Game::new(5);
        advance(&mut a,Input::default(),180);advance(&mut b,Input::default(),180);
        assert!(!a.enemies.is_empty());assert_eq!(a.enemies.len(),b.enemies.len());
        assert_eq!(a.enemies[0].pos,b.enemies[0].pos);
        assert!(a.enemies.len()<=ENEMY_CAP);
    }
    #[test] fn loot_pickup_and_level_up(){
        let mut g=Game::new(1);g.player.xp=59;g.player.award_xp(12);
        assert_eq!(g.player.level,2);assert_eq!(g.player.xp,11);assert_eq!(g.player.max_hp,108.);
        g.loot.push(Drop{pos:g.player.pos,item:Item::Scrap,ttl:10.});
        g.tick(Input::default());assert_eq!(g.player.scrap,1);assert!(g.loot.is_empty());
    }
    #[test] fn death_freezes_simulation(){
        let mut g=Game::new(1);g.player.hp=1.;
        g.enemies.push(Enemy::new(g.player.pos,Kind::Grunt,1));
        g.tick(Input::default());assert!(g.dead);let t=g.elapsed;
        g.tick(Input::default());assert_eq!(t,g.elapsed);
    }
}
