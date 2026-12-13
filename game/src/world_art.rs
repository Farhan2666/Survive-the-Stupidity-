//! Real archived world art. Textures uploaded once; no per-frame asset IO.
use macroquad::prelude::*;
use survive_the_stupidity::combat::{Art,Combat};
use crate::character_art::CharacterArt;
#[path="combat_art.rs"]
mod combat_art;
use combat_art::CombatArt;
#[path="shared_vfx.rs"]
mod shared_vfx;
use shared_vfx::SharedVfx;
use survive_the_stupidity::{Character,Enemy,Effect,Kind,Style,Upgrade,WIDTH,HEIGHT};

macro_rules! original {
    ($name:literal) => { include_bytes!(concat!(env!("OUT_DIR"), "/", $name)) };
}
fn texture(bytes:&[u8])->Texture2D {
    let tex=Texture2D::from_file_with_format(bytes,Some(ImageFormat::Png));
    tex.set_filter(FilterMode::Nearest);
    tex
}
fn sprite(tex:&Texture2D,p:Vec2,size:f32,tint:Color) {
    draw_texture_ex(tex,p.x-size*0.5,p.y-size*0.5,tint,
        DrawTextureParams{dest_size:Some(vec2(size,size)),..Default::default()});
}
fn visible(p:Vec2,view:Rect,margin:f32)->bool {
    p.x>=view.x-margin && p.x<=view.x+view.w+margin &&
    p.y>=view.y-margin && p.y<=view.y+view.h+margin
}
fn hash(x:i32,y:i32)->u32 {
    let mut h=(x as u32).wrapping_mul(0x9e3779b9)^(y as u32).wrapping_mul(0x85ebca6b);
    h^=h>>16; h=h.wrapping_mul(0x7feb352d); h^(h>>15)
}
pub struct WorldArt {
    enemies:[Texture2D;5], props:[Texture2D;8], effects:[Texture2D;5],
    weapons:[Texture2D;5], icons:[Texture2D;5], pickups:[Texture2D;2], combat_art:CombatArt, shared:SharedVfx,
}
impl WorldArt {
    pub fn load()->Self {
        Self {
            combat_art:CombatArt::load(), shared:SharedVfx::load(),
            enemies:[texture(original!("enemies_zombie_official.png")),
                texture(original!("enemies_mutant_runner.png")),
                texture(original!("enemies_mutant_brute.png")),texture(original!("bosses_armored_mutant.png")),
                texture(original!("bosses_throne_titan.png"))],
            props:[texture(original!("props_fountain.png")),
                texture(original!("props_round_tree.png")),
                texture(original!("props_tall_tree.png")),
                texture(original!("props_small_palm.png")),
                texture(original!("props_market_stall.png")),
                texture(original!("props_wood_crate.png")),
                texture(original!("props_stone_well.png")),
                texture(original!("props_ore_rock.png"))],
            effects:[texture(original!("vfx_arc_violet_gold.png")),
                texture(original!("vfx_blue_wave.png")),
                texture(original!("vfx_fire_burst.png")),
                texture(original!("vfx_gold_impact.png")),
                texture(original!("vfx_violet_tornado.png"))],
            weapons:[texture(original!("weapons_gavel.png")),
                texture(original!("weapons_diploma_stack.png")),
                texture(original!("weapons_banana_weapon.png")),
                texture(original!("weapons_fuel_nozzle.png")),
                texture(original!("weapons_palm_mace.png"))],
            icons:[texture(original!("ui_warning.png")),
                texture(original!("ui_weapon.png")),
                texture(original!("ui_trophy.png")),
                texture(original!("ui_settings.png")),
                texture(original!("ui_crown.png"))],
            pickups:[texture(original!("items_coin_token.png")),
                texture(original!("items_gold_bars.png"))],
        }
    }
    /// Tile-like deterministic floor decoration; border props are outside combat space.
    /// Pure rendering: no obstacles, RNG or movement changes in the simulation.
    pub fn arena(&self,view:Rect) {
        draw_rectangle(0.,0.,WIDTH,HEIGHT,Color::from_rgba(58,78,58,255));
        let cell=64.;
        let sx=(view.x.max(0.)/cell).floor() as i32;
        let sy=(view.y.max(0.)/cell).floor() as i32;
        let ex=((view.x+view.w).min(WIDTH)/cell).ceil() as i32;
        let ey=((view.y+view.h).min(HEIGHT)/cell).ceil() as i32;
        for y in sy..ey { for x in sx..ex {
            let px=x as f32*cell;let py=y as f32*cell;
            let h=hash(x,y);
            let path=(px+32.-WIDTH*0.5).abs()<96. || (py+32.-HEIGHT*0.5).abs()<96.;
            let shade=(h%9) as u8;
            let col=if path {Color::from_rgba(124+shade,110+shade,79+shade,255)}
                else {Color::from_rgba(54+shade,77+shade,53+shade,255)};
            let tw=(WIDTH-px).min(cell);let th=(HEIGHT-py).min(cell);
            draw_rectangle(px,py,tw,th,col);
            if tw>=32. && th>=32. {
                let dx=8.+((h>>8)%24) as f32;let dy=8.+((h>>16)%24) as f32;
                let fleck=if path {Color::from_rgba(105,94,70,105)} else {Color::from_rgba(103,124,76,125)};
                draw_rectangle(px+dx,py+dy,3.,2.,fleck);
                draw_rectangle(px+dx+4.,py+dy+4.,2.,3.,fleck);
            }
        }}
        draw_rectangle_lines(0.,0.,WIDTH,HEIGHT,5.,Color::from_rgba(141,124,83,255));
        let mut place=|i:usize,p:Vec2,size:f32| {
            if visible(p,view,size) {sprite(&self.props[i],p,size,WHITE);}
        };
        let nx=(WIDTH/120.).ceil() as i32;
        let ny=(HEIGHT/120.).ceil() as i32;
        for i in 0..nx {
            let x=i as f32*120.+60.;
            place(1+(i as usize)%3,vec2(x,-42.),94.);
            place(4+(i as usize)%4,vec2(x,HEIGHT+42.),84.);
        }
        for i in 0..ny {
            let y=i as f32*120.+60.;
            place(2+(i as usize)%3,vec2(-42.,y),90.);
            place(1+(i as usize)%3,vec2(WIDTH+42.,y),96.);
        }
        place(0,vec2(WIDTH*0.5,-52.),112.);
    }
    pub fn enemy(&self,e:&Enemy,seconds:f32,view:Rect) {
        let r=e.kind.radius();let p=vec2(e.pos.x,e.pos.y);
        if !visible(p,view,r*3.+32.){return;}
        let (i,size)=match e.kind {
            Kind::Meme=>(0,48.),Kind::Runner=>(1,42.),Kind::Tank=>(2,72.),
            Kind::Boss=>(3,132.),Kind::FinalBoss=>(4,168.),
        };
        draw_ellipse(p.x,p.y+r*0.55,r,r*0.35,0.,Color::from_rgba(9,13,12,120));
        let bob=if e.windup>0.{0.}else{(seconds*9.+p.x*0.021+p.y*0.013).sin()*1.8};
        let tint=if e.windup>0.{Color::from_rgba(255,205,190,255)}else{WHITE};
        sprite(&self.enemies[i],vec2(p.x,p.y+r*0.55-size*0.27+bob),size,tint);
    }
    pub fn pickup(&self,p:Vec2,value:u32,seconds:f32,view:Rect) {
        if !visible(p,view,20.){return;}
        let large=value>=20;
        let size=if large{23.}else{15.};
        let p=p+vec2(0.,(seconds*4.+p.x*0.04).sin()*2.);
        sprite(&self.pickups[usize::from(large)],p,size,WHITE);
    }
    pub fn effect(&self,f:&Effect,style:Style,view:Rect) {
        let a=vec2(f.from.x,f.from.y);let b=vec2(f.to.x,f.to.y);
        let life=if f.ultimate{0.45}else{0.15};
        let t=(1.-f.ttl/life).clamp(0.,1.);
        let alpha=((1.-t)*220.) as u8;
        let tint=Color::from_rgba(255,255,255,alpha);
        let i=match style{Style::Pulse=>0,Style::Beam=>1,Style::Volley=>3,Style::Orbit=>4,Style::Ram=>2};
        if f.radius>0. {
            if !visible(a,view,f.radius+48.){return;}
            let radius=f.radius*(0.45+0.55*t);
            draw_circle_lines(a.x,a.y,radius,if f.ultimate{4.}else{2.},
                Color::from_rgba(255,216,103,alpha));
            // Aura damage radius cue; body flames are layered with the avatar.
        } else {
            let p=a.lerp(b,t);
            if !visible(p,view,60.) && !visible(a,view,60.) && !visible(b,view,60.){return;}
            draw_line(a.x,a.y,p.x,p.y,if f.ultimate{9.}else{3.},
                Color::from_rgba(150,217,255,alpha));
            sprite(&self.effects[i],p,if f.ultimate{68.}else{34.},tint);
        }
    }
    fn combat_tex(&self,a:Art)->&Texture2D{match a{Art::Palm=>&self.props[3],Art::Paper=>&self.weapons[1],Art::Banana|Art::Mini|Art::Bike=>&self.weapons[2],Art::Oil=>&self.effects[2],Art::Meteor=>&self.effects[3],Art::Blade=>&self.weapons[4],Art::Lightning=>&self.effects[1],Art::Drone=>&self.weapons[0]}}
    fn moving_sprite(&self,a:Art,p:Vec2,size:f32,angle:f32){draw_texture_ex(self.combat_tex(a),p.x-size/2.,p.y-size/2.,WHITE,DrawTextureParams{dest_size:Some(vec2(size,size)),rotation:angle,..Default::default()});}
    // Dedicated art for previously substituted objects; retain archived main weapon textures.
    pub fn aura(&self,p:Vec2,age:f32,front:bool){self.shared.aura(p,age,front);}
    pub fn combat(&self,c:&Combat,_art:&CharacterArt,view:Rect){
        for z in &c.zones{
            let p=vec2(z.pos.x,z.pos.y);
            if !visible(p,view,z.radius+140.){continue;}
            if z.art==Art::Meteor{
                if z.age<z.delay{self.shared.meteor_fall(p,z.radius,(z.age/z.delay.max(0.01)).clamp(0.,1.));}
                continue;
            }
            if z.age<z.delay{
                let t=z.age/z.delay.max(0.01);
                if z.art==Art::Oil{
                    self.combat_art.pool(p,z.radius*0.7,t);
                }else{
                    self.moving_sprite(z.art,p-vec2(0.,140.*(1.-t)),64.,t*2.);
                }
            }else if z.art==Art::Oil{
                self.combat_art.pool(p,z.radius,z.age-z.delay);
            }else if z.art==Art::Palm{
                self.combat_art.impact(Art::Palm,p,z.radius*2.15,((z.age-z.delay)/0.42).min(0.99));
            }else{
                sprite(&self.effects[3],p,(z.radius*1.6).clamp(36.,240.),WHITE);
            }
        }
        for h in &c.helpers{
            let p=vec2(h.pos.x,h.pos.y);
            if !visible(p,view,55.){continue;}
            if h.art==Art::Blade{self.shared.star(p,h.age);continue;}
            if h.art==Art::Drone{self.shared.drone(p,h.age,h.fire_age,vec2(h.fire_dir.x,h.fire_dir.y));continue;}
            if !self.combat_art.helper(h.art,p,h.age,h.angle){
                self.moving_sprite(h.art,p,42.,h.angle);
            }
        }
        for s in &c.shots{
            let p=vec2(s.pos.x,s.pos.y);
            if !visible(p,view,80.){continue;}
            let size=match s.art{Art::Palm=>72.,Art::Paper=>35.,Art::Banana=>40.,Art::Oil=>42.,Art::Bike=>66.,_=>25.};
            let height=if s.art==Art::Palm{(s.age*7.).sin().abs()*23.}else{8.};
            draw_ellipse(p.x,p.y+5.,size*0.28,6.,0.,Color::from_rgba(0,0,0,85));
            let dir=vec2(s.dir.x,s.dir.y);
            let pos=p-vec2(0.,height);
            if s.art==Art::Drone{self.shared.drone_shot(pos,s.age,dir);continue;}
            if !self.combat_art.shot(s.art,pos,size,s.age,dir){
                self.moving_sprite(s.art,pos,size,dir.y.atan2(dir.x)+s.age*8.);
            }
        }
        for f in &c.impacts{
            let p=vec2(f.pos.x,f.pos.y);
            let from=vec2(f.from.x,f.from.y);
            if !visible(p,view,f.radius+60.) && !(f.art==Art::Lightning && visible((p+from)*0.5,view,p.distance(from)*0.5+60.)){continue;}
            let progress=(1.-f.ttl/f.life).clamp(0.,1.);
            let tint=Color::new(1.,1.,1.,1.-progress);
            if f.art==Art::Lightning{
                self.shared.lightning(from,p,progress);
            }else if f.art==Art::Meteor{self.shared.meteor_blast(p,f.radius,progress);
            }else if f.art==Art::Blade{self.shared.star_hit(p,progress);
            }else if f.art==Art::Drone{self.shared.drone_hit(p,progress);
            }else if !self.combat_art.impact(f.art,p,(f.radius*2.0).clamp(36.,220.),progress){
                sprite(&self.effects[3],p,(f.radius*1.6).clamp(30.,160.),tint);
            }
        }
    }
    pub fn weapon(&self,c:Character,p:Vec2,size:f32) {
        let i=match c{Character::PakGemoy=>0,Character::PakLurus=>1,Character::MasPisang=>2,Character::BangMigas=>3,Character::SiTraktor=>4};
        if c==Character::PakGemoy{sprite(&self.props[3],p,size,WHITE);}else if c==Character::SiTraktor{self.combat_art.weapon(Art::Mini,p,size);}else{sprite(&self.weapons[i],p,size,WHITE);}
    }
    pub fn hud_weapon(&self,u:Upgrade,c:Character,p:Vec2,size:f32){
        match u{
            Upgrade::Weapon=>self.weapon(c,p,size),
            Upgrade::Aura|Upgrade::Meteor|Upgrade::Orbit|Upgrade::Chain|Upgrade::Drone=>self.shared.icon(u,p,size),
            _=>{}
        }
    }
    pub fn icon(&self,i:usize,p:Vec2,size:f32) {
        if let Some(tex)=self.icons.get(i){sprite(tex,p,size,WHITE);}
    }
}
