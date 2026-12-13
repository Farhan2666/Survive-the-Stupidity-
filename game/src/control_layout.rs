//! Screen-independent touch control settings; no renderer dependency.
pub const CONTROL_COUNT: usize = 3;
pub const JOY: usize = 0;
pub const DASH: usize = 1;
pub const ULT: usize = 2;
pub const MIN_SCALE: f32 = 0.65;
pub const MAX_SCALE: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot { pub x: f32, pub y: f32, pub scale: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout { slots: [Slot; CONTROL_COUNT] }
#[derive(Clone, Copy, Debug)]
pub struct Circle { pub x: f32, pub y: f32, pub radius: f32, pub hit: f32 }
impl Default for Layout {
    fn default() -> Self {
        Self { slots: [
            Slot { x: 0.13, y: 0.79, scale: 1. },
            Slot { x: 0.90, y: 0.82, scale: 1. },
            Slot { x: 0.72, y: 0.82, scale: 1. },
        ] }
    }
}
impl Layout {
    pub fn scale(&self, i: usize) -> f32 { self.slots[i].scale }
    fn raw(&self, w: f32, h: f32) -> [Circle; CONTROL_COUNT] {
        let base = (w.min(h) * 0.07).min(62.);
        std::array::from_fn(|i| {
            let s = self.slots[i];
            let radius = base * s.scale;
            let hit = radius * if i == JOY { 1.7 } else { 1.15 };
            Circle {
                x: (s.x * w).clamp(hit, w - hit),
                y: (s.y * h).clamp(h * 0.24 + hit, h - hit),
                radius, hit,
            }
        })
    }
    fn disjoint(c: &[Circle; CONTROL_COUNT]) -> bool {
        (0..CONTROL_COUNT).all(|i| (i+1..CONTROL_COUNT).all(|j| {
            (c[i].x-c[j].x).hypot(c[i].y-c[j].y) >= c[i].hit+c[j].hit
        }))
    }
    pub fn circles(&self, w: f32, h: f32) -> [Circle; CONTROL_COUNT] {
        let c = self.raw(w,h);
        if Self::disjoint(&c) { c } else { Self::default().raw(w,h) }
    }
    pub fn move_to(&mut self, i: usize, x: f32, y: f32, w: f32, h: f32) -> bool {
        if i >= CONTROL_COUNT || !x.is_finite() || !y.is_finite() || w<=0. || h<=0. {return false;}
        let mut next = *self;
        next.slots[i].x = x / w;
        next.slots[i].y = y / h;
        self.commit(next,i,w,h)
    }
    pub fn resize(&mut self, i: usize, scale: f32, w: f32, h: f32) -> bool {
        if i >= CONTROL_COUNT || !scale.is_finite() || w<=0. || h<=0. {return false;}
        let mut next = *self;
        next.slots[i].scale = scale.clamp(MIN_SCALE,MAX_SCALE);
        self.commit(next,i,w,h)
    }
    fn commit(&mut self, mut next: Self, i: usize, w: f32, h: f32) -> bool {
        let c=next.raw(w,h);
        if !Self::disjoint(&c) {return false;}
        next.slots[i].x=c[i].x/w;
        next.slots[i].y=c[i].y/h;
        *self=next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_fit_landscape() {
        for (w,h) in [(1280.,720.),(2400.,1080.),(640.,360.),(800.,800.)] {
            let c=Layout::default().circles(w,h);
            assert!(Layout::disjoint(&c));
            for a in c {
                assert!(a.x-a.hit>=-0.001 && a.x+a.hit<=w+0.001);
                assert!(a.y-a.hit>=h*0.24-0.001 && a.y+a.hit<=h+0.001);
            }
        }
    }
    #[test] fn move_clamps_and_reserves_hud() {
        let mut l=Layout::default();
        assert!(l.move_to(JOY,-50.,-50.,1280.,720.));
        let c=l.circles(1280.,720.)[JOY];
        assert!((c.x-c.hit).abs()<0.01);
        assert!((c.y-c.hit-720.*0.24).abs()<0.01);
    }
    #[test] fn overlap_is_rejected_without_mutation() {
        let mut l=Layout::default(); let before=l;
        let c=l.circles(1280.,720.)[DASH];
        assert!(!l.move_to(JOY,c.x,c.y,1280.,720.));
        assert_eq!(l,before);
    }
    #[test] fn resizing_is_independent_and_bounded() {
        let mut l=Layout::default();
        assert!(l.resize(JOY,5.,1280.,720.));
        assert_eq!(l.scale(JOY),MAX_SCALE);
        assert_eq!(l.scale(DASH),1.);
        assert!(l.resize(JOY,0.,1280.,720.));
        assert_eq!(l.scale(JOY),MIN_SCALE);
    }
    #[test] fn normalized_position_survives_resolution_change() {
        let mut l=Layout::default();
        assert!(l.move_to(JOY,320.,400.,1280.,720.));
        let a=l.circles(1280.,720.)[JOY];let b=l.circles(1920.,1080.)[JOY];
        assert!((a.x/1280.-b.x/1920.).abs()<0.001);
        assert!((a.y/720.-b.y/1080.).abs()<0.001);
    }
}
