//! Native roguelite client with original world sprites and event-driven audio.
use macroquad::prelude::*;
mod control_editor;
mod settings_path;
mod character_art;
mod world_art;
mod game_audio;
use world_art::WorldArt;
use game_audio::GameAudio;
use character_art::CharacterArt;
use control_editor::{Controls,Editor,Exit};
use survive_the_stupidity::control_layout::Layout;
use survive_the_stupidity::profile::{Profile,Reward};
use survive_the_stupidity::view_camera::world_view;
use survive_the_stupidity::{Game,Input,V,Character,Style,Kind,Phase,CHARACTERS,STEP,RUN_SECONDS,ENEMY_CAP,DASH_CD};
fn config()->Conf{Conf{window_title:"Survive the Stupidity | Roguelite Core".to_owned(),window_width:1280,window_height:720,high_dpi:false,..Default::default()}}
fn color(c:Character)->Color{match c{Character::PakGemoy=>SKYBLUE,Character::PakLurus=>GREEN,Character::MasPisang=>GOLD,Character::BangMigas=>PURPLE,Character::SiTraktor=>ORANGE}}
fn center(s:&str,r:Rect,size:f32,col:Color){let size=size.max(9.);let m=measure_text(s,None,size as u16,1.);draw_text(s,r.x+(r.w-m.width)*0.5,r.y+(r.h+m.height)*0.5,size,col);}
fn bar(r:Rect,value:f32,col:Color){draw_rectangle(r.x,r.y,r.w,r.h,Color::from_rgba(15,20,31,230));draw_rectangle(r.x,r.y,r.w*value.clamp(0.,1.),r.h,col);draw_rectangle_lines(r.x,r.y,r.w,r.h,1.,LIGHTGRAY);}
fn panel(r:Rect,c:Color){draw_rectangle(r.x,r.y,r.w,r.h,Color::from_rgba(24,31,45,250));draw_rectangle_lines(r.x,r.y,r.w,r.h,2.,c);}
fn tap()->Option<Vec2>{
    if let Some(t)=touches().iter().find(|t|t.phase==TouchPhase::Started){return Some(t.position);}
    if is_mouse_button_pressed(MouseButton::Left){let(x,y)=mouse_position();return Some(vec2(x,y));}None
}
fn character_rects()->[Rect;5]{
    let w=screen_width();let h=screen_height();let gap=w*0.014;let cw=(w*0.9-gap*4.)/5.;
    std::array::from_fn(|i|Rect::new(w*0.05+i as f32*(cw+gap),h*0.29,cw,h*0.46))
}
fn draw_select(art:&CharacterArt,world:&WorldArt,profile:&Profile){
    let w=screen_width();let h=screen_height();let fs=(h*0.040).clamp(12.,29.);
    clear_background(Color::from_rgba(15,20,32,255));
    center("SURVIVE THE STUPIDITY",Rect::new(0.,h*0.045,w,h*0.13),fs*1.65,GOLD);
    center("Republic Absurdia | 20-minute survival",Rect::new(0.,h*0.17,w,h*0.08),fs,LIGHTGRAY);
    for (i,r) in character_rects().iter().enumerate(){
        let c=CHARACTERS[i];let s=c.spec();panel(*r,color(c));
        let cx=r.x+r.w/2.;art.portrait(c,vec2(cx,r.y+r.h*0.23),(r.h*0.40).min(r.w*0.78));
        center(s.name,Rect::new(r.x,r.y+r.h*0.44,r.w,r.h*0.18),fs.min(r.w*0.12),WHITE);
        world.weapon(c,vec2(cx,r.y+r.h*0.68),(r.h*0.13).min(r.w*0.25));
        center(s.weapon,Rect::new(r.x,r.y+r.h*0.76,r.w,r.h*0.10),fs*0.7,GOLD);
        center(&format!("{} HP | M{}",s.hp as u32,profile.record(c).mastery()),Rect::new(r.x,r.y+r.h*0.87,r.w,r.h*0.10),fs*0.65,LIGHTGRAY);
    }
    center("Move to survive. Weapons attack automatically. Dash and ultimate are manual.",Rect::new(0.,h*0.81,w,h*0.08),fs*0.83,LIGHTGRAY);
    center(&format!("Meme Points {}  |  Wins {} / {}  |  Total kills {}",profile.meme_points,profile.wins,profile.runs,profile.total_kills),Rect::new(0.,h*0.90,w,h*0.06),fs*0.75,GOLD);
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
    draw_circle(p.x,p.y,r,Color::from_rgba(15,25,39,220));
    draw_circle_lines(p.x,p.y,r,2.,Color::from_rgba(82,101,116,230));
    draw_circle_lines(p.x,p.y,r*0.82,1.,Color::from_rgba(82,101,116,160));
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
            let a=vec2(e.aim.x,e.aim.y);
            draw_circle(a.x,a.y,e.kind.attack_radius(),Color::from_rgba(235,67,55,45));
            draw_circle_lines(a.x,a.y,e.kind.attack_radius(),3.,RED);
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
    for &i in &order[..=count]{
        if i==count{
            draw_ellipse(p.pos.x,p.pos.y+12.,16.,7.,0.,Color::from_rgba(5,9,13,130));
            let _=art.draw_player(p);
        }else{world.enemy(&g.enemies[i],time,view);}
    }
    for f in &g.effects{world.effect(f,g.player.character.spec().style,view);}
    for e in &g.enemies{
        let r=e.kind.radius();
        if e.kind.boss(){bar(Rect::new(e.pos.x-r,e.pos.y-r-26.,r*2.,5.),e.hp/e.max_hp,RED);}
    }
    set_default_camera();
    let fs=(h*0.037).clamp(12.,30.);let pad=fs*0.6;let bw=(w*0.24).max(80.);
    art.portrait(p.character,vec2(pad+fs*0.7,pad+fs*0.9),fs*1.4);
    draw_text(&format!("{} | HP {:.0}/{:.0}",p.character.spec().name,p.hp,p.max_hp),pad+fs*1.5,pad+fs,fs*0.68,WHITE);
    bar(Rect::new(pad,pad+fs*1.25,bw,fs*0.35),p.hp/p.max_hp,RED);
    draw_text(&format!("Lv {}  XP {}/{}",p.level,p.xp,p.xp_goal()),pad,pad+fs*2.65,fs*0.85,WHITE);
    bar(Rect::new(pad,pad+fs*2.9,bw,fs*0.35),p.xp as f32/p.xp_goal()as f32,GREEN);
    let remaining=RUN_SECONDS.saturating_sub(g.seconds());let timer=format!("{:02}:{:02} | Kills {}",remaining/60,remaining%60,g.kills);
    center(&timer,Rect::new(w*0.33,pad,w*0.34,fs*1.1),fs*1.15,WHITE);
    if remaining==0&&!g.final_defeated{world.icon(0,vec2(w*0.28,pad+fs*1.8),fs);center("DEFEAT FINAL BOSS",Rect::new(w*0.30,pad+fs*1.3,w*0.4,fs),fs,GOLD);}
    let mx=w-bw-pad;
    draw_text("STUPIDITY METER",mx,pad+fs,fs*0.76,GOLD);
    bar(Rect::new(mx,pad+fs*1.25,bw,fs*0.35),g.stupidity/100.,ORANGE);
    if let Some(e)=g.event{draw_text(&format!("{} {:.0}s",e.name(),g.event_left),mx,pad+fs*2.65,fs*0.75,GOLD);}
    let spec=p.character.spec();
    let weapon=format!("{} Lv {}{} | Aura {}",spec.weapon,p.build.weapon,if p.build.evolved{" EVO"}else{""},p.build.aura);
    world.weapon(p.character,vec2(w*0.28,h-fs*1.1),fs*1.65);
    center(&weapon,Rect::new(w*0.30,h-fs*1.6,w*0.40,fs),fs*0.78,LIGHTGRAY);
    draw_circle(c.joy.x,c.joy.y,c.joy_r*1.55,Color::from_rgba(15,23,35,150));draw_circle_lines(c.joy.x,c.joy.y,c.joy_r*1.55,2.,LIGHTGRAY);
    let m=input.movement.limit();let knob=c.joy+vec2(m.x,m.y)*c.joy_r;
    draw_circle(knob.x,knob.y,c.joy_r*0.60,Color::from_rgba(190,214,226,220));
    let dash=if p.dash_cd>0.{format!("{:.1}s",p.dash_cd)}else{"DASH".into()};
    let ult=if p.ultimate_charge>=99.99{"ULT".into()}else{format!("{:.0}%",p.ultimate_charge)};
    button(c.dash,c.dash_r,&dash,1.-p.dash_cd/DASH_CD,SKYBLUE);
    button(c.ult,c.ult_r,&ult,p.ultimate_charge/100.,GOLD);
}
fn upgrade_rects()->[Rect;3]{
    let w=screen_width();let h=screen_height();let gap=w*0.025;let cw=(w*0.84-gap*2.)/3.;
    std::array::from_fn(|i|Rect::new(w*0.08+i as f32*(cw+gap),h*0.32,cw,h*0.39))
}
fn draw_upgrades(g:&Game,world:&WorldArt){
    let w=screen_width();let h=screen_height();let fs=(h*0.041).clamp(12.,30.);
    draw_rectangle(0.,0.,w,h,Color::from_rgba(7,11,19,228));
    center("LEVEL UP!",Rect::new(0.,h*0.11,w,h*0.13),fs*1.65,GOLD);
    center("Choose one upgrade - combat is paused",Rect::new(0.,h*0.22,w,h*0.07),fs,WHITE);
    for (i,r) in upgrade_rects().iter().enumerate(){
        let u=g.offers[i];panel(*r,SKYBLUE);
        world.icon(1,vec2(r.x+r.w*0.5,r.y+r.h*0.09),r.h*0.16);
        center(u.name(),Rect::new(r.x,r.y+r.h*0.10,r.w,r.h*0.23),fs.min(r.w*0.13),WHITE);
        let desc=u.description();let mut y=r.y+r.h*0.42;let mut line=String::new();
        let size=fs.min(r.w*0.072);
        for word in desc.split_whitespace(){
            let candidate=if line.is_empty(){word.to_owned()}else{format!("{} {}",line,word)};
            if !line.is_empty()&&measure_text(&candidate,None,size as u16,1.).width>r.w*0.90{
                center(&line,Rect::new(r.x,y,r.w,size*1.3),size,LIGHTGRAY);y+=size*1.3;line=word.to_owned();
            }else{line=candidate;}
        }
        if !line.is_empty(){center(&line,Rect::new(r.x,y,r.w,size*1.3),size,LIGHTGRAY);}
        center(&format!("Choose {}",i+1),Rect::new(r.x,r.y+r.h*0.81,r.w,r.h*0.12),fs*0.75,GOLD);
    }
    center("Weapon rank 5 + Aura rank 3 = evolution",Rect::new(0.,h*0.76,w,h*0.08),fs*0.8,LIGHTGRAY);
}
fn draw_end(g:&Game,world:&WorldArt,reward:Option<Reward>,saved:bool){
    let w=screen_width();let h=screen_height();let fs=(h*0.041).clamp(14.,30.);
    draw_rectangle(0.,0.,w,h,Color::from_rgba(6,9,17,230));
    world.icon(if g.phase==Phase::Victory{2}else{0},vec2(w*0.5,h*0.14),h*0.14);
    center(if g.phase==Phase::Victory{"ABSURDIA SURVIVED"}else{"RUN ENDED"},Rect::new(0.,h*0.22,w,h*0.15),fs*1.7,GOLD);
    center(&format!("Level {} | Kills {} | Survived {:02}:{:02}",g.player.level,g.kills,g.seconds()/60,g.seconds()%60),Rect::new(0.,h*0.42,w,h*0.10),fs,WHITE);
    if let Some(r)=reward{
        center(&format!("+{} Meme Points | +{} Mastery XP | Mastery {}",r.points,r.xp,r.mastery),
            Rect::new(0.,h*0.54,w,h*0.08),fs*0.95,GOLD);
        center(if saved{"Progress saved"}else{"Progress is session-only: storage unavailable"},
            Rect::new(0.,h*0.64,w,h*0.06),fs*0.72,if saved{GREEN}else{ORANGE});
    }
    center("Tap or press R to return to character selection",Rect::new(0.,h*0.76,w,h*0.10),fs*0.9,LIGHTGRAY);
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
    loop{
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
        let can_edit=run.as_ref().map_or(true,|g|g.phase==Phase::Playing);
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
        if run.is_none(){
            draw_select(&art,&world,&profile);control_editor::draw_entry();audio.draw();
            let pick=number.or_else(||click.and_then(|p|character_rects().iter().position(|r|r.contains(p))));
            if let Some(i)=pick.filter(|i|*i<CHARACTERS.len()){
                audio.select();seed=seed.wrapping_add(1);run=Some(Game::new(seed,CHARACTERS[i]));reward=None;profile_saved=false;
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
                        if g.phase==Phase::Playing{control_editor::draw_entry();audio.draw();}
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
                        back=click.is_some()||is_key_pressed(KeyCode::R);
                    }
                }
            }
            if back{audio.select();run=None;accumulator=0.;joystick=None;dash_pending=false;ult_pending=false;}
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
