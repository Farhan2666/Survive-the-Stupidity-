//! Deterministic, renderer-independent simulation. World units are logical pixels.
use std::ops::{Add, Sub, Mul};
mod inventory;
pub use inventory::{Item, Bag, Gear, Talents, Action, ActionError, BAG_SLOTS, MAX_GEAR, MAX_TALENT};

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
    pub level: u32, pub xp: u32, pub bag: Bag, pub gear: Gear, pub talents: Talents, pub moving: bool,
    pub running: bool, pub animation_clock: f32, pub attack_flash: f32, pub skill_flash: f32,
    pub attack_cd: f32, pub skill_cd: f32, pub heal_cd: f32, pub energy_cd:f32, pub hurt_cd: f32,
    exhausted: bool,
}
impl Player {
    fn new() -> Self { let mut bag=Bag::default();bag.add(Item::Medkit,2);bag.add(Item::EnergyDrink,1);
        Self { pos:V::new(WIDTH/2.,HEIGHT/2.), facing:Direction::S,
        hp:100.,max_hp:100.,stamina:100.,level:1,xp:0,bag,gear:Gear::default(),talents:Talents::default(),
        moving:false,running:false,animation_clock:0.,attack_flash:0.,skill_flash:0.,
        attack_cd:0.,skill_cd:0.,heal_cd:0.,energy_cd:0.,hurt_cd:0.,exhausted:false } }
    pub fn xp_goal(&self) -> u32 { 40u32.saturating_add(self.level.saturating_mul(20)) }
    pub fn attack_damage(&self)->f32 {24.+self.level as f32*3.+self.gear.attack_bonus()+f32::from(self.talents.power)*4.}
    pub fn skill_damage(&self)->f32 {45.+self.level as f32*5.+self.gear.attack_bonus()+f32::from(self.talents.power)*6.}
    fn award_xp(&mut self, amount: u32) {
        self.xp=self.xp.saturating_add(amount);
        while self.xp>=self.xp_goal() {
            self.xp-=self.xp_goal(); self.level+=1; self.max_hp+=8.;self.talents.points=self.talents.points.saturating_add(1);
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
    /// Inventory actions are explicit, atomic and valid even when the client pauses the run.
    pub fn apply_action(&mut self, action:Action)->Result<(),ActionError>{
        if self.dead {return Err(ActionError::RunEnded);}
        let p=&mut self.player;
        match action {
            Action::UseMedkit=>{
                if p.hp>=p.max_hp-0.01 {return Err(ActionError::NotNeeded);}
                if p.heal_cd>0. {return Err(ActionError::Cooldown);}
                if !p.bag.remove(Item::Medkit,1) {return Err(ActionError::NoItem);}
                p.hp=(p.hp+35.).min(p.max_hp);p.heal_cd=1.;
            }
            Action::UseEnergy=>{
                if p.stamina>=99.99 {return Err(ActionError::NotNeeded);}
                if p.energy_cd>0. {return Err(ActionError::Cooldown);}
                if !p.bag.remove(Item::EnergyDrink,1) {return Err(ActionError::NoItem);}
                p.stamina=(p.stamina+50.).min(100.);
                if p.stamina>=25. {p.exhausted=false;}
                p.energy_cd=2.;
            }
            Action::UpgradeWeapon=>{
                let cost=p.gear.weapon_cost().ok_or(ActionError::MaxLevel)?;
                if !p.bag.remove(Item::Scrap,cost){return Err(ActionError::NotEnoughScrap);}
                p.gear.weapon+=1;
            }
            Action::UpgradeArmor=>{
                let cost=p.gear.armor_cost().ok_or(ActionError::MaxLevel)?;
                if !p.bag.remove(Item::Scrap,cost){return Err(ActionError::NotEnoughScrap);}
                p.gear.armor+=1;
            }
            Action::Power|Action::Vitality|Action::Agility=>{
                let rank=match action{Action::Power=>&mut p.talents.power,Action::Vitality=>&mut p.talents.vitality,_=>&mut p.talents.agility};
                if *rank>=MAX_TALENT {return Err(ActionError::MaxLevel);}
                if p.talents.points==0 {return Err(ActionError::NoPoints);}
                *rank+=1;p.talents.points-=1;
                if action==Action::Vitality {p.max_hp+=12.;p.hp=(p.hp+12.).min(p.max_hp);}
            }
        }
        Ok(())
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
        let item=if boss || roll<0.18 { Some(Item::Medkit) }
            else if roll<0.65 { Some(Item::Scrap) }
            else if roll<0.77 {Some(Item::EnergyDrink)} else { None };
        if let Some(item)=item { self.loot.push(Drop{pos,item,ttl:40.}); }
        if boss && self.loot.len()<LOOT_CAP {
            self.loot.push(Drop{pos:pos+V::new(10.,0.),item:Item::Scrap,ttl:40.});
        }
    }
    /// Exactly one fixed simulation tick. No wall clock or graphics dependencies.
    pub fn tick(&mut self, input: Input) {
        if self.dead { return; }
        let dt=STEP;
        self.elapsed+=dt;
        // One shared item-use path prevents HUD and inventory from diverging.
        if input.heal {let _=self.apply_action(Action::UseMedkit);}
        {
            let p=&mut self.player;
            p.attack_cd=(p.attack_cd-dt).max(0.);
            p.skill_cd=(p.skill_cd-dt).max(0.);
            p.heal_cd=(p.heal_cd-dt).max(0.);
            p.energy_cd=(p.energy_cd-dt).max(0.);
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
            } else { p.stamina=(p.stamina+(24.+f32::from(p.talents.agility)*3.)*dt).min(100.); }
            let old=p.pos;
            let speed_bonus=f32::from(p.talents.agility)*6.;
            p.pos=move_body(old,movement*((if wants_run {235.} else {145.})+speed_bonus)*dt,15.);
            p.moving=(p.pos-old).len()>0.01;
            p.running=p.moving&&wants_run;
            if p.moving { p.animation_clock+=dt*if p.running {1.6}else{1.}; } else {p.animation_clock=0.;}
            let attack=input.attack&&p.attack_cd<=0.;
            let skill=input.skill&&p.skill_cd<=0.;
            if attack {p.attack_cd=0.38;p.attack_flash=0.14;}
            if skill {p.skill_cd=5.;p.skill_flash=0.28;}
            if attack||skill {
                let facing=p.facing.vector();
                for e in &mut self.enemies {
                    let offset=e.pos-p.pos; let d=offset.len();
                    if attack && d<=ATTACK_RANGE+e.kind.radius() && (d<1.||facing.dot(offset.unit())>=0.15) {
                        e.hp-=p.attack_damage();
                    }
                    if skill && d<=SKILL_RANGE+e.kind.radius() {e.hp-=p.skill_damage();}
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
                self.player.hp=(self.player.hp-e.kind.damage()*self.player.gear.damage_multiplier()).max(0.);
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
                // Keep the drop in the world when the bag cannot accept it.
                if self.player.bag.add(item.item,1)==1 {item.ttl=0.;}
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
        assert_eq!(g.player.hp,100.);assert_eq!(g.player.bag.count(Item::Medkit),1);
        g.tick(Input{heal:true,..Input::default()});assert_eq!(g.player.bag.count(Item::Medkit),1);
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
        g.tick(Input::default());assert_eq!(g.player.bag.count(Item::Scrap),1);assert!(g.loot.is_empty());
    }
    #[test] fn upgrades_spend_scrap_and_affect_combat(){
        let mut g=Game::new(1);let original=g.player.attack_damage();
        assert_eq!(g.apply_action(Action::UpgradeWeapon),Err(ActionError::NotEnoughScrap));
        g.player.bag.add(Item::Scrap,8);
        assert_eq!(g.apply_action(Action::UpgradeWeapon),Ok(()));
        assert_eq!(g.apply_action(Action::UpgradeArmor),Ok(()));
        assert_eq!(g.player.bag.count(Item::Scrap),0);
        assert_eq!(g.player.attack_damage(),original+5.);
        assert!((g.player.gear.damage_multiplier()-0.92).abs()<0.001);
        let mut e=Enemy::new(g.player.pos+V::new(40.,0.),Kind::Tank,1);
        e.hp=100.;g.enemies.push(e);g.player.facing=Direction::E;
        g.tick(Input{attack:true,..Input::default()});
        assert_eq!(g.enemies[0].hp,100.-original-5.);
    }
    #[test] fn talent_points_and_vitality(){
        let mut g=Game::new(1);assert_eq!(g.apply_action(Action::Power),Err(ActionError::NoPoints));
        g.player.award_xp(60);assert_eq!(g.player.talents.points,1);
        let hp=g.player.max_hp;assert_eq!(g.apply_action(Action::Vitality),Ok(()));
        assert_eq!(g.player.max_hp,hp+12.);assert_eq!(g.player.talents.points,0);
        assert_eq!(g.apply_action(Action::Agility),Err(ActionError::NoPoints));
    }
    #[test] fn energy_recovers_exhaustion_and_is_not_wasted(){
        let mut g=Game::new(1);
        assert_eq!(g.apply_action(Action::UseEnergy),Err(ActionError::NotNeeded));
        assert_eq!(g.player.bag.count(Item::EnergyDrink),1);
        g.player.stamina=0.;g.player.exhausted=true;
        assert_eq!(g.apply_action(Action::UseEnergy),Ok(()));
        assert_eq!(g.player.stamina,50.);assert!(!g.player.exhausted);
        assert_eq!(g.player.bag.count(Item::EnergyDrink),0);
    }
    #[test] fn full_inventory_preserves_world_drop(){
        let mut g=Game::new(1);g.player.bag=Bag::default();g.player.bag.add(Item::Scrap,240);
        g.loot.push(Drop{pos:g.player.pos,item:Item::Medkit,ttl:40.});
        g.tick(Input::default());assert_eq!(g.loot.len(),1);
        assert!(g.player.bag.remove(Item::Scrap,20));
        g.tick(Input::default());assert!(g.loot.is_empty());assert_eq!(g.player.bag.count(Item::Medkit),1);
    }
    #[test] fn upgrade_limits_and_death_guard(){
        let mut g=Game::new(1);g.player.gear.weapon=MAX_GEAR;g.player.bag.add(Item::Scrap,20);
        assert_eq!(g.apply_action(Action::UpgradeWeapon),Err(ActionError::MaxLevel));
        assert_eq!(g.player.bag.count(Item::Scrap),20);
        g.player.talents.power=MAX_TALENT;g.player.talents.points=1;
        assert_eq!(g.apply_action(Action::Power),Err(ActionError::MaxLevel));
        assert_eq!(g.player.talents.points,1);
        g.dead=true;assert_eq!(g.apply_action(Action::UpgradeArmor),Err(ActionError::RunEnded));
    }
    #[test] fn death_freezes_simulation(){
        let mut g=Game::new(1);g.player.hp=1.;
        g.enemies.push(Enemy::new(g.player.pos,Kind::Grunt,1));
        g.tick(Input::default());assert!(g.dead);let t=g.elapsed;
        g.tick(Input::default());assert_eq!(t,g.elapsed);
    }
}
