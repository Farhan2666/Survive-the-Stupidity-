//! Diagnostic client only: no replacement or alteration of the archived production art.
use macroquad::prelude::*;
use survive_the_stupidity::{Game, Input, Kind, Item, V, STEP, WIDTH, HEIGHT, WALLS, ATTACK_RANGE, SKILL_RANGE, Action, MAX_TALENT};
fn config()->Conf {Conf{window_title:"Survive the Stupidity | Inventory and Progression".to_string(),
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
        let c=item_color(d.item);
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
    let inv=format!("Medkit {} | Scrap {}",p.bag.count(Item::Medkit),p.bag.count(Item::Scrap));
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
    let bag=bag_button();
    draw_rectangle(bag.x,bag.y,bag.w,bag.h,Color::from_rgba(20,29,38,210));
    draw_rectangle_lines(bag.x,bag.y,bag.w,bag.h,1.5,SKYBLUE);
    let label=if p.talents.points>0 {format!("BAG +{}",p.talents.points)}else{"BAG".to_string()};
    centered(&label,bag,fs*0.8,WHITE);
    let hint="WASD / arrows | Space attack | Q skill | E heal | Shift run | I bag";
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
fn item_color(item:Item)->Color{
    match item{Item::Medkit=>GREEN,Item::Scrap=>GOLD,Item::EnergyDrink=>SKYBLUE}
}
fn centered(s:&str,r:Rect,size:f32,color:Color){
    let size=size.max(9.);
    let m=measure_text(s,None,size as u16,1.);
    draw_text(s,r.x+(r.w-m.width)/2.,r.y+(r.h+m.height)/2.,size,color);
}
fn bag_button()->Rect{
    let w=screen_width();let h=screen_height();
    let r=(w.min(h)*0.064).clamp(17.,54.);
    Rect::new(w*0.5-r*1.0,r*0.30,r*2.,r*0.9)
}
fn tap()->Option<Vec2>{
    if let Some(t)=touches().iter().find(|t|t.phase==TouchPhase::Started){return Some(t.position);}
    if is_mouse_button_pressed(MouseButton::Left){let (x,y)=mouse_position();return Some(vec2(x,y));}
    None
}
struct BagLayout{panel:Rect,close:Rect,slots:[Rect;12],actions:[Rect;5],fs:f32}
impl BagLayout{
    fn screen()->Self{
        let w=screen_width();let h=screen_height();let panel=Rect::new(w*0.04,h*0.055,w*0.92,h*0.89);
        let fs=(h*0.034).clamp(10.,25.);let gap=(h*0.012).max(3.);
        let inner=panel.x+gap*2.;let top=panel.y+fs*3.;
        let left=panel.w*0.54-gap*3.;
        let sw=(left-gap*3.)/4.;let sh=(panel.h-fs*7.-gap*4.)/3.;
        let slots=std::array::from_fn(|i|Rect::new(inner+(i%4) as f32*(sw+gap),top+(i/4) as f32*(sh+gap),sw,sh));
        let ax=panel.x+panel.w*0.54+gap;let aw=panel.x+panel.w-gap*2.-ax;
        let ah=(panel.h-fs*7.-gap*5.)/5.;
        let actions=std::array::from_fn(|i|Rect::new(ax,top+i as f32*(ah+gap),aw,ah));
        let close=Rect::new(panel.x+panel.w-fs*4.0,panel.y+gap,fs*3.5,fs*1.6);
        Self{panel,close,slots,actions,fs}
    }
    fn action(&self,g:&Game,point:Vec2)->Option<Action>{
        for (i,rect) in self.slots.iter().enumerate(){
            if rect.contains(point){
                return match g.player.bag.slots()[i].map(|s|s.item){
                    Some(Item::Medkit)=>Some(Action::UseMedkit),Some(Item::EnergyDrink)=>Some(Action::UseEnergy),_=>None};
            }
        }
        let list=[Action::UpgradeWeapon,Action::UpgradeArmor,Action::Power,Action::Vitality,Action::Agility];
        self.actions.iter().position(|r|r.contains(point)).map(|i|list[i])
    }
}
fn render_bag(g:&Game,l:&BagLayout,notice:&str){
    let w=screen_width();let h=screen_height();let p=&g.player;let fs=l.fs;
    draw_rectangle(0.,0.,w,h,Color::from_rgba(8,11,16,215));
    draw_rectangle(l.panel.x,l.panel.y,l.panel.w,l.panel.h,Color::from_rgba(27,36,45,255));
    draw_rectangle_lines(l.panel.x,l.panel.y,l.panel.w,l.panel.h,2.,GRAY);
    draw_text("INVENTORY / UPGRADES",l.panel.x+fs*0.7,l.panel.y+fs*1.5,fs*1.35,WHITE);
    draw_text(&format!("Scrap {}  |  Talent points {}",p.bag.count(Item::Scrap),p.talents.points),
        l.panel.x+fs*0.7,l.panel.y+fs*2.65,fs,GOLD);
    draw_rectangle(l.close.x,l.close.y,l.close.w,l.close.h,DARKGRAY);
    centered("CLOSE",l.close,fs*0.8,WHITE);
    for (i,r) in l.slots.iter().enumerate(){
        draw_rectangle(r.x,r.y,r.w,r.h,Color::from_rgba(13,20,29,255));
        draw_rectangle_lines(r.x,r.y,r.w,r.h,1.,GRAY);
        if let Some(s)=p.bag.slots()[i]{
            let color=item_color(s.item);let size=(r.w*0.24).min(r.h*0.28);
            draw_rectangle(r.x+(r.w-size)/2.,r.y+r.h*0.10,size,size,color);
            let name=match s.item{Item::EnergyDrink=>"Energy",_=>s.item.name()};
            centered(name,Rect::new(r.x,r.y+r.h*0.40,r.w,r.h*0.26),fs.min(r.w*0.17),WHITE);
            centered(&format!("x{}",s.count),Rect::new(r.x,r.y+r.h*0.68,r.w,r.h*0.27),fs*0.9,color);
        }else{centered("-",*r,fs,GRAY);}
    }
    let cost=|value:Option<u16>|value.map(|n|format!("{n} scrap")).unwrap_or_else(||"MAX".into());
    let talent=|rank:u8|if rank>=MAX_TALENT {"MAX".into()}else{"1 point".to_string()};
    let labels=[
        format!("Weapon Lv {}  |  {}",p.gear.weapon,cost(p.gear.weapon_cost())),
        format!("Armor Lv {}  |  {}",p.gear.armor,cost(p.gear.armor_cost())),
        format!("Power {}  |  {}",p.talents.power,talent(p.talents.power)),
        format!("Vitality {}  |  {}",p.talents.vitality,talent(p.talents.vitality)),
        format!("Agility {}  |  {}",p.talents.agility,talent(p.talents.agility)),
    ];
    for (r,label) in l.actions.iter().zip(labels.iter()){
        draw_rectangle(r.x,r.y,r.w,r.h,Color::from_rgba(42,64,76,255));
        draw_rectangle_lines(r.x,r.y,r.w,r.h,1.,SKYBLUE);
        centered(label,*r,fs.min(r.w*0.055),WHITE);
    }
    draw_text(&format!("DMG {:.0} | Armor {:.0}% | HP {:.0}/{:.0}",p.attack_damage(),(1.-p.gear.damage_multiplier())*100.,p.hp,p.max_hp),
        l.panel.x+fs*0.7,l.panel.y+l.panel.h-fs*2.75,fs,WHITE);
    draw_text("Tap medkit / energy to use. Upgrades use scrap or talent points.",l.panel.x+fs*0.7,l.panel.y+l.panel.h-fs*1.65,fs*0.8,LIGHTGRAY);
    draw_text(notice,l.panel.x+fs*0.7,l.panel.y+l.panel.h-fs*0.55,fs*0.85,GOLD);
}
#[macroquad::main(config)]
async fn main(){
    let mut seed=1u64;
    let mut g=Game::new(seed);
    let mut accumulator=0.;
    let mut joystick=None;
    let mut inventory_open=false;
    let mut notice=String::new();
    loop{
        let l=Layout::screen();
        let click=tap();let toggle=is_key_pressed(KeyCode::I);
        let mut menu_changed=false;
        if g.dead&&(is_key_pressed(KeyCode::R)||click.is_some()){
            seed=seed.wrapping_add(1);g=Game::new(seed);accumulator=0.;joystick=None;
            inventory_open=false;notice.clear();menu_changed=true;
        }else if !g.dead{
            if inventory_open{
                let panel=BagLayout::screen();
                if toggle||is_key_pressed(KeyCode::Escape)||click.is_some_and(|p|panel.close.contains(p)){
                    inventory_open=false;menu_changed=true;
                }else if let Some(action)=click.and_then(|p|panel.action(&g,p)){
                    notice=match g.apply_action(action){Ok(())=>"Applied".into(),Err(e)=>e.message().into()};
                }
            }else if toggle||click.is_some_and(|p|bag_button().contains(p)){
                inventory_open=true;notice.clear();menu_changed=true;
            }
        }
        if menu_changed {accumulator=0.;joystick=None;}
        if inventory_open{
            accumulator=0.;
            render(&g,l,Input::default());render_bag(&g,&BagLayout::screen(),&notice);
        }else{
            let input=if menu_changed{Input::default()}else{sample(l,&mut joystick)};
            accumulator=(accumulator+get_frame_time().min(0.10)).min(0.10);
            while accumulator>=STEP {g.tick(input);accumulator-=STEP;}
            render(&g,l,input);
        }
        next_frame().await;
    }
}
