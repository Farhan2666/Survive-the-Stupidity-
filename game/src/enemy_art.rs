//! Shared enemy atlases, loaded once. 64px runtime cells are lossless reductions.
use macroquad::prelude::*;
use survive_the_stupidity::{Direction,Kind};
use survive_the_stupidity::enemy_motion::{EnemyState,direction_row,enemy_type};
macro_rules! png { ($name:literal) => {include_bytes!(concat!(env!("OUT_DIR"),"/enemy_",$name,".png"))}; }
fn tex(bytes:&[u8])->Texture2D {
    let t=Texture2D::from_file_with_format(bytes,Some(ImageFormat::Png));
    t.set_filter(FilterMode::Nearest); t
}
pub struct EnemyArt { sheets:[[Texture2D;6];3] }
impl EnemyArt {
    pub fn load()->Self { Self { sheets:[
        [tex(png!("mahasiswa_idle")),tex(png!("mahasiswa_walk")),tex(png!("mahasiswa_run")),tex(png!("mahasiswa_attack")),tex(png!("mahasiswa_hurt")),tex(png!("mahasiswa_death"))],
        [tex(png!("ojol_idle")),tex(png!("ojol_walk")),tex(png!("ojol_run")),tex(png!("ojol_attack")),tex(png!("ojol_hurt")),tex(png!("ojol_death"))],
        [tex(png!("masyarakat_idle")),tex(png!("masyarakat_walk")),tex(png!("masyarakat_run")),tex(png!("masyarakat_attack")),tex(png!("masyarakat_hurt")),tex(png!("masyarakat_death"))],
    ] } }
    pub fn draw(&self,kind:Kind,state:EnemyState,facing:Direction,age:f32,feet:Vec2,size:f32,tint:Color) {
        let Some(i)=enemy_type(kind) else{return;};
        let frame=state.frame(age);
        draw_texture_ex(&self.sheets[i][state as usize],feet.x-size*0.5,feet.y-size*0.9375,tint,
            DrawTextureParams{dest_size:Some(vec2(size,size)),source:Some(Rect::new(frame as f32*64.,direction_row(facing) as f32*64.,64.,64.)),..Default::default()});
    }
}
