//! Real archived world art. Textures uploaded once; no per-frame asset IO.
use macroquad::prelude::*;
use survive_the_stupidity::{Character,Enemy,Effect,Kind,Style,WIDTH,HEIGHT};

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
    weapons:[Texture2D;5], icons:[Texture2D;5], pickups:[Texture2D;2],
}
impl WorldArt {
    pub fn load()->Self {
        Self {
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
            sprite(&self.effects[i],a,(f.radius*1.3).clamp(40.,280.),tint);
        } else {
            let p=a.lerp(b,t);
            if !visible(p,view,60.) && !visible(a,view,60.) && !visible(b,view,60.){return;}
            draw_line(a.x,a.y,p.x,p.y,if f.ultimate{9.}else{3.},
                Color::from_rgba(150,217,255,alpha));
            sprite(&self.effects[i],p,if f.ultimate{68.}else{34.},tint);
        }
    }
    pub fn weapon(&self,c:Character,p:Vec2,size:f32) {
        let i=match c{Character::PakGemoy=>0,Character::PakLurus=>1,Character::MasPisang=>2,Character::BangMigas=>3,Character::SiTraktor=>4};
        sprite(&self.weapons[i],p,size,WHITE);
    }
    pub fn icon(&self,i:usize,p:Vec2,size:f32) {
        if let Some(tex)=self.icons.get(i){sprite(tex,p,size,WHITE);}
    }
}
