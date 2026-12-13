//! Authored shared-skill sheets. All animation clocks are simulation ages.
use macroquad::prelude::*;
struct Sheet { tex: Texture2D, w:f32, h:f32, frames:usize, anchor:Vec2, dt:f32 }
impl Sheet {
    fn new(bytes:&[u8], w:f32,h:f32,frames:usize,ax:f32,ay:f32,dt:f32)->Self {
        let tex=Texture2D::from_file_with_format(bytes,Some(ImageFormat::Png));
        tex.set_filter(FilterMode::Nearest);
        assert_eq!(tex.width(),8.*w);
        assert_eq!(tex.height(),((frames+7)/8) as f32*h);
        Self{tex,w,h,frames,anchor:vec2(ax,ay),dt}
    }
    fn looping(&self,age:f32)->usize { (age.max(0.)/self.dt) as usize % self.frames }
    fn once(&self,t:f32)->usize { ((t.clamp(0.,1.)*self.frames as f32) as usize).min(self.frames-1) }
    fn draw(&self,p:Vec2,size:Vec2,f:usize,angle:f32,tint:Color){
        let f=f.min(self.frames-1);
        let offset=vec2(self.anchor.x/self.w*size.x,self.anchor.y/self.h*size.y);
        draw_texture_ex(&self.tex,p.x-offset.x,p.y-offset.y,tint,DrawTextureParams{
            dest_size:Some(size),source:Some(Rect::new((f%8)as f32*self.w,(f/8)as f32*self.h,self.w,self.h)),
            rotation:angle,pivot:Some(p),..Default::default()
        });
    }
    fn square(&self,p:Vec2,size:f32,f:usize,angle:f32){self.draw(p,vec2(size,size),f,angle,WHITE);}
}
macro_rules! s {($id:literal,$w:expr,$h:expr,$n:expr,$x:expr,$y:expr,$dt:expr)=>{
    Sheet::new(include_bytes!(concat!(env!("OUT_DIR"),"/shared_",$id,".png")),$w,$h,$n,$x,$y,$dt)
};}
pub struct SharedVfx{star:Sheet,star_hit:Sheet,chain:Sheet,spark:Sheet,back:Sheet,front:Sheet,fall:Sheet,blast:Sheet,hover:Sheet,fire:Sheet,pulse:Sheet,drone_hit:Sheet}
impl SharedVfx {
    pub fn load()->Self{Self{
        star:s!("meme_star",64.,64.,24,32.,32.,0.055),
        star_hit:s!("meme_star_contact",64.,64.,12,32.,32.,0.022),
        chain:s!("petir_chain",160.,64.,16,8.,32.,0.019),
        spark:s!("petir_contact",64.,64.,12,32.,32.,0.022),
        back:s!("aura_api_back",128.,128.,24,64.,120.,0.05),
        front:s!("aura_api_front",128.,128.,24,64.,120.,0.05),
        fall:s!("meteor_fall",96.,96.,16,57.,58.,0.034),
        blast:s!("meteor_blast",128.,128.,24,64.,64.,0.023),
        hover:s!("drone_hover",80.,80.,24,40.,40.,0.05),
        fire:s!("drone_fire",80.,80.,12,40.,40.,0.034),
        pulse:s!("drone_pulse",64.,32.,16,39.,16.,0.038),
        drone_hit:s!("drone_contact",64.,64.,12,32.,32.,0.022),
    }}
    pub fn aura(&self,feet:Vec2,age:f32,front:bool){
        let s=if front{&self.front}else{&self.back};
        s.square(feet,64.,s.looping(age),0.);
    }
    pub fn star(&self,p:Vec2,age:f32){self.star.square(p,48.,self.star.looping(age),0.);}
    pub fn star_hit(&self,p:Vec2,t:f32){self.star_hit.square(p,54.,self.star_hit.once(t),0.);}
    pub fn lightning(&self,from:Vec2,to:Vec2,t:f32){
        let d=to-from;
        if d.length()>1.{
            self.chain.draw(from,vec2(d.length()*160./144.,44.),self.chain.once(t),d.y.atan2(d.x),WHITE);
        }
        self.spark.square(to,48.,self.spark.once(t),0.);
    }
    pub fn meteor_fall(&self,p:Vec2,r:f32,t:f32){
        draw_circle_lines(p.x,p.y,r,2.,Color::from_rgba(246,146,72,150));
        self.fall.square(p-vec2(110.,180.)*(1.-t),82.,self.fall.once(t),0.);
    }
    pub fn meteor_blast(&self,p:Vec2,r:f32,t:f32){self.blast.square(p,r*2.2,self.blast.once(t),0.);}
    pub fn drone(&self,p:Vec2,age:f32,fire_age:f32,dir:Vec2){
        draw_ellipse(p.x,p.y+12.,13.,5.,0.,Color::from_rgba(6,9,13,100));
        let at=p-vec2(0.,12.);
        if fire_age<0.408{
            self.fire.square(at,56.,self.fire.once(fire_age/0.408),dir.y.atan2(dir.x)-std::f32::consts::FRAC_PI_2);
        }else{self.hover.square(at,56.,self.hover.looping(age),0.);}
    }
    pub fn drone_shot(&self,p:Vec2,age:f32,dir:Vec2){
        self.pulse.draw(p,vec2(40.,20.),self.pulse.looping(age),dir.y.atan2(dir.x),WHITE);
    }
    pub fn drone_hit(&self,p:Vec2,t:f32){self.drone_hit.square(p,48.,self.drone_hit.once(t),0.);}
    pub fn icon(&self,u:survive_the_stupidity::Upgrade,p:Vec2,size:f32){
        use survive_the_stupidity::Upgrade::*;
        let (s,frame)=match u{Aura=>(&self.back,5),Meteor=>(&self.fall,5),Orbit=>(&self.star,3),Chain=>(&self.spark,3),Drone=>(&self.hover,3),_=>return};
        let shift=vec2((s.anchor.x/s.w-0.5)*size,(s.anchor.y/s.h-0.5)*size);
        s.square(p+shift,size,frame,0.);
    }
}
