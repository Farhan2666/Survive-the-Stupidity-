use super::*;
fn game()->Game{Game::new(7,Character::PakGemoy)}
fn advance(g:&mut Game,n:usize,input:Input){for _ in 0..n{g.tick(input);}}
#[test]fn character_catalogue_is_distinct(){
    for (i,a) in CHARACTERS.iter().enumerate(){for b in &CHARACTERS[i+1..]{
        assert_ne!(a.spec().name,b.spec().name);assert_ne!(a.spec().style,b.spec().style);
    }}
}
#[test]fn all_directions_and_normalized_diagonal(){
    for d in [Direction::E,Direction::SE,Direction::S,Direction::SW,Direction::W,Direction::NW,Direction::N,Direction::NE]{assert_eq!(Direction::from_vector(d.vector()),d);}
    let mut a=game();let mut b=a.clone();let p=a.player.pos;
    a.tick(Input{movement:V::new(1.,0.),..Input::default()});b.tick(Input{movement:V::new(1.,1.),..Input::default()});
    assert!(((a.player.pos-p).len()-(b.player.pos-p).len()).abs()<0.001);
}
#[test]fn attack_is_automatic_and_kill_drops_xp(){
    let mut g=game();let pos=g.player.pos+V::new(70.,0.);
    let mut e=Enemy::new(pos,Kind::Meme,0);e.hp=1.;g.enemies.push(e);
    g.tick(Input::default());
    assert_eq!(g.kills,0);assert_eq!(g.combat.shots.len(),1);
    advance(&mut g,15,Input::default());assert_eq!(g.kills,1);assert_eq!(g.player.xp+g.gems.iter().map(|g|g.value).sum::<u32>(),3);
}
#[test]fn pickup_gives_xp_and_opens_three_distinct_choices(){
    let mut g=game();g.add_gem(g.player.pos,15);g.tick(Input::default());
    assert_eq!(g.phase,Phase::Upgrade);assert_eq!(g.player.level,2);
    assert_ne!(g.offers[0],g.offers[1]);assert_ne!(g.offers[0],g.offers[2]);assert_ne!(g.offers[1],g.offers[2]);
}
#[test]fn levelup_pauses_time_and_rejects_invalid_or_double_choice(){
    let mut g=game();g.player.xp=15;g.tick(Input::default());let t=g.ticks;let pos=g.player.pos;
    advance(&mut g,60,Input{movement:V::new(1.,0.),dash:true,ultimate:true});
    assert_eq!(g.ticks,t);assert_eq!(g.player.pos,pos);
    assert!(!g.choose(3));assert!(g.choose(0));assert!(!g.choose(0));assert_eq!(g.phase,Phase::Playing);
}
#[test]fn multiple_levels_are_sequential(){
    let mut g=game();g.player.xp=37;g.tick(Input::default());
    assert_eq!(g.player.level,2);assert!(g.choose(0));assert_eq!(g.player.level,3);assert_eq!(g.phase,Phase::Upgrade);
    assert!(g.choose(0));assert_eq!(g.phase,Phase::Playing);
}
#[test]fn evolution_requires_weapon_and_aura(){
    let mut g=game();g.player.build.weapon=4;g.player.build.aura=2;g.phase=Phase::Upgrade;
    g.offers=[Upgrade::Weapon,Upgrade::Aura,Upgrade::Power];assert!(g.choose(0));assert!(!g.player.build.evolved);
    g.phase=Phase::Upgrade;g.offers=[Upgrade::Aura,Upgrade::Power,Upgrade::Haste];let damage=g.player.damage();
    assert!(g.choose(0));assert!(g.player.build.evolved);assert!(g.player.damage()>damage);
}
#[test]fn maxed_build_still_offers_three_choices(){
    let mut g=game();g.player.build=Build{weapon:5,aura:5,meteor:5,orbit:5,chain:5,drone:5,power:5,haste:5,vitality:5,magnet:5,speed:5,area:5,evolved:true,bonus_damage:0.};
    g.player.xp=15;g.tick(Input::default());
    assert_eq!(g.phase,Phase::Upgrade);assert!(g.offers.iter().all(|u|FALLBACK.contains(u)));
    assert_ne!(g.offers[0],g.offers[1]);assert_ne!(g.offers[1],g.offers[2]);assert_ne!(g.offers[0],g.offers[2]);
}
#[test]fn dash_has_cooldown_and_immunity(){
    let mut g=game();let start=g.player.pos;g.tick(Input{movement:V::new(1.,0.),dash:true,..Input::default()});
    assert!(g.player.dash_cd>3.);assert!(g.player.invul>0.);assert!(g.player.pos.x-start.x>9.);
    advance(&mut g,20,Input::default());let cd=g.player.dash_cd;g.tick(Input{dash:true,..Input::default()});
    assert!(g.player.dash_cd<cd);assert_eq!(g.player.dash_left,0.);
}
#[test]fn ultimate_requires_energy_and_consumes_charge(){
    let mut g=game();let pos=g.player.pos+V::new(180.,0.);let mut e=Enemy::new(pos,Kind::Tank,0);e.hp=80.;g.enemies.push(e);
    g.tick(Input{ultimate:true,..Input::default()});assert_eq!(g.enemies.len(),1);
    g.player.ultimate_charge=100.;g.tick(Input{ultimate:true,..Input::default()});
    assert!(g.cues.ultimate);assert_eq!(g.kills,0);
    advance(&mut g,55,Input::default());assert!(g.kills>=1);assert!(g.player.ultimate_charge<5.);
}
#[test]fn stupidity_meter_triggers_and_expires(){
    let mut g=game();g.stupidity=100.;g.tick(Input::default());assert!(g.event.is_some());assert_eq!(g.stupidity,0.);
    g.event_left=STEP*0.5;g.tick(Input::default());assert!(g.event.is_none());
}
#[test]fn spawning_depends_on_time_not_clearing_wave(){
    let mut g=game();advance(&mut g,120,Input::default());let n=g.enemies.len();assert!(n>=2);
    advance(&mut g,60,Input::default());assert!(g.enemies.len()>=n);
}
#[test]fn timed_boss_spawns_once(){
    let mut g=game();g.ticks=300*60-1;g.tick(Input::default());assert_eq!(g.enemies.iter().filter(|e|e.kind==Kind::Boss).count(),1);
    g.tick(Input::default());assert_eq!(g.enemies.iter().filter(|e|e.kind==Kind::Boss).count(),1);
}
#[test]fn final_boss_and_victory_gate(){
    let mut g=game();g.ticks=1140*60-1;g.tick(Input::default());assert!(g.enemies.iter().any(|e|e.kind==Kind::FinalBoss));
    g.ticks=1200*60-1;g.tick(Input::default());assert_ne!(g.phase,Phase::Victory);
    g.phase=Phase::Playing;for e in &mut g.enemies{if e.kind==Kind::FinalBoss{e.hp=0.;}}
    g.tick(Input::default());assert_eq!(g.phase,Phase::Victory);
}
#[test]fn caps_preserve_xp(){
    let mut g=game();
    for _ in 0..GEM_CAP+15{g.add_gem(V::new(100.,100.),2);}
    assert_eq!(g.gems.len(),GEM_CAP);assert_eq!(g.gems.iter().map(|x|x.value).sum::<u32>(),(GEM_CAP as u32+15)*2);
    for _ in 0..ENEMY_CAP+20{g.spawn_enemy(Kind::Meme);}
    assert_eq!(g.enemies.len(),ENEMY_CAP-4);assert!(g.spawn_enemy(Kind::Boss));
}
#[test]fn defeat_stops_simulation(){
    let mut g=game();g.player.hp=1.;g.player.attack_cd=1.;
    g.enemies.push(Enemy::new(g.player.pos,Kind::Meme,0));g.tick(Input::default());
    assert_eq!(g.phase,Phase::Defeat);let t=g.ticks;g.tick(Input::default());assert_eq!(g.ticks,t);
}
#[test]fn boss_telegraph_can_be_dodged(){
    let mut g=game();let mut e=Enemy::new(g.player.pos+V::new(100.,0.),Kind::Boss,0);e.attack_cd=0.;
    g.enemies.push(e);g.player.attack_cd=2.;g.tick(Input::default());assert!(g.enemies[0].windup>0.);
    let hp=g.player.hp;g.enemies[0].windup=STEP*0.5;g.player.invul=0.3;g.tick(Input::default());assert_eq!(g.player.hp,hp);
}
#[test]fn seeded_runs_match(){
    let mut a=game();let mut b=game();advance(&mut a,90,Input::default());advance(&mut b,90,Input::default());
    assert_eq!(a.enemies.len(),b.enemies.len());assert_eq!(a.enemies[0].pos,b.enemies[0].pos);
}

#[test]
fn dash_sprite_facing_follows_actual_dash_movement(){
    let mut g=game();
    g.tick(Input{movement:V::new(1.,0.),dash:true,..Input::default()});
    let p=g.player.pos;
    g.tick(Input{movement:V::new(0.,-1.),..Input::default()});
    assert_eq!(g.player.facing,Direction::E);
    assert!(g.player.pos.x>p.x && (g.player.pos.y-p.y).abs()<0.001);
}

#[test]
fn boss_tiers_rotate_distinct_fixed_hazards(){
    let p=V::new(1000.,900.);
    let mut warden=Enemy::new(p,Kind::Boss,600);
    warden.prepare_attack(p+V::new(100.,0.));
    assert_eq!(warden.attack,BossAttack::Nova);
    assert_eq!(warden.aim,p);assert!(warden.hazard_hits(p));assert!(!warden.hazard_hits(p+V::new(250.,0.)));
    warden.prepare_attack(p+V::new(100.,0.));
    assert_eq!(warden.attack,BossAttack::Target);
    assert_eq!(warden.aim,p+V::new(100.,0.));
    let mut minister=Enemy::new(p,Kind::Boss,900);
    minister.prepare_attack(p+V::new(100.,0.));
    assert_eq!(minister.attack,BossAttack::Lane);
    assert!(minister.hazard_hits(p+V::new(250.,0.)));
    assert!(!minister.hazard_hits(p+V::new(250.,120.)));
    assert!(!minister.hazard_hits(p+V::new(450.,0.)));
}
#[test]
fn telegraphed_lane_does_not_track_moving_player(){
    let mut g=game();
    g.player.attack_cd=5.;g.spawn_cd=5.;
    let p=g.player.pos;
    let mut e=Enemy::new(p-V::new(120.,0.),Kind::Boss,900);
    e.attack_cd=0.;g.enemies.push(e);
    g.tick(Input::default());
    let aim=g.enemies[0].aim;
    assert_eq!(g.enemies[0].attack,BossAttack::Lane);
    g.player.pos=p+V::new(0.,150.);
    g.enemies[0].windup=STEP*0.5;
    let hp=g.player.hp;g.tick(Input::default());
    assert_eq!(g.enemies[0].aim,aim);assert_eq!(g.player.hp,hp);
}
#[test]
fn final_boss_has_enraged_attack_cooldown(){
    let p=V::new(1000.,900.);
    let mut e=Enemy::new(p,Kind::FinalBoss,1140);
    e.prepare_attack(p);let initial=e.attack_cd;
    e.hp=e.max_hp*0.4;e.prepare_attack(p+V::new(100.,0.));
    assert!(e.attack_cd<initial);assert_eq!(e.attack,BossAttack::Lane);
}

#[test]
fn primary_weapons_create_real_objects(){
 use crate::combat::Art;
 for (ch,art) in [(Character::PakGemoy,Art::Palm),(Character::PakLurus,Art::Paper),(Character::MasPisang,Art::Banana),(Character::BangMigas,Art::Oil),(Character::SiTraktor,Art::Mini)]{
  let mut g=Game::new(7,ch);let p=g.player.pos;g.enemies.push(Enemy::new(p+V::new(130.,0.),Kind::Tank,0));g.tick(Input::default());
  assert!(g.combat.shots.iter().any(|s|s.art==art)||g.combat.helpers.iter().any(|h|h.art==art));assert_eq!(g.enemies[0].hp,g.enemies[0].max_hp);
 }
}
#[test]
fn piercing_and_boomerang_travel(){
 let mut g=Game::new(9,Character::PakLurus);let p=g.player.pos;g.spawn_cd=100.;
 for x in [85.,145.]{let mut e=Enemy::new(p+V::new(x,0.),Kind::Tank,0);e.hp=1000.;e.max_hp=1000.;g.enemies.push(e);}
 g.tick(Input::default());g.player.attack_cd=100.;advance(&mut g,25,Input::default());assert!(g.enemies.iter().all(|e|(e.hp-968.).abs()<0.01));
 let mut g=Game::new(9,Character::MasPisang);g.spawn_cd=100.;let p=g.player.pos;g.enemies.push(Enemy::new(p+V::new(200.,0.),Kind::Tank,0));g.tick(Input::default());g.player.attack_cd=100.;
 advance(&mut g,36,Input::default());assert!(g.combat.shots.iter().any(|s|s.returning));advance(&mut g,100,Input::default());assert!(g.combat.shots.is_empty());
}
#[test]
fn persistent_oil_and_pause(){
 let mut g=Game::new(2,Character::BangMigas);g.spawn_cd=100.;let p=g.player.pos;g.enemies.push(Enemy::new(p+V::new(70.,0.),Kind::Tank,0));g.tick(Input::default());g.player.attack_cd=100.;
 advance(&mut g,16,Input::default());assert!(!g.combat.zones.is_empty());let age=g.combat.zones[0].age;let hp=g.enemies[0].hp;g.phase=Phase::Upgrade;
 advance(&mut g,30,Input::default());assert_eq!(g.combat.zones[0].age,age);g.phase=Phase::Playing;advance(&mut g,30,Input::default());assert!(g.enemies[0].hp<hp);
}
#[test]
fn shared_weapons_coexist_and_evolve(){
 use crate::combat::Art;
 let mut g=game();g.spawn_cd=100.;let p=g.player.pos;g.enemies.push(Enemy::new(p+V::new(200.,0.),Kind::Tank,0));
 let b=&mut g.player.build;b.meteor=5;b.area=3;b.orbit=5;b.speed=3;b.chain=5;b.power=3;b.drone=5;b.haste=3;
 assert!([Upgrade::Meteor,Upgrade::Orbit,Upgrade::Chain,Upgrade::Drone].iter().all(|&u|b.extra_evolved(u)));
 g.tick(Input::default());assert!(g.combat.zones.iter().any(|z|z.art==Art::Meteor));assert!(g.combat.helpers.iter().any(|h|h.art==Art::Blade));assert!(g.combat.helpers.iter().any(|h|h.art==Art::Drone));assert!(g.combat.impacts.iter().any(|i|i.art==Art::Lightning));
}

#[test]
fn xl_enemy_tick_routes_around_school_in_real_simulation(){
    let mut g=game();
    g.player.pos=V::new(820.,650.);
    g.enemies.push(Enemy::new(V::new(820.,340.),Kind::Meme,0));
    for _ in 0..1200{
        g.ticks+=1;let prev=g.enemies[0].pos;g.enemy_tick();
        let p=g.enemies[0].pos;
        assert!(arena_geometry::free(p,12.)&&arena_geometry::clear(prev,p,12.));
    }
    assert!((g.enemies[0].pos-g.player.pos).len()<=28.1,"enemy stuck: {:?}",g.enemies[0].pos);
}

#[test]
fn enemy_v2_direction_rows_and_state_frames(){
    use enemy_motion::{direction_row,enemy_type,EnemyState as S};
    for (i,d) in [Direction::N,Direction::NE,Direction::E,Direction::SE,Direction::S,Direction::SW,Direction::W,Direction::NW].into_iter().enumerate(){assert_eq!(direction_row(d),i);}
    assert_eq!([enemy_type(Kind::Meme),enemy_type(Kind::Runner),enemy_type(Kind::Tank),enemy_type(Kind::Boss)],[Some(0),Some(1),Some(2),None]);
    for s in [S::Idle,S::Walk,S::Run,S::Attack,S::Hurt,S::Death]{
        assert_eq!(s.frame(0.),0);assert!(s.frame(20.)<s.frames());
    }
    assert_eq!(S::Death.frame(10.),11);assert_eq!(S::Attack.frame(10.),13);
    assert_eq!(S::Walk.frame(2.),11);
}
#[test]
fn enemy_v2_motion_actual_displacement_attack_lock_and_hurt(){
    use enemy_motion::{EnemyMotion,EnemyState as S};
    let mut m=EnemyMotion::default();
    m.advance(V::new(1.,-1.),V::new(0.,1.),false,false);
    assert_eq!((m.state,m.facing),(S::Walk,Direction::NE));
    m.advance(V::new(-2.,0.),V::new(0.,1.),false,true);
    assert_eq!((m.state,m.facing),(S::Run,Direction::W));
    m.advance(V::default(),V::new(1.,0.),true,false);
    assert_eq!((m.state,m.facing),(S::Attack,Direction::E));
    m.advance(V::default(),V::new(-1.,0.),true,false);
    assert_eq!(m.facing,Direction::E);
    m.hit();m.advance(V::default(),V::default(),false,false);
    assert_eq!(m.state,S::Hurt);
    m.hit();m.advance(V::default(),V::default(),false,false);
    assert!(m.age>0.);
    for _ in 0..30{m.advance(V::default(),V::default(),false,false);}
    assert_eq!(m.state,S::Idle);
}
#[test]
fn enemy_v2_death_is_visual_only_and_bounded(){
    use enemy_motion::{CORPSE_CAP,CORPSE_LIFE};
    let mut g=game();g.spawn_cd=100.;let p=g.player.pos+V::new(150.,0.);
    for _ in 0..CORPSE_CAP+3{
        let mut e=Enemy::new(p,Kind::Meme,0);e.take_damage(e.hp+1.);g.enemies.push(e);
    }
    g.reap();
    assert!(g.enemies.is_empty());assert_eq!(g.kills,(CORPSE_CAP+3) as u32);
    assert_eq!(g.corpses.len(),CORPSE_CAP);assert_eq!(g.gems.len(),CORPSE_CAP+3);
    g.phase=Phase::Playing;for _ in 0..(CORPSE_LIFE/STEP).ceil() as usize+2{g.tick(Input::default());}
    assert!(g.corpses.is_empty());
}
