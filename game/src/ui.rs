//! Survival arcade UI; does not mutate game state.
use macroquad::prelude::*;
use survive_the_stupidity::Upgrade;
pub const INK:Color=Color{r:0.075,g:0.082,b:0.067,a:0.96};
pub const PLATE:Color=Color{r:0.16,g:0.18,b:0.145,a:1.};
pub const BONE:Color=Color{r:0.91,g:0.88,b:0.77,a:1.};
pub const MUTED:Color=Color{r:0.67,g:0.68,b:0.60,a:1.};
pub const BRASS:Color=Color{r:0.79,g:0.66,b:0.39,a:1.};
pub const RUST:Color=Color{r:0.72,g:0.27,b:0.19,a:1.};
pub const XP_BLUE:Color=Color{r:0.25,g:0.65,b:0.98,a:1.};
pub const XP:Color=Color{r:0.45,g:0.69,b:0.35,a:1.};
pub fn center(s:&str,r:Rect,size:f32,col:Color){
    if r.w<=2.||r.h<=2.||s.is_empty(){return;}
    let max=size.min(r.h*0.90).max(1.);
    let m=measure_text(s,None,max as u16,1.);
    let fs=(max*(r.w*0.94/m.width.max(1.)).min(1.)).max(1.);
    let m=measure_text(s,None,fs as u16,1.);
    let x=(r.x+(r.w-m.width)*0.5).round();let y=(r.y+(r.h+m.height)*0.5).round();
    draw_text(s,x+1.,y+1.,fs,BLACK);draw_text(s,x,y,fs,col);
}
pub fn bar(r:Rect,value:f32,col:Color){
    draw_rectangle(r.x,r.y,r.w,r.h,Color::from_rgba(10,12,9,245));
    let e=(r.h*0.18).min(2.);
    draw_rectangle(r.x+e,r.y+e,(r.w-2.*e).max(0.)*value.clamp(0.,1.),(r.h-2.*e).max(0.),col);
}
pub fn meter(r:Rect,value:f32){
    draw_rectangle(r.x,r.y,r.w,r.h,INK);
    draw_rectangle_lines(r.x,r.y,r.w,r.h,1.,Color::from_rgba(183,129,239,255));
    let gap=(r.h*0.13).max(1.);let cell=(r.w-gap*11.)/10.;
    for i in 0..10{
        let x=r.x+gap+i as f32*(cell+gap);
        let part=(value.clamp(0.,1.)*10.-i as f32).clamp(0.,1.);
        draw_rectangle(x,r.y+gap,cell,r.h-2.*gap,Color::from_rgba(52,34,76,220));
        draw_rectangle(x,r.y+gap,cell*part,r.h-2.*gap,Color::from_rgba(176,93,246,255));
    }
}
pub fn panel(r:Rect,accent:Color){
    let e=(r.h*0.035).clamp(1.,3.);
    draw_rectangle(r.x+e,r.y+e,r.w,r.h,Color::from_rgba(5,7,5,170));
    draw_rectangle(r.x+e,r.y,r.w-2.*e,r.h,INK);
    draw_rectangle(r.x,r.y+e,r.w,r.h-2.*e,INK);
    draw_rectangle(r.x+e,r.y+e,r.w-2.*e,r.h-2.*e,PLATE);
    draw_rectangle(r.x+e,r.y,r.w-2.*e,e,accent);
    draw_rectangle(r.x,r.y+e,e,r.h-2.*e,MUTED);
    draw_rectangle(r.x+e,r.y+r.h-e,r.w-2.*e,e,BLACK);
}
pub fn action(r:Rect,s:&str,accent:Color){panel(r,accent);center(s,r,r.h*0.47,BONE);}
pub fn slot(r:Rect,rank:u8,evolved:bool){
    draw_rectangle(r.x,r.y,r.w,r.h,INK);
    draw_rectangle_lines(r.x,r.y,r.w,r.h,if evolved{2.}else{1.},if evolved{BRASS}else if rank>0{MUTED}else{Color::from_rgba(76,79,65,160)});
}
pub fn rank_badge(r:Rect,rank:u8){
    let gap=r.w*0.035;let cell=(r.w-gap*6.)/5.;
    for i in 0..5{
        let x=r.x+gap+i as f32*(cell+gap);let y=r.y+r.h*0.83;
        draw_rectangle(x,y,cell,r.h*0.11,if i<rank{BRASS}else{Color::from_rgba(59,54,41,220)});
    }
    if rank>5{let b=Rect::new(r.x+r.w*0.64,r.y,r.w*0.36,r.h*0.35);
        draw_rectangle(b.x,b.y,b.w,b.h,INK);center(&rank.to_string(),b,b.h*0.85,BONE);}

}
pub const WEAPONS:[Upgrade;6]=[Upgrade::Weapon,Upgrade::Aura,Upgrade::Meteor,Upgrade::Orbit,Upgrade::Chain,Upgrade::Drone];
pub const PASSIVES:[Upgrade;6]=[Upgrade::Power,Upgrade::Haste,Upgrade::Vitality,Upgrade::Magnet,Upgrade::Speed,Upgrade::Area];
pub fn is_weapon(u:Upgrade)->bool{WEAPONS.contains(&u)}
pub fn passive_icon(u:Upgrade,p:Vec2,size:f32){
    let (rows,col)=match u{
        Upgrade::Power|Upgrade::BonusDamage=>(["....##.","...###.","..###..",".###...","###....","..##...","...##.."],RUST),
        Upgrade::Haste=>(["..###..","..##...","..##...","..####.","...##..","..##...","..#...."],BRASS),
        Upgrade::Vitality|Upgrade::BonusHealth=>([".##.##.","#######","#######",".#####.","..###..","...#...","......."],RUST),
        Upgrade::Magnet=>(["##...##","##...##","##...##","##...##",".##.##.",".#####.","..###.."],BRASS),
        Upgrade::Speed=>([".......","##.....",".###...","...###.","..###..",".######","#######"],XP),
        Upgrade::Area=>(["##...##","#.....#","...#...","..###..","...#...","#.....#","##...##"],BRASS),
        Upgrade::Recovery=>(["..###..","..###..","#######","#######","#######","..###..","..###.."],XP),
        _=>([".......","...#...","..###..",".#####.","..###..","...#...","......."],MUTED),
    };
    let cell=(size/7.).floor().max(1.);let x=(p.x-cell*3.5).round();let y=(p.y-cell*3.5).round();
    for (j,row) in rows.iter().enumerate(){for (i,b) in row.bytes().enumerate(){if b==b'#'{
        let dx=x+i as f32*cell;let dy=y+j as f32*cell;draw_rectangle(dx,dy+1.,cell,cell,BLACK);draw_rectangle(dx,dy,cell,cell,col);
    }}}
}
#[derive(Clone,Copy)]
pub struct Hud{pub xp:Rect,pub portrait:Rect,pub name:Rect,pub hp:Rect,pub timer:Rect,pub boss_name:Rect,pub boss_hp:Rect,pub kills:Rect,pub meter:Rect,pub meter_label:Rect,pub event:Rect,pub pause:Rect,pub weapon_label:Rect,pub passive_label:Rect,pub slots:[Rect;12]}
impl Hud{
    pub fn new(w:f32,h:f32)->Self{
        let s=(h*0.065).min(w*0.044);let gap=h*0.006;
        let span=6.*s+5.*gap;let left=w*0.018;let right=w*0.982-span;
        let portrait=h*0.088;let name_x=left+portrait+h*0.009;
        Self{
            xp:Rect::new(w*0.265,h*0.028,w*0.18,h*0.049),
            portrait:Rect::new(left,h*0.018,portrait,portrait),
            name:Rect::new(name_x,h*0.018,w*0.25-name_x,h*0.043),
            hp:Rect::new(name_x,h*0.067,w*0.25-name_x,h*0.025),
            timer:Rect::new(w*0.455,h*0.019,w*0.11,h*0.077),
            kills:Rect::new(w*0.575,h*0.019,w*0.14,h*0.077),
            meter_label:Rect::new(w*0.725,h*0.019,w*0.19,h*0.032),
            meter:Rect::new(w*0.725,h*0.056,w*0.19,h*0.029),
            pause:Rect::new(w*0.930,h*0.019,w*0.052,h*0.077),
            boss_name:Rect::new(w*0.34,h*0.105,w*0.32,h*0.034),
            boss_hp:Rect::new(w*0.35,h*0.145,w*0.30,h*0.014),
            event:Rect::new(w*0.34,h*0.168,w*0.32,h*0.037),
            weapon_label:Rect::new(left,h*0.113,span,h*0.028),
            passive_label:Rect::new(right,h*0.113,span,h*0.028),
            slots:std::array::from_fn(|i|Rect::new((if i<6{left}else{right})+(i%6) as f32*(s+gap),h*0.148,s,s)),
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn hud_stays_above_touch_control_region(){
        for (w,h) in [(640.,360.),(1280.,720.),(1920.,1080.),(2400.,1080.),(960.,720.)]{
            let d=Hud::new(w,h);let mut rs=vec![d.xp,d.portrait,d.name,d.hp,d.timer,d.boss_name,d.boss_hp,d.kills,d.meter,d.meter_label,d.event,d.pause,d.weapon_label,d.passive_label];rs.extend(d.slots);
            for r in &rs{assert!(r.x>=0.&&r.y>=0.&&r.w>0.&&r.h>0.&&r.x+r.w<=w+0.01&&r.y+r.h<=h*0.24+0.01);}
            for (i,a) in rs.iter().enumerate(){for b in &rs[i+1..]{assert!(a.x+a.w<=b.x+0.01||b.x+b.w<=a.x+0.01||a.y+a.h<=b.y+0.01||b.y+b.h<=a.y+0.01);}}
        }
    }
    #[test]
    fn all_ranked_upgrades_have_distinct_slots(){
        for (i,u) in WEAPONS.iter().chain(PASSIVES.iter()).enumerate(){
            assert_eq!(WEAPONS.iter().chain(PASSIVES.iter()).filter(|v|*v==u).count(),1);
            assert_eq!(is_weapon(*u),i<6);
        }
    }
}
