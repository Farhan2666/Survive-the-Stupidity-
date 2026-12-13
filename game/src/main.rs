//! Diagnostic client only: no replacement or alteration of the archived production art.
use macroquad::prelude::*;
use survive_the_stupidity::{Game, Input, Kind, Item, V, STEP, WIDTH, HEIGHT, WALLS, ATTACK_RANGE, SKILL_RANGE};
fn config()->Conf {Conf{window_title:"Survive the Stupidity | Foundation".to_string(),
    window_width:1280,window_height:720,high_dpi:false,..Default::default()}}

#[derive(Clone,Copy)]
struct Layout {joy:Vec2,attack:Vec2,skill:Vec2,heal:Vec2,run:Vec2,r:f32}
impl Layout{
    fn screen()->Self{
        let w=screen_width();let h=screen_height();let r=(w.min(h)*0.064).clamp(17.,54.);
        Self{joy:vec2(r*2.25,h-r*2.15),attack:vec2(w-r*1.25,h-r*2.0),
            skill:vec2(w-r*3.4,h-r*1.25),heal:vec2(w-r*3.4,h-r*3.35),
            run:vec2(w-r*1.25,h-r*4.15),r}
    }
}
fn key(a:KeyCode,b:KeyCode)->bool{is_key_down(a)||is_key_down(b)}
fn active(t:&Touch)->bool{matches!(t.phase,TouchPhase::Started|TouchPhase::Moved|TouchPhase::Stationary)}
fn sample(l:Layout,joystick:&mut Option<u64>)->Input{
    let mut input=Input{
        movement:V::new((key(KeyCode::D,KeyCode::Right) as i32-key(KeyCode::A,KeyCode::Left) as i32) as f32,
            (key(KeyCode::S,KeyCode::Down) as i32-key(KeyCode::W,KeyCode::Up) as i32) as f32),
        sprint:key(KeyCode::LeftShift,KeyCode::RightShift),attack:is_key_down(KeyCode::Space),
        skill:is_key_down(KeyCode::Q),heal:is_key_down(KeyCode::E)
    };
    let ts=touches();
    if joystick.is_some_and(|id|!ts.iter().any(|t|t.id==id&&active(t))){*joystick=None;}
    if joystick.is_none(){
        *joystick=ts.iter().find(|t|active(t)&&t.position.distance(l.joy)<=l.r*1.8).map(|t|t.id);
    }
    for t in ts.iter().filter(|t|active(t)){
        if Some(t.id)==*joystick{
            let d=(t.position-l.joy)/(l.r*1.35);
            input.movement=V::new(d.x,d.y).limit();
        }else{
            input.attack|=t.position.distance(l.attack)<=l.r*1.15;
            input.skill|=t.position.distance(l.skill)<=l.r*1.15;
            input.heal|=t.position.distance(l.heal)<=l.r*1.15;
            input.sprint|=t.position.distance(l.run)<=l.r*1.15;
        }
    }
    input
}
fn bar(x:f32,y:f32,w:f32,h:f32,value:f32,color:Color){
    draw_rectangle(x,y,w,h,Color::from_rgba(12,17,23,230));
    draw_rectangle(x,y,w*value.clamp(0.,1.),h,color);
    draw_rectangle_lines(x,y,w,h,1.,Color::from_rgba(235,240,245,130));
}
fn button(p:Vec2,r:f32,label:&str,pressed:bool){
    draw_circle(p.x,p.y,r,if pressed {Color::from_rgba(111,175,182,210)}else{Color::from_rgba(25,33,43,180)});
    draw_circle_lines(p.x,p.y,r,2.,Color::from_rgba(220,228,233,190));
    let size=r*0.44; let m=measure_text(label,None,size as u16,1.);
    draw_text(label,p.x-m.width/2.,p.y+m.height/2.,size,WHITE);
}
fn render(g:&Game,l:Layout,input:Input){
    let w=screen_width();let h=screen_height();
    let scale=(w/960.).min(h/540.).max(0.2);
    let view=vec2(w/scale,h/scale);
    let center=vec2(g.player.pos.x,g.player.pos.y);
    let top=center-view/2.;
    set_camera(&Camera2D::from_display_rect(Rect::new(top.x,top.y,view.x,view.y)));
    clear_background(Color::from_rgba(19,28,29,255));
    draw_rectangle(0.,0.,WIDTH,HEIGHT,Color::from_rgba(48,68,53,255));
    let x0=(top.x.max(0.)/48.).floor() as i32;
    let x1=((top.x+view.x).min(WIDTH)/48.).ceil() as i32;
    let y0=(top.y.max(0.)/48.).floor() as i32;
    let y1=((top.y+view.y).min(HEIGHT)/48.).ceil() as i32;
    for x in x0..=x1{draw_line(x as f32*48.,0.,x as f32*48.,HEIGHT,0.7,Color::from_rgba(70,90,70,140));}
    for y in y0..=y1{draw_line(0.,y as f32*48.,WIDTH,y as f32*48.,0.7,Color::from_rgba(70,90,70,140));}
    for wall in WALLS {
        draw_rectangle(wall.x,wall.y,wall.w,wall.h,Color::from_rgba(65,61,56,255));
        draw_rectangle_lines(wall.x,wall.y,wall.w,wall.h,3.,Color::from_rgba(111,102,87,255));
    }
    draw_rectangle_lines(0.,0.,WIDTH,HEIGHT,4.,GRAY);
    for d in &g.loot{
        let c=match d.item{Item::Medkit=>GREEN,Item::Scrap=>GOLD};
        draw_rectangle(d.pos.x-7.,d.pos.y-7.,14.,14.,c);
        if d.item==Item::Medkit{
            draw_rectangle(d.pos.x-2.,d.pos.y-5.,4.,10.,WHITE);
            draw_rectangle(d.pos.x-5.,d.pos.y-2.,10.,4.,WHITE);
        }
    }
    for e in &g.enemies{
        let r=e.kind.radius();
        let c=match e.kind{Kind::Grunt=>MAROON,Kind::Runner=>ORANGE,Kind::Tank=>PURPLE,Kind::Boss=>RED};
        draw_ellipse(e.pos.x,e.pos.y+r*0.65,r,r*0.38,0.,Color::from_rgba(10,10,10,100));
        draw_rectangle(e.pos.x-r,e.pos.y-r,r*2.,r*2.,c);
        bar(e.pos.x-r,e.pos.y-r-8.,r*2.,4.,e.hp/e.max_hp,RED);
        if e.kind==Kind::Boss{draw_text("BOSS",e.pos.x-21.,e.pos.y-r-12.,18.,YELLOW);}
    }
    let p=&g.player;
    let bob=if p.moving {(p.animation_clock*24.).sin().abs()*3.}else{0.};
    draw_ellipse(p.pos.x,p.pos.y+10.,16.,7.,0.,Color::from_rgba(10,10,10,120));
    if p.attack_flash>0.{
        let d=p.facing.vector();draw_line(p.pos.x,p.pos.y,p.pos.x+d.x*ATTACK_RANGE,p.pos.y+d.y*ATTACK_RANGE,7.,GOLD);
    }
    if p.skill_flash>0.{draw_circle_lines(p.pos.x,p.pos.y,SKILL_RANGE,5.,SKYBLUE);}
    draw_rectangle(p.pos.x-12.,p.pos.y-20.-bob,24.,31.,if p.hurt_cd>0. {PINK}else{SKYBLUE});
    let d=p.facing.vector();draw_circle(p.pos.x+d.x*10.,p.pos.y-6.-bob+d.y*10.,4.,WHITE);
    set_default_camera();
    let fs=(h*0.037).clamp(14.,30.);
    let pad=fs*0.55;let bw=(w*0.25).clamp(110.,330.);
    draw_rectangle(pad*0.5,pad*0.45,bw+pad,fs*5.5,Color::from_rgba(10,15,20,180));
    draw_text(&format!("HP {:.0}/{:.0}",p.hp,p.max_hp),pad,pad+fs,fs,WHITE);
    bar(pad,pad+fs*1.2,bw,fs*0.35,p.hp/p.max_hp,RED);
    draw_text(&format!("Stamina {:.0}",p.stamina),pad,pad+fs*2.4,fs,WHITE);
    bar(pad,pad+fs*2.6,bw,fs*0.35,p.stamina/100.,GREEN);
    draw_text(&format!("Lv {}   XP {}/{}",p.level,p.xp,p.xp_goal()),pad,pad+fs*3.9,fs,WHITE);
    bar(pad,pad+fs*4.1,bw,fs*0.3,p.xp as f32/p.xp_goal() as f32,SKYBLUE);
    let msg=format!("Wave {} | Kills {} | {:02}:{:02}",g.wave,g.kills,(g.elapsed as u32)/60,(g.elapsed as u32)%60);
    draw_text(&msg,w-measure_text(&msg,None,fs as u16,1.).width-pad,pad+fs,fs,WHITE);
    let inv=format!("Medkit {} | Scrap {}",p.medkits,p.scrap);
    draw_text(&inv,w-measure_text(&inv,None,fs as u16,1.).width-pad,pad+fs*2.3,fs,LIGHTGRAY);
    if g.wave_delay>0.{let text=format!("Wave {} starts in {:.1}s",g.wave,g.wave_delay);
        draw_text(&text,w/2.-measure_text(&text,None,fs as u16,1.).width/2.,h*0.18,fs,GOLD);}
    draw_circle(l.joy.x,l.joy.y,l.r*1.6,Color::from_rgba(20,29,38,140));
    draw_circle_lines(l.joy.x,l.joy.y,l.r*1.6,2.,LIGHTGRAY);
    let knob=l.joy+vec2(input.movement.x,input.movement.y).clamp_length_max(1.)*l.r;
    draw_circle(knob.x,knob.y,l.r*0.63,Color::from_rgba(195,215,220,190));
    button(l.attack,l.r,"ATK",input.attack);
    button(l.skill,l.r,if p.skill_cd>0.{"CD"}else{"SKILL"},input.skill);
    button(l.heal,l.r,"HEAL",input.heal);button(l.run,l.r,"RUN",input.sprint);
    let hint="WASD / arrows | Space attack | Q skill | E heal | Shift run";
    draw_text(hint,pad,h-pad,fs*0.64,LIGHTGRAY);
    if g.dead{
        draw_rectangle(0.,0.,w,h,Color::from_rgba(10,12,17,218));
        let title="RUN ENDED";let size=fs*2.;
        draw_text(title,w/2.-measure_text(title,None,size as u16,1.).width/2.,h*0.39,size,WHITE);
        let score=format!("Wave {}  |  Kills {}  |  Level {}",g.wave,g.kills,p.level);
        draw_text(&score,w/2.-measure_text(&score,None,fs as u16,1.).width/2.,h*0.50,fs,GOLD);
        let retry="Press R or tap to retry";
        draw_text(retry,w/2.-measure_text(retry,None,fs as u16,1.).width/2.,h*0.65,fs,LIGHTGRAY);
    }
}
#[macroquad::main(config)]
async fn main(){
    let mut seed=1u64;
    let mut g=Game::new(seed);
    let mut accumulator=0.;
    let mut joystick=None;
    loop{
        let l=Layout::screen();
        let input=sample(l,&mut joystick);
        if g.dead&&(is_key_pressed(KeyCode::R)||touches().iter().any(|t|t.phase==TouchPhase::Started)){
            seed=seed.wrapping_add(1);g=Game::new(seed);accumulator=0.;joystick=None;
        }
        accumulator=(accumulator+get_frame_time().min(0.10)).min(0.10);
        while accumulator>=STEP {g.tick(input);accumulator-=STEP;}
        render(&g,l,input);
        next_frame().await;
    }
}
