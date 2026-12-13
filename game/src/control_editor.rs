//! Touch control editor with draft/commit semantics. The game loop is paused while open.
use macroquad::prelude::*;
use survive_the_stupidity::control_layout::{Layout,JOY,DASH,ULT};

#[derive(Clone,Copy)]
pub struct Controls {
    pub joy:Vec2,pub dash:Vec2,pub ult:Vec2,
    pub joy_r:f32,pub dash_r:f32,pub ult_r:f32,pub floating:bool,
}
impl Controls {
    pub fn screen(layout:&Layout)->Self {
        let c=layout.circles(screen_width(),screen_height());
        Self { joy:vec2(c[JOY].x,c[JOY].y), dash:vec2(c[DASH].x,c[DASH].y),
            ult:vec2(c[ULT].x,c[ULT].y),joy_r:c[JOY].radius,
            dash_r:c[DASH].radius,ult_r:c[ULT].radius,floating:layout.floating() }
    }
}
fn label(s:&str,r:Rect,size:f32,col:Color){crate::ui::center(s,r,size,col);}
fn action(r:Rect,s:&str,selected:bool){crate::ui::action(r,s,if selected{crate::ui::BRASS}else{crate::ui::MUTED});}
pub fn entry_rect()->Rect {
    let w=screen_width();let h=screen_height();
    Rect::new(w*0.42,h*0.155,w*0.16,h*0.07)
}
pub fn draw_entry() { action(entry_rect(),"CONTROLS",false); }
#[derive(Clone,Copy)]
enum Pointer { Touch(u64), Mouse }
#[derive(Clone,Copy)]
struct Drag { pointer:Pointer, offset:Vec2 }
pub enum Exit { Save(Layout), Cancel }
pub struct Editor { draft:Layout, selected:usize, drag:Option<Drag>, rejected:bool }
impl Editor {
    pub fn new(layout:Layout)->Self {Self{draft:layout,selected:JOY,drag:None,rejected:false}}
    fn toolbar()->[Rect;6] {
        let w=screen_width();let h=screen_height();
        std::array::from_fn(|i|Rect::new(w*(0.025+i as f32*0.16),h*0.105,w*0.15,h*0.07))
    }
    fn draw(&self) {
        let w=screen_width();let h=screen_height();let fs=(h*0.04).clamp(12.,28.);
        clear_background(Color::from_rgba(23,26,20,255));
        label("CUSTOM CONTROLS",Rect::new(0.,h*0.015,w,h*0.07),fs*1.25,GOLD);
        for (i,r) in Self::toolbar().iter().enumerate() {
            action(*r,["SMALLER","BIGGER",if self.draft.floating(){"FLOATING"}else{"FIXED"},"RESET","CANCEL","SAVE"][i],i==5||i==2);
        }
        let selected=["JOYSTICK","DASH","ULTIMATE"][self.selected];
        let info=if self.rejected {"Controls cannot overlap".to_owned()}
            else{format!("{} | {}: {:.0}% | Drag to customize",if self.draft.floating(){"Floating: touch movement half"}else{"Fixed: touch joystick"},selected,self.draft.scale(self.selected)*100.)};
        label(&info,Rect::new(0.,h*0.18,w,h*0.055),fs*0.8,if self.rejected{ORANGE}else{LIGHTGRAY});
        draw_line(0.,h*0.24,w,h*0.24,1.,GRAY);
        for (i,c) in self.draft.circles(w,h).iter().enumerate() {
            let radius=if i==JOY{c.radius*1.55}else{c.radius};
            let col=if self.selected==i{GOLD}else{LIGHTGRAY};
            draw_circle(c.x,c.y,radius,Color::from_rgba(42,47,33,220));
            draw_circle_lines(c.x,c.y,radius,3.,col);
            if i==JOY {draw_circle(c.x,c.y,c.radius*0.60,Color::from_rgba(168,164,126,220));}
            label(["MOVE","DASH","ULT"][i],Rect::new(c.x-radius,c.y-radius,radius*2.,radius*2.),(c.radius*0.40).max(10.),WHITE);
        }
    }
    pub fn frame(&mut self)->Option<Exit> {
        let w=screen_width();let h=screen_height();let ts=touches();
        if is_key_pressed(KeyCode::Escape){return Some(Exit::Cancel);}
        if let Some(d)=self.drag {
            let pos=match d.pointer {
                Pointer::Touch(id)=>ts.iter().find(|t|t.id==id&&matches!(t.phase,TouchPhase::Started|TouchPhase::Moved|TouchPhase::Stationary)).map(|t|t.position),
                Pointer::Mouse=>if is_mouse_button_down(MouseButton::Left){let(x,y)=mouse_position();Some(vec2(x,y))}else{None},
            };
            if let Some(p)=pos {
                self.rejected=!self.draft.move_to(self.selected,p.x+d.offset.x,p.y+d.offset.y,w,h);
            }else{self.drag=None;}
        }else{
            let start=ts.iter().find(|t|t.phase==TouchPhase::Started).map(|t|(t.position,Pointer::Touch(t.id)))
                .or_else(||if ts.is_empty()&&is_mouse_button_pressed(MouseButton::Left){let(x,y)=mouse_position();Some((vec2(x,y),Pointer::Mouse))}else{None});
            if let Some((p,pointer))=start {
                if let Some(i)=Self::toolbar().iter().position(|r|r.contains(p)) {
                    match i {
                        0|1=>{let scale=self.draft.scale(self.selected)+if i==0{-0.1}else{0.1};
                            self.rejected=!self.draft.resize(self.selected,scale,w,h);},
                        2=>{self.draft.toggle_floating();self.rejected=false;},
                        3=>{self.draft=Layout::default();self.rejected=false;},
                        4=>return Some(Exit::Cancel),
                        5=>return Some(Exit::Save(self.draft)),
                        _=>{}
                    }
                }else if let Some((i,c))=self.draft.circles(w,h).into_iter().enumerate().find(|(_,c)|p.distance(vec2(c.x,c.y))<=c.hit) {
                    self.selected=i;self.rejected=false;
                    self.drag=Some(Drag{pointer,offset:vec2(c.x,c.y)-p});
                }
            }
        }
        self.draw();None
    }
}
