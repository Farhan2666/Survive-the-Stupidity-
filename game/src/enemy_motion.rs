//! Fixed-step visual state for ordinary enemies. No damage or AI decisions here.
use crate::{Direction, Kind, V, STEP};

pub const CORPSE_CAP: usize = 64;
pub const CORPSE_LIFE: f32 = 1.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum EnemyState { Idle, Walk, Run, Attack, Hurt, Death }
impl EnemyState {
    pub const fn frames(self) -> usize {
        match self { Self::Idle=>8, Self::Walk|Self::Run=>13, Self::Attack=>14, Self::Hurt=>6, Self::Death=>12 }
    }
    pub const fn fps(self) -> f32 {
        match self { Self::Idle=>7., Self::Walk=>12., Self::Run|Self::Attack=>18., Self::Hurt=>15., Self::Death=>13. }
    }
    pub fn duration(self) -> f32 { self.frames() as f32 / self.fps() }
    pub fn frame(self, age: f32) -> usize {
        let i = (age.max(0.) * self.fps()) as usize;
        match self { Self::Idle|Self::Walk|Self::Run=>i%self.frames(), _=>i.min(self.frames()-1) }
    }
}
pub const fn direction_row(d: Direction) -> usize {
    match d { Direction::N=>0, Direction::NE=>1, Direction::E=>2, Direction::SE=>3,
        Direction::S=>4, Direction::SW=>5, Direction::W=>6, Direction::NW=>7 }
}
/// Existing archetypes keep their original stats and spawn schedule.
pub const fn enemy_type(kind: Kind) -> Option<usize> {
    match kind { Kind::Meme=>Some(0), Kind::Runner=>Some(1), Kind::Tank=>Some(2), _=>None }
}
#[derive(Clone, Copy, Debug)]
pub struct EnemyMotion {
    pub facing: Direction,
    pub state: EnemyState,
    pub age: f32,
    hurt_left: f32,
}
impl Default for EnemyMotion {
    fn default() -> Self { Self { facing:Direction::S, state:EnemyState::Idle, age:0., hurt_left:0. } }
}
impl EnemyMotion {
    pub fn hit(&mut self) {
        // Frequent damage cannot reset the hurt pose every simulation tick.
        if self.hurt_left <= 0. { self.hurt_left=EnemyState::Hurt.duration(); }
    }
    pub fn advance(&mut self, displacement: V, toward_player: V, contact: bool, running: bool) {
        let moving=displacement.length_sq()>0.0001;
        let state=if self.hurt_left>0. { self.hurt_left=(self.hurt_left-STEP).max(0.); EnemyState::Hurt }
            else if contact { EnemyState::Attack }
            else if moving { if running {EnemyState::Run} else {EnemyState::Walk} }
            else {EnemyState::Idle};
        // A swing has a fixed facing until its recovery finishes. Contact attacks
        // are visual cues for existing continuous contact damage, not damage events.
        let restart=state==EnemyState::Attack && (self.state!=state || self.age+STEP>=state.duration());
        if state==EnemyState::Attack {
            if restart && toward_player.length_sq()>0.0001 {self.facing=Direction::from_vector(toward_player);}
        } else if moving { self.facing=Direction::from_vector(displacement); }
        if state!=self.state || restart {self.state=state; self.age=0.;}
        else {self.age+=STEP;}
    }
}
#[derive(Clone, Copy, Debug)]
pub struct EnemyCorpse {
    pub pos: V,
    pub kind: Kind,
    pub facing: Direction,
    pub age: f32,
}
