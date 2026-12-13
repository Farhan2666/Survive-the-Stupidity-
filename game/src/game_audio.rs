//! Runtime audio presentation. Sound triggers come from fixed-step simulation events.
use macroquad::{audio::{load_sound_from_bytes,play_sound,stop_sound,Sound,PlaySoundParams},prelude::*};
use survive_the_stupidity::Cues;
use std::{fs,path::{Path,PathBuf}};
macro_rules! wav {($name:literal)=>{include_bytes!(concat!(env!("OUT_DIR"),"/",$name,".wav"))};}
const COOLDOWNS:[f64;11]=[0.15,0.16,0.20,0.35,0.20,0.26,0.65,0.95,1.2,1.55,1.0];
#[derive(Clone,Copy)]
struct Levels{music:u8,sfx:u8}
impl Default for Levels{fn default()->Self{Self{music:50,sfx:100}}}
impl Levels{
    fn load(path:&Path)->Option<Self>{
        let text=fs::read_to_string(path).ok()?;
        let mut p=text.split_whitespace();
        if p.next()? != "STS_AUDIO_V1"{return None;}
        let music=p.next()?.parse::<u8>().ok()?;
        let sfx=p.next()?.parse::<u8>().ok()?;
        if p.next().is_some()||music>100||sfx>100{return None;}
        Some(Self{music,sfx})
    }
    fn save(self,path:&Path)->std::io::Result<()>{
        if let Some(parent)=path.parent(){fs::create_dir_all(parent)?;}
        let tmp=path.with_extension("tmp");
        fs::write(&tmp,format!("STS_AUDIO_V1 {} {}\n",self.music,self.sfx))?;
        fs::rename(&tmp,path)
    }
}
pub struct GameAudio{
    bgm:Sound, effects:Vec<Sound>, levels:Levels, path:Option<PathBuf>,
    last:[f64;11], music_active:bool, playing:bool,
}
impl GameAudio{
    pub async fn load(path:Option<PathBuf>)->Self{
        let levels=path.as_deref().and_then(Levels::load).unwrap_or_default();
        let bgm=load_sound_from_bytes(wav!("bgm_republic_absurdia")).await.expect("verified BGM");
        let mut effects=Vec::with_capacity(11);
        for bytes in [wav!("ui_select").as_slice(),wav!("weapon_fire").as_slice(),
            wav!("enemy_hit").as_slice(),wav!("player_hurt").as_slice(),wav!("xp_pickup").as_slice(),
            wav!("dash").as_slice(),wav!("level_up").as_slice(),wav!("ultimate").as_slice(),
            wav!("boss_warning").as_slice(),wav!("victory").as_slice(),wav!("defeat").as_slice()] {
            effects.push(load_sound_from_bytes(bytes).await.expect("verified sound cue"));
        }
        Self{bgm,effects,levels,path,last:[-100.;11],music_active:false,playing:false}
    }
    pub fn music(&mut self,playing:bool){
        self.playing=playing;
        let want=playing&&self.levels.music>0;
        if want&&!self.music_active{
            play_sound(&self.bgm,PlaySoundParams{looped:true,volume:0.48*self.levels.music as f32/100.});
            self.music_active=true;
        }else if !want&&self.music_active{
            stop_sound(&self.bgm);self.music_active=false;
        }
    }
    fn cue(&mut self,i:usize){
        if self.levels.sfx==0{return;}
        let now=get_time();
        if now-self.last[i]<COOLDOWNS[i]{return;}
        self.last[i]=now;
        let gain=match i{1=>0.28,2=>0.22,4=>0.38,_=>0.64};
        play_sound(&self.effects[i],PlaySoundParams{looped:false,volume:gain*self.levels.sfx as f32/100.});
    }
    pub fn select(&mut self){self.cue(0);}
    pub fn events(&mut self,c:Cues){
        // Critical events have precedence over common fire/hit sounds.
        if c.victory{self.cue(9);return;}
        if c.defeat{self.cue(10);return;}
        if c.boss{self.cue(8);}
        if c.level{self.cue(6);}
        if c.ultimate{self.cue(7);}else if c.fire{self.cue(1);}
        if c.hurt{self.cue(3);}else if c.hit&&!c.ultimate{self.cue(2);}
        if c.xp&&!c.level{self.cue(4);}
        if c.dash{self.cue(5);}
    }
    fn rects()->[Rect;2]{
        let w=screen_width();let h=screen_height();
        [Rect::new(w*0.275,h*0.155,w*0.135,h*0.07),
         Rect::new(w*0.59,h*0.155,w*0.135,h*0.07)]
    }
    pub fn draw(&self){
        for (i,r) in Self::rects().iter().enumerate(){
            let value=if i==0{self.levels.music}else{self.levels.sfx};
            draw_rectangle(r.x,r.y,r.w,r.h,Color::from_rgba(24,35,44,245));
            draw_rectangle_lines(r.x,r.y,r.w,r.h,1.5,if value>0{GOLD}else{GRAY});
            let label=format!("{} {}%",if i==0{"BGM"}else{"SFX"},value);
            let fs=(r.h*0.43).min(r.w*0.13).max(9.);
            let m=measure_text(&label,None,fs as u16,1.);
            draw_text(&label,r.x+(r.w-m.width)*0.5,r.y+(r.h+m.height)*0.5,fs,WHITE);
        }
    }
    /// Tap to cycle 100 / 50 / 0. Storage failure leaves usable session settings.
    pub fn tap(&mut self,p:Vec2)->Option<bool>{
        let i=Self::rects().iter().position(|r|r.contains(p))?;
        let next=|v:u8| if v>50{50}else if v>0{0}else{100};
        if i==0{
            self.levels.music=next(self.levels.music);
            if self.music_active{stop_sound(&self.bgm);self.music_active=false;}
            self.music(self.playing);
        }else{
            self.levels.sfx=next(self.levels.sfx);
            if self.levels.sfx==0{for s in &self.effects{stop_sound(s);}}else{self.select();}
        }
        Some(self.path.as_deref().is_some_and(|p|self.levels.save(p).is_ok()))
    }
}
