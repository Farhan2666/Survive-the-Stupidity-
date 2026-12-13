//! Native roguelite client with original world sprites and event-driven audio.
use macroquad::prelude::*;
mod control_editor;
mod settings_path;
mod character_art;
mod world_art;
mod game_audio;
mod ui;
use ui::{bar,center,panel,BRASS,BONE,MUTED,RUST,XP,INK};
use world_art::WorldArt;
use game_audio::GameAudio;
use character_art::CharacterArt;
use control_editor::{Controls,Editor,Exit};
use survive_the_stupidity::control_layout::Layout;
use survive_the_stupidity::profile::{Profile,Reward,Talent,Purchase,ACHIEVEMENTS};
use survive_the_stupidity::view_camera::world_view;
use survive_the_stupidity::{Game,Input,V,Character,Kind,Phase,Upgrade,CHARACTERS,STEP,RUN_SECONDS,ENEMY_CAP,DASH_CD,BossAttack};
fn config()->Conf{Conf{window_title:"Survive the Stupidity | Roguelite Core".to_owned(),window_width:1280,window_height:720,high_dpi:false,..Default::default()}}
fn backdrop(w:f32,h:f32){
    clear_background(Color::from_rgba(23,26,20,255));
    draw_rectangle(0.,h*0.245,w,h*0.54,Color::from_rgba(32,36,27,255));
    draw_line(0.,h*0.245,w,h*0.245,2.,BRASS);draw_line(0.,h*0.785,w,h*0.785,2.,BRASS);
    for i in 0..12{let x=w*(i as f32/12.);draw_rectangle(x,h*0.245,w*0.024,3.,RUST);}
}
fn tap()->Option<Vec2>{
    if let Some(t)=touches().iter().find(|t|t.phase==TouchPhase::Started){return Some(t.position);}
    if is_mouse_button_pressed(MouseButton::Left){let(x,y)=mouse_position();return Some(vec2(x,y));}None
}
fn character_rects()->[Rect;5]{
    let w=screen_width();let h=screen_height();let gap=w*0.014;let cw=(w*0.9-gap*4.)/5.;
    std::array::from_fn(|i|Rect::new(w*0.05+i as f32*(cw+gap),h*0.29,cw,h*0.46))
}
fn draw_select(art:&CharacterArt,world:&WorldArt,profile:&Profile){
    let w=screen_width();let h=screen_height();let fs=(h*0.040).clamp(12.,30.);
    backdrop(w,h);
    world.icon(0,vec2(w*0.12,h*0.09),h*0.105);world.icon(0,vec2(w*0.88,h*0.09),h*0.105);
    center("SURVIVE THE STUPIDITY",Rect::new(w*0.16,h*0.025,w*0.68,h*0.105),fs*1.85,BONE);
    center("REPUBLIC ABSURDIA  /  SELECT A SURVIVOR",Rect::new(w*0.06,h*0.125,w*0.88,h*0.03),fs*0.62,BRASS);
    ui::action(archive_entry(),"TALENTS / F3",BRASS);
    for (i,r) in character_rects().iter().enumerate(){
        let c=CHARACTERS[i];let s=c.spec();let cx=r.x+r.w*0.5;
        panel(*r,BRASS);draw_rectangle(r.x+r.w*0.055,r.y+r.h*0.05,r.w*0.89,r.h*0.43,INK);
        art.portrait(c,vec2(cx,r.y+r.h*0.27),(r.h*0.42).min(r.w*0.88));
        center(&format!("0{}",i+1),Rect::new(r.x+r.w*0.05,r.y+r.h*0.05,r.w*0.17,r.h*0.11),fs*0.64,BRASS);
        center(s.name,Rect::new(r.x,r.y+r.h*0.50,r.w,r.h*0.14),fs,BONE);
        world.weapon(c,vec2(r.x+r.w*0.17,r.y+r.h*0.70),(r.h*0.15).min(r.w*0.24));
        center(s.weapon,Rect::new(r.x+r.w*0.29,r.y+r.h*0.64,r.w*0.67,r.h*0.12),fs*0.73,BRASS);
        center(&format!("HP {}  /  M{}",s.hp as u32,profile.record(c).mastery()),Rect::new(r.x,r.y+r.h*0.76,r.w,r.h*0.085),fs*0.63,MUTED);
        ui::action(Rect::new(r.x+r.w*0.08,r.y+r.h*0.86,r.w*0.84,r.h*0.10),"DEPLOY",RUST);
    }
    center("AUTO ATTACK  /  MOVE TO SURVIVE  /  DASH + ULTIMATE",Rect::new(w*0.04,h*0.80,w*0.92,h*0.06),fs*0.72,BONE);
    center(&format!("MEME POINTS {}     WINS {} / {}     DEFEATED {}",profile.meme_points,profile.wins,profile.runs,profile.total_kills),Rect::new(w*0.04,h*0.88,w*0.92,h*0.055),fs*0.76,BRASS);
}
fn archive_entry()->Rect{Rect::new(screen_width()*0.76,screen_height()*0.155,screen_width()*0.19,screen_height()*0.07)}
fn archive_back()->Rect{Rect::new(screen_width()*0.04,screen_height()*0.04,screen_width()*0.17,screen_height()*0.09)}
fn talent_cards()->[Rect;3]{
    let w=screen_width();let h=screen_height();
    std::array::from_fn(|i|Rect::new(w*(0.05+i as f32*0.305),h*0.23,w*0.29,h*0.30))
}
fn draw_archive(profile:&Profile,world:&WorldArt,notice:&str){
    let w=screen_width();let h=screen_height();let fs=(h*0.038).clamp(12.,30.);
    clear_background(Color::from_rgba(23,26,20,255));
    ui::action(archive_back(),"BACK / ESC",BRASS);
    center("ABSURDIA ARCHIVE",Rect::new(w*0.23,h*0.025,w*0.54,h*0.09),fs*1.35,GOLD);
    center(&format!("Meme Points: {}",profile.meme_points),Rect::new(w*0.23,h*0.12,w*0.54,h*0.08),fs,GOLD);
    for (i,r) in talent_cards().iter().enumerate(){
        let t=Talent::ALL[i];let rank=profile.rank(t);
        let accent=if rank==Talent::MAX{GREEN}else{GOLD};panel(*r,accent);
        world.icon(i+1,vec2(r.x+r.w*0.12,r.y+r.h*0.22),r.h*0.23);
        center(t.label(),Rect::new(r.x+r.w*0.19,r.y,r.w*0.77,r.h*0.30),fs.min(r.w*0.078),WHITE);
        center(t.description(),Rect::new(r.x,r.y+r.h*0.30,r.w,r.h*0.19),fs*0.62,LIGHTGRAY);
        for j in 0..Talent::MAX {
            let x=r.x+r.w*(0.10+j as f32*0.16);
            draw_rectangle(x,r.y+r.h*0.53,r.w*0.13,r.h*0.07,if j<rank{accent}else{DARKGRAY});
        }
        let label=profile.price(t).map(|p|format!("BUY | {} MP",p)).unwrap_or_else(||"MAX RANK".into());
        let buy=Rect::new(r.x+r.w*0.1,r.y+r.h*0.68,r.w*0.8,r.h*0.22);
        panel(buy,if profile.price(t).is_some_and(|cost|cost<=profile.meme_points){GOLD}else{GRAY});
        center(&label,buy,fs*0.78,WHITE);
    }
    let earned=profile.achievements();
    center(&format!("ACHIEVEMENTS  {}/6",earned.iter().filter(|&&v|v).count()),Rect::new(0.,h*0.55,w,h*0.07),fs,GOLD);
    for (i,(name,desc)) in ACHIEVEMENTS.iter().enumerate(){
        let r=Rect::new(w*(0.05+(i%3) as f32*0.305),h*(0.63+(i/3) as f32*0.12),w*0.29,h*0.105);
        panel(r,if earned[i]{GREEN}else{GRAY});
        center(&format!("{}  {}",if earned[i]{"DONE"}else{"LOCKED"},name),Rect::new(r.x,r.y,r.w,r.h*0.55),fs*0.67,if earned[i]{GREEN}else{WHITE});
        center(desc,Rect::new(r.x,r.y+r.h*0.52,r.w,r.h*0.40),fs*0.54,LIGHTGRAY);
    }
    center(notice,Rect::new(0.,h*0.89,w,h*0.085),fs*0.72,WHITE);
}
fn held(a:KeyCode,b:KeyCode)->bool{is_key_down(a)||is_key_down(b)}
fn active(t:&Touch)->bool{matches!(t.phase,TouchPhase::Started|TouchPhase::Moved|TouchPhase::Stationary)}
fn sample(c:Controls,joy:&mut Option<u64>)->Input{
    let mut result=Input{movement:V::new((held(KeyCode::D,KeyCode::Right)as i32-held(KeyCode::A,KeyCode::Left)as i32)as f32,
        (held(KeyCode::S,KeyCode::Down)as i32-held(KeyCode::W,KeyCode::Up)as i32)as f32),
        dash:is_key_pressed(KeyCode::Space),ultimate:is_key_pressed(KeyCode::Q)};
    let ts=touches();
    if joy.is_some_and(|id|!ts.iter().any(|t|t.id==id&&active(t))){*joy=None;}
    if joy.is_none(){*joy=ts.iter().find(|t|active(t)&&t.phase==TouchPhase::Started&&t.position.distance(c.joy)<c.joy_r*1.7).map(|t|t.id);}
    for t in ts.iter().filter(|t|active(t)){
        if Some(t.id)==*joy{let d=(t.position-c.joy)/(c.joy_r*1.3);result.movement=V::new(d.x,d.y).limit();}
        else if t.phase==TouchPhase::Started{
            result.dash|=t.position.distance(c.dash)<=c.dash_r*1.15;
            result.ultimate|=t.position.distance(c.ult)<=c.ult_r*1.15;
        }
    }
    result
}
fn button(p:Vec2,r:f32,s:&str,progress:f32,accent:Color){
    let ready=progress>=0.999;
    draw_circle(p.x,p.y+3.,r+2.,Color::from_rgba(4,8,14,180));
    draw_circle(p.x,p.y,r,Color::from_rgba(23,26,20,218));
    draw_circle_lines(p.x,p.y,r,2.,MUTED);
    draw_circle_lines(p.x,p.y,r*0.82,1.,Color::from_rgba(93,96,75,180));
    if ready{draw_circle(p.x,p.y,r*0.80,Color::new(accent.r,accent.g,accent.b,0.22));}
    let segments=(progress.clamp(0.,1.)*40.).round() as usize;
    for i in 0..segments{
        let a=(i as f32/40.)*std::f32::consts::TAU-std::f32::consts::FRAC_PI_2;
        let b=((i+1) as f32/40.)*std::f32::consts::TAU-std::f32::consts::FRAC_PI_2;
        let q=p+vec2(a.cos(),a.sin())*(r-3.);
        let t=p+vec2(b.cos(),b.sin())*(r-3.);
        draw_line(q.x,q.y,t.x,t.y,(r*0.085).max(2.),accent);
    }
    center(s,Rect::new(p.x-r,p.y-r,r*2.,r*2.),r*0.39,WHITE);
}
fn upgrade_icon(world:&WorldArt,u:Upgrade,c:Character,p:Vec2,size:f32){
    if ui::is_weapon(u){world.hud_weapon(u,c,p,size);}else{ui::passive_icon(u,p,size);}
}
fn draw_hud(g:&Game,art:&CharacterArt,world:&WorldArt){
    let w=screen_width();let h=screen_height();let d=ui::Hud::new(w,h);let p=&g.player;let fs=(h*0.037).clamp(12.,30.);
    bar(d.xp,p.xp as f32/p.xp_goal().max(1) as f32,XP);
    ui::slot(d.portrait,1,false);
    art.portrait(p.character,vec2(d.portrait.x+d.portrait.w*0.5,d.portrait.y+d.portrait.h*0.5),d.portrait.w*0.92);
    draw_rectangle(d.name.x,d.name.y,d.name.w,d.name.h,INK);
    center(&format!("{} / LV {}",p.character.spec().name,p.level),d.name,fs*0.70,BONE);
    bar(d.hp,p.hp/p.max_hp,RUST);center(&format!("{:.0}/{:.0}",p.hp,p.max_hp),d.hp,fs*0.42,BONE);
    for (i,u) in ui::WEAPONS.iter().chain(ui::PASSIVES.iter()).enumerate(){
        let r=d.slots[i];let rank=p.build.rank(*u);
        let evo=if *u==Upgrade::Weapon{p.build.evolved}else{p.build.extra_evolved(*u)};
        ui::slot(r,rank,evo);
        if rank>0{upgrade_icon(world,*u,p.character,vec2(r.x+r.w*0.49,r.y+r.h*0.45),r.w*0.77);ui::rank_badge(r,rank);}
    }
    let remaining=RUN_SECONDS.saturating_sub(g.seconds());
    panel(d.timer,BRASS);center(&format!("{:02}:{:02}",remaining/60,remaining%60),d.timer,fs*1.45,BONE);
    draw_rectangle(d.kills.x,d.kills.y,d.kills.w,d.kills.h,INK);
    center(&format!("KILLS {}",g.kills),d.kills,fs*0.80,BONE);ui::action(d.pause,"II",MUTED);
    draw_rectangle(d.meter_label.x,d.meter_label.y,d.meter_label.w,d.meter_label.h,INK);
    center(&format!("STUPIDITY {:.0}%",g.stupidity),d.meter_label,fs*0.60,BRASS);bar(d.meter,g.stupidity/100.,BRASS);
    if let Some(e)=g.event{draw_rectangle(d.event.x,d.event.y,d.event.w,d.event.h,INK);center(&format!("{} {:.0}s",e.name(),g.event_left),d.event,fs*0.68,BRASS);}
    if let Some(boss)=g.enemies.iter().filter(|e|e.kind.boss()).max_by_key(|e|u8::from(e.kind==Kind::FinalBoss)){
        let label=if boss.windup>0.{boss.attack.name()}else{boss.boss_name()};
        draw_rectangle(d.boss_name.x,d.boss_name.y,d.boss_name.w,d.boss_name.h,INK);center(label,d.boss_name,fs*0.72,BRASS);bar(d.boss_hp,boss.hp/boss.max_hp,RUST);
    }else if remaining==0&&!g.final_defeated{center("DEFEAT FINAL BOSS",d.boss_name,fs*0.68,BRASS);}
}
fn render(g:&Game,c:Controls,input:Input,art:&CharacterArt,world:&WorldArt){
    let w=screen_width();let h=screen_height();
    let pos=vec2(g.player.pos.x,g.player.pos.y);
    let (camera,view)=world_view(pos,vec2(w,h));
    set_camera(&camera);
    clear_background(Color::from_rgba(13,20,27,255));
    let time=g.ticks as f32*STEP;
    world.arena(view);
    for gem in &g.gems{world.pickup(vec2(gem.pos.x,gem.pos.y),gem.value,time,view);}
    for e in &g.enemies{
        if e.windup>0.{
            let a=vec2(e.aim.x,e.aim.y);let r=e.hazard_radius();
            let tint=Color::from_rgba(235,67,55,75);
            if e.attack==BossAttack::Lane{
                let o=vec2(e.attack_origin.x,e.attack_origin.y);let d=(a-o).normalize_or_zero();
                let n=vec2(-d.y,d.x)*r;
                draw_line(o.x,o.y,a.x,a.y,r*2.,tint);
                draw_circle(o.x,o.y,r,tint);draw_circle(a.x,a.y,r,tint);
                draw_line(o.x+n.x,o.y+n.y,a.x+n.x,a.y+n.y,2.,RED);
                draw_line(o.x-n.x,o.y-n.y,a.x-n.x,a.y-n.y,2.,RED);
                draw_circle_lines(a.x,a.y,r,2.,RED);
            }else{
                draw_circle(a.x,a.y,r,tint);
                draw_circle_lines(a.x,a.y,r,3.,if e.attack==BossAttack::Nova{ORANGE}else{RED});
            }
        }
    }
    // Draw actors by their feet, so a lower character can occlude one behind it.
    // Bounded stack storage; no per-frame heap allocation or simulation change.
    let p=&g.player;
    let count=g.enemies.len().min(ENEMY_CAP);
    let mut order=[0usize;ENEMY_CAP+1];
    for (i,slot) in order[..=count].iter_mut().enumerate(){*slot=i;}
    let depth=|i:usize| if i==count{p.pos.y+12.}else{
        let e=&g.enemies[i];e.pos.y+e.kind.radius()*0.55
    };
    order[..=count].sort_unstable_by(|a,b|depth(*a).total_cmp(&depth(*b)).then(a.cmp(b)));
    let mut scenery=0;
    let player_feet=vec2(p.pos.x,p.pos.y+12.);
    for &i in &order[..=count]{
        world.arena_until(view,player_feet,&mut scenery,depth(i));
        if i==count{
            draw_ellipse(p.pos.x,p.pos.y+12.,16.,7.,0.,Color::from_rgba(5,9,13,130));
            if p.build.aura>0{world.aura(vec2(p.pos.x,p.pos.y+12.),time,false);}
            let _=art.draw_player(p);
            if p.build.aura>0{world.aura(vec2(p.pos.x,p.pos.y+12.),time,true);}
        }else{world.enemy(&g.enemies[i],time,view);}
    }
    world.arena_until(view,player_feet,&mut scenery,f32::INFINITY);
    for f in &g.effects{world.effect(f,g.player.character.spec().style,view);}
    world.combat(&g.combat,art,view);
    for e in &g.enemies{
        let r=e.kind.radius();
        if e.kind.boss(){bar(Rect::new(e.pos.x-r,e.pos.y-r-26.,r*2.,5.),e.hp/e.max_hp,RED);}
    }
    if p.hp<p.max_hp{bar(Rect::new(p.pos.x-16.,p.pos.y+19.,32.,4.),p.hp/p.max_hp,RUST);}
    set_default_camera();draw_hud(g,art,world);
    draw_circle(c.joy.x,c.joy.y,c.joy_r*1.55,Color::from_rgba(19,23,17,112));
    draw_circle_lines(c.joy.x,c.joy.y,c.joy_r*1.55,2.,Color::from_rgba(175,173,139,160));
    let m=input.movement.limit();let knob=c.joy+vec2(m.x,m.y)*c.joy_r;
    draw_circle(knob.x,knob.y,c.joy_r*0.60,Color::from_rgba(168,164,126,175));
    let dash=if p.dash_cd>0.{format!("{:.1}s",p.dash_cd)}else{"DASH".into()};
    let ult=if p.ultimate_charge>=99.99{"ULT".into()}else{format!("{:.0}%",p.ultimate_charge)};
    button(c.dash,c.dash_r,&dash,1.-p.dash_cd/DASH_CD,MUTED);
    button(c.ult,c.ult_r,&ult,p.ultimate_charge/100.,BRASS);
}
fn upgrade_rects()->[Rect;3]{
    let w=screen_width();let h=screen_height();let gap=w*0.018;let cw=(w*0.90-gap*2.)/3.;
    std::array::from_fn(|i|Rect::new(w*0.05+i as f32*(cw+gap),h*0.28,cw,h*0.48))
}
fn draw_upgrades(g:&Game,world:&WorldArt){
    let w=screen_width();let h=screen_height();let fs=(h*0.041).clamp(12.,30.);
    draw_rectangle(0.,0.,w,h,Color::from_rgba(11,14,10,207));
    center(&format!("LEVEL {} REACHED",g.player.level),Rect::new(w*0.1,h*0.085,w*0.8,h*0.095),fs*1.55,BRASS);
    center("CHOOSE ONE UPGRADE",Rect::new(w*0.1,h*0.18,w*0.8,h*0.06),fs*0.80,BONE);
    for (i,r) in upgrade_rects().iter().enumerate(){
        let u=g.offers[i];let rank=g.player.build.rank(u);let weapon=ui::is_weapon(u);let accent=if weapon{BRASS}else{XP};
        panel(*r,accent);
        let ir=Rect::new(r.x+r.w*0.07,r.y+r.h*0.07,r.h*0.23,r.h*0.23);ui::slot(ir,1,false);
        upgrade_icon(world,u,g.player.character,vec2(ir.x+ir.w/2.,ir.y+ir.h/2.),ir.w*0.84);
        let heading=if weapon{"WEAPON"}else if ui::PASSIVES.contains(&u){"PASSIVE"}else{"INSTANT BONUS"};
        let status=if weapon||ui::PASSIVES.contains(&u){if rank==0{"NEW".into()}else{format!("LV {} > {}",rank,rank+1)}}else{"APPLY NOW".into()};
        center(heading,Rect::new(ir.x+ir.w,r.y+r.h*0.08,r.w-ir.w-r.w*0.13,r.h*0.10),fs*0.65,accent);
        center(&status,Rect::new(ir.x+ir.w,r.y+r.h*0.19,r.w-ir.w-r.w*0.13,r.h*0.10),fs*0.72,BONE);
        let name=if u==Upgrade::Weapon{g.player.character.spec().weapon}else{u.name()};
        center(name,Rect::new(r.x+r.w*0.045,r.y+r.h*0.33,r.w*0.91,r.h*0.13),fs,BONE);
        let size=fs.min(r.w*0.067);let mut y=r.y+r.h*0.48;let mut line=String::new();
        for word in u.description().split_whitespace(){
            let candidate=if line.is_empty(){word.to_owned()}else{format!("{} {}",line,word)};
            if !line.is_empty()&&measure_text(&candidate,None,size as u16,1.).width>r.w*0.87{
                center(&line,Rect::new(r.x+r.w*0.05,y,r.w*0.90,size*1.25),size,MUTED);y+=size*1.25;line=word.to_owned();
            }else{line=candidate;}
        }
        if !line.is_empty(){center(&line,Rect::new(r.x+r.w*0.05,y,r.w*0.90,size*1.25),size,MUTED);}
        ui::action(Rect::new(r.x+r.w*0.08,r.y+r.h*0.81,r.w*0.84,r.h*0.13),&format!("TAKE / {}",i+1),accent);
    }
    center("EVOLVE: MAIN + AURA / METEOR + AREA / ORBIT + SPEED / CHAIN + POWER / DRONE + HASTE",Rect::new(w*0.04,h*0.80,w*0.92,h*0.06),fs*0.64,MUTED);
}
fn resume_rect()->Rect{Rect::new(screen_width()*0.36,screen_height()*0.57,screen_width()*0.28,screen_height()*0.11)}
fn draw_pause(){
    let w=screen_width();let h=screen_height();let fs=(h*0.04).clamp(12.,30.);
    draw_rectangle(0.,0.,w,h,Color::from_rgba(10,13,9,220));panel(Rect::new(w*0.26,h*0.32,w*0.48,h*0.42),BRASS);
    center("RUN PAUSED",Rect::new(w*0.28,h*0.35,w*0.44,h*0.105),fs*1.45,BONE);
    center("Adjust sound or touch controls above",Rect::new(w*0.28,h*0.47,w*0.44,h*0.07),fs*0.75,MUTED);ui::action(resume_rect(),"RESUME",BRASS);
}
fn end_return_rect()->Rect{Rect::new(screen_width()*0.33,screen_height()*0.77,screen_width()*0.34,screen_height()*0.10)}
fn draw_end(g:&Game,world:&WorldArt,reward:Option<Reward>,saved:bool){
    let w=screen_width();let h=screen_height();let fs=(h*0.041).clamp(14.,30.);
    let win=g.phase==Phase::Victory;let accent=if win{BRASS}else{RUST};
    draw_rectangle(0.,0.,w,h,Color::from_rgba(10,13,9,232));panel(Rect::new(w*0.15,h*0.105,w*0.70,h*0.82),accent);
    world.icon(if win{2}else{0},vec2(w*0.5,h*0.19),h*0.13);
    center(if win{"ABSURDIA SURVIVED"}else{"RUN ENDED"},Rect::new(w*0.19,h*0.27,w*0.62,h*0.11),fs*1.62,BONE);
    let stats=[("LEVEL",g.player.level.to_string()),("DEFEATED",g.kills.to_string()),("SURVIVED",format!("{:02}:{:02}",g.seconds()/60,g.seconds()%60))];
    for (i,(label,value)) in stats.iter().enumerate(){let x=w*(0.19+i as f32*0.21);
        center(label,Rect::new(x,h*0.40,w*0.20,h*0.05),fs*0.62,MUTED);center(value,Rect::new(x,h*0.45,w*0.20,h*0.085),fs*1.25,BONE);}
    if let Some(r)=reward{
        center(&format!("+{} MEME POINTS / +{} MASTERY XP / M{}",r.points,r.xp,r.mastery),Rect::new(w*0.17,h*0.56,w*0.66,h*0.07),fs*0.85,BRASS);
        center(if saved{"Progress saved"}else{"Session only - storage unavailable"},Rect::new(w*0.17,h*0.65,w*0.66,h*0.06),fs*0.66,if saved{XP}else{RUST});
    }
    ui::action(end_return_rect(),"RETURN TO ROSTER / R",accent);
}
fn numbered_choice()->Option<usize>{
    [KeyCode::Key1,KeyCode::Key2,KeyCode::Key3,KeyCode::Key4,KeyCode::Key5].iter().position(|k|is_key_pressed(*k))
}
#[macroquad::main(config)]
async fn main(){
    let art=CharacterArt::load();
    let world=WorldArt::load();
    let mut run:Option<Game>=None;let mut seed=0u64;let mut accumulator=0.;let mut joystick=None;
    let mut dash_pending=false;let mut ult_pending=false;
    let settings = settings_path::controls_path();
    let mut audio=GameAudio::load(settings.as_ref().map(|p|p.with_file_name("audio.v1"))).await;
    let mut notice: Option<(&str, f64, bool)> = None;
    let mut layout = match settings.as_deref().map(Layout::load_from) {
        Some(Ok(saved)) => saved,
        Some(Err(e)) if e.kind() != std::io::ErrorKind::NotFound => {
            notice = Some(("Invalid settings - using defaults", get_time()+5., false));
            Layout::default()
        }
        _ => Layout::default(),
    };
    let mut profile_path=settings.as_ref().map(|p|p.with_file_name("profile.v1"));
    let mut profile=match profile_path.as_deref().map(Profile::load_from){
        Some(Ok(p))=>p,
        Some(Err(e)) if e.kind()!=std::io::ErrorKind::NotFound=>{
            // Preserve an unreadable or invalid file instead of overwriting it.
            profile_path=None;notice=Some(("Profile unreadable - session only",get_time()+5.,false));
            Profile::default()
        }
        _=>Profile::default(),
    };
    let mut reward:Option<Reward>=None;let mut profile_saved=false;
    let mut editor:Option<Editor>=None;
    let mut archive=false;
    let mut paused=false;
    let mut archive_notice="Spend earned points on permanent starting bonuses.";
    loop{
        if archive{
            audio.music(false);
            let click=tap();
            if is_key_pressed(KeyCode::Escape)||is_key_pressed(KeyCode::F3)||click.is_some_and(|p|archive_back().contains(p)){
                archive=false;audio.select();next_frame().await;continue;
            }
            let pick=numbered_choice().filter(|&i|i<3).or_else(||click.and_then(|p|talent_cards().iter().position(|r|{
                let buy=Rect::new(r.x+r.w*0.1,r.y+r.h*0.68,r.w*0.8,r.h*0.22);buy.contains(p)
            })));
            if let Some(i)=pick{
                archive_notice=match profile.buy(Talent::ALL[i]){
                    Purchase::Bought=>{
                        audio.select();
                        if profile_path.as_deref().is_some_and(|p|profile.save_to(p).is_ok()){"Talent upgraded and saved."}else{"Talent upgraded for this session only."}
                    }
                    Purchase::Maxed=>"Talent already maxed.",
                    Purchase::Insufficient=>"Not enough Meme Points. Complete more runs.",
                };
            }
            draw_archive(&profile,&world,archive_notice);
            next_frame().await;continue;
        }
        if let Some(e)=editor.as_mut(){
            audio.music(false);
            if let Some(exit)=e.frame(){
                if let Exit::Save(new_layout)=exit{
                    layout=new_layout;
                    let saved=settings.as_deref().is_some_and(|path|layout.save_to(path).is_ok());
                    notice=Some((if saved {"Controls saved"} else {"Session only - storage unavailable"},get_time()+4.,saved));
                }
                editor=None;joystick=None;accumulator=0.;dash_pending=false;ult_pending=false;
            }
            next_frame().await;continue;
        }
        let click=tap();let number=numbered_choice();let c=Controls::screen(&layout);
        if run.as_ref().is_some_and(|g|g.phase==Phase::Playing){
            let p=ui::Hud::new(screen_width(),screen_height()).pause;
            if is_key_pressed(KeyCode::Escape)||is_key_pressed(KeyCode::P)||(!paused&&click.is_some_and(|v|p.contains(v))){
                paused=!paused;joystick=None;accumulator=0.;dash_pending=false;ult_pending=false;
                if !paused{next_frame().await;continue;}
            }
        }
        let can_edit=run.is_none()||paused;
        if can_edit {
            if let Some(saved)=click.and_then(|p|audio.tap(p)){
                notice=Some((if saved{"Audio saved"}else{"Audio session only"},get_time()+3.,saved));
                next_frame().await;continue;
            }
        }
        if can_edit&&(is_key_pressed(KeyCode::F2)||click.is_some_and(|p|control_editor::entry_rect().contains(p))){
            editor=Some(Editor::new(layout));joystick=None;accumulator=0.;dash_pending=false;ult_pending=false;
            next_frame().await;continue;
        }
        if paused{
            if let Some(g)=run.as_ref(){
                render(g,c,Input::default(),&art,&world);draw_pause();control_editor::draw_entry();audio.draw();audio.music(false);
                if click.is_some_and(|p|resume_rect().contains(p)){paused=false;audio.select();}
                next_frame().await;continue;
            }
            paused=false;
        }
        if run.is_none(){
            draw_select(&art,&world,&profile);control_editor::draw_entry();audio.draw();
            if is_key_pressed(KeyCode::F3)||click.is_some_and(|p|archive_entry().contains(p)){
                archive=true;archive_notice="Spend earned points on permanent starting bonuses.";audio.select();
                next_frame().await;continue;
            }
            let pick=number.or_else(||click.and_then(|p|character_rects().iter().position(|r|r.contains(p))));
            if let Some(i)=pick.filter(|i|*i<CHARACTERS.len()){
                audio.select();seed=seed.wrapping_add(1);
                let mut next=Game::new(seed,CHARACTERS[i]);profile.apply_starting_talents(&mut next);
                run=Some(next);reward=None;profile_saved=false;
                accumulator=0.;joystick=None;dash_pending=false;ult_pending=false;
            }
        }else{
            let mut back=false;
            if let Some(g)=run.as_mut(){
                match g.phase{
                    Phase::Playing=>{
                        let input=sample(c,&mut joystick);dash_pending|=input.dash;ult_pending|=input.ultimate;
                        accumulator=(accumulator+get_frame_time().clamp(0.,0.10)).min(0.10);
                        while accumulator>=STEP&&g.phase==Phase::Playing{
                            g.tick(Input{movement:input.movement,dash:dash_pending,ultimate:ult_pending});
                            audio.events(g.cues);
                            dash_pending=false;ult_pending=false;accumulator-=STEP;
                        }
                        if reward.is_none()&&matches!(g.phase,Phase::Victory|Phase::Defeat){
                            reward=profile.finish(g);
                            profile_saved=profile_path.as_deref().is_some_and(|path|profile.save_to(path).is_ok());
                        }
                        render(g,c,input,&art,&world);
                        
                        if g.phase==Phase::Upgrade{draw_upgrades(g,&world);accumulator=0.;joystick=None;}
                        else if matches!(g.phase,Phase::Victory|Phase::Defeat){draw_end(g,&world,reward,profile_saved);}
                    }
                    Phase::Upgrade=>{
                        render(g,c,Input::default(),&art,&world);draw_upgrades(g,&world);
                        let choice=number.or_else(||click.and_then(|p|upgrade_rects().iter().position(|r|r.contains(p))));
                        if let Some(i)=choice{if g.choose(i){audio.select();if g.phase==Phase::Upgrade{audio.events(g.cues);}}}accumulator=0.;joystick=None;dash_pending=false;ult_pending=false;
                    }
                    Phase::Defeat|Phase::Victory=>{
                        render(g,c,Input::default(),&art,&world);draw_end(g,&world,reward,profile_saved);
                        back=click.is_some_and(|p|end_return_rect().contains(p))||is_key_pressed(KeyCode::R);
                    }
                }
            }
            if back{audio.select();paused=false;run=None;accumulator=0.;joystick=None;dash_pending=false;ult_pending=false;}
        }
        audio.music(run.as_ref().is_some_and(|g|g.phase==Phase::Playing));
        if let Some((message,until,ok))=notice {
            if get_time()<until {
                let w=screen_width();let h=screen_height();
                let r=Rect::new(w*0.25,h*0.23,w*0.5,h*0.055);
                panel(r,if ok{GREEN}else{ORANGE});
                center(message,r,(h*0.027).clamp(10.,22.),WHITE);
            }else{notice=None;}
        }
        next_frame().await;
    }
}
