//! Dedicated, transparent pixel combat sheets (48px cells, 8 columns).
use macroquad::prelude::*;
use survive_the_stupidity::combat::Art;

macro_rules! sheet {
    ($name:literal,$n:expr) => { Sheet::load(include_bytes!(concat!(env!("OUT_DIR"),"/combat_",$name,".png")),$n) };
}
struct Sheet { tex:Texture2D, frames:usize }
impl Sheet {
    fn load(bytes:&[u8],frames:usize)->Self {
        let tex=Texture2D::from_file_with_format(bytes,Some(ImageFormat::Png));
        tex.set_filter(FilterMode::Nearest);
        assert_eq!(tex.width(),384.);
        assert_eq!(tex.height(),48.*(frames/8) as f32);
        Self{tex,frames}
    }
    fn draw(&self,p:Vec2,size:f32,frame:usize,rotation:f32,flip:bool,tint:Color){
        let f=frame%self.frames;
        draw_texture_ex(&self.tex,p.x-size*0.5,p.y-size*0.5,tint,DrawTextureParams{
            dest_size:Some(vec2(size,size)),
            source:Some(Rect::new((f%8)as f32*48.,(f/8)as f32*48.,48.,48.)),
            rotation,flip_x:flip,..Default::default()
        });
    }
}
pub struct CombatArt {
    bike:Sheet, mini:Sheet, drone:Sheet, oil:Sheet, pool:Sheet,
    seed:Sheet, drone_shot:Sheet, hits:[Sheet;7],
}
impl CombatArt {
    pub fn load()->Self {
        Self{bike:sheet!("bike",16),mini:sheet!("mini",16),drone:sheet!("drone",16),
            oil:sheet!("oil_drop",16),pool:sheet!("oil_pool",24),seed:sheet!("mini_shot",16),
            drone_shot:sheet!("drone_shot",16),
            hits:[sheet!("palm_hit",16),sheet!("paper_hit",16),sheet!("banana_hit",16),
                  sheet!("oil_hit",16),sheet!("mini_hit",16),sheet!("bike_hit",16),sheet!("drone_hit",16)]}
    }
    pub fn shot(&self,a:Art,p:Vec2,size:f32,age:f32,dir:Vec2)->bool {
        let frame=(age*24.) as usize;
        let angle=dir.y.atan2(dir.x);
        match a {
            Art::Bike=>self.bike.draw(p,size,frame,angle.sin()*0.14,dir.x<0.,WHITE),
            Art::Oil=>self.oil.draw(p,size,frame,angle+std::f32::consts::FRAC_PI_2,false,WHITE),
            Art::Mini=>self.seed.draw(p,size,frame,angle,false,WHITE),
            Art::Drone=>self.drone_shot.draw(p,size,frame,angle,false,WHITE),
            _=>return false,
        }
        true
    }
    pub fn helper(&self,a:Art,p:Vec2,age:f32,angle:f32)->bool{
        match a {
            Art::Mini=>self.mini.draw(p,48.,(age*20.)as usize,0.,angle.cos()<0.,WHITE),
            Art::Drone=>self.drone.draw(p,48.,(age*24.)as usize,0.,false,WHITE),
            _=>return false,
        }
        true
    }
    pub fn pool(&self,p:Vec2,r:f32,age:f32){
        self.pool.draw(p,r*2.15,(age*18.)as usize,0.,false,WHITE);
    }
    pub fn impact(&self,a:Art,p:Vec2,size:f32,progress:f32)->bool{
        let i=match a{Art::Palm=>0,Art::Paper=>1,Art::Banana=>2,Art::Oil=>3,Art::Mini=>4,Art::Bike=>5,Art::Drone=>6,_=>return false};
        let t=progress.clamp(0.,1.);
        self.hits[i].draw(p,size,(t*15.)as usize,0.,false,Color::new(1.,1.,1.,1.-t*0.25));
        true
    }
    pub fn weapon(&self,a:Art,p:Vec2,size:f32)->bool{
        match a {
            Art::Mini=>self.mini.draw(p,size,0,0.,false,WHITE),
            Art::Oil=>self.oil.draw(p,size,0,0.,false,WHITE),
            Art::Drone=>self.drone.draw(p,size,0,0.,false,WHITE),
            _=>return false,
        }
        true
    }
}
