//! Atlas-backed XL arena: static placements and clipped, culled tiles.
use macroquad::prelude::*;
use survive_the_stupidity::{WIDTH,HEIGHT};
struct Prop{depth:f32,dest:[f32;4],src:[f32;4],flip:bool}
include!(concat!(env!("OUT_DIR"),"/arena_scene.rs"));
const GROUND:&[u8]=include_bytes!(concat!(env!("OUT_DIR"),"/arena_ground.u8"));
const COLS:usize=163;
const ROWS:usize=113;
fn load(bytes:&[u8])->Texture2D{
    let t=Texture2D::from_file_with_format(bytes,Some(ImageFormat::Png));t.set_filter(FilterMode::Nearest);t
}
impl Prop{
    fn draw(&self,atlas:&Texture2D,view:Rect,player:Option<Vec2>){
        let [x,y,w,h]=self.dest;let [sx,sy,sw,sh]=self.src;
        if x+w<view.x||x>view.x+view.w||y+h<view.y||y>view.y+view.h{return;}
        // A roof/canopy in front of the survivor becomes translucent rather
        // than hiding the player. The collision footprint itself is unchanged.
        let fade=player.is_some_and(|p|p.y<self.depth&&p.x+24.>x&&p.x-24.<x+w&&p.y+12.>y&&p.y-40.<y+h);
        draw_texture_ex(atlas,x,y,Color::new(1.,1.,1.,if fade{0.43}else{1.}),DrawTextureParams{
            dest_size:Some(vec2(w,h)),source:Some(Rect::new(sx,sy,sw,sh)),flip_x:self.flip,..Default::default()
        });
    }
}
pub struct ArenaArt{tiles:Texture2D,props:Texture2D}
impl ArenaArt{
    pub fn load()->Self{
        assert_eq!(GROUND.len(),COLS*ROWS);
        Self{tiles:load(include_bytes!(concat!(env!("OUT_DIR"),"/arena_tiles.png"))),
             props:load(include_bytes!(concat!(env!("OUT_DIR"),"/arena_props.png")))}
    }
    pub fn ground(&self,view:Rect){
        let x0=(view.x/32.).floor().max(0.)as usize;
        let y0=(view.y/32.).floor().max(0.)as usize;
        let x1=((view.x+view.w)/32.).ceil().max(0.)as usize;
        let y1=((view.y+view.h)/32.).ceil().max(0.)as usize;
        for y in y0.min(ROWS)..y1.min(ROWS){for x in x0.min(COLS)..x1.min(COLS){
            let tile=GROUND[y*COLS+x]as usize;
            let px=x as f32*32.;let py=y as f32*32.;
            let w=(WIDTH-px).min(32.);let h=(HEIGHT-py).min(32.);
            draw_texture_ex(&self.tiles,px,py,WHITE,DrawTextureParams{
                source:Some(Rect::new((tile%8)as f32*32.,(tile/8)as f32*32.,w,h)),
                dest_size:Some(vec2(w,h)),..Default::default()
            });
        }}
        for p in &GROUND_PROPS{p.draw(&self.props,view,None);}
    }
    // Merge the already sorted object list with sorted actor feet. No per-frame
    // heap allocation; off-camera objects are rejected using their exact bounds.
    pub fn until(&self,view:Rect,player:Vec2,cursor:&mut usize,depth:f32){
        while *cursor<SCENE_PROPS.len()&&SCENE_PROPS[*cursor].depth<=depth{
            SCENE_PROPS[*cursor].draw(&self.props,view,Some(player));*cursor+=1;
        }
    }
}
