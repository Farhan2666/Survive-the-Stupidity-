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
pub struct Layout { slots: [Slot; CONTROL_COUNT], floating: bool }
#[derive(Clone, Copy, Debug)]
pub struct Circle { pub x: f32, pub y: f32, pub radius: f32, pub hit: f32 }
impl Default for Layout {
    fn default() -> Self {
        Self { slots: [
            Slot { x: 0.13, y: 0.79, scale: 1. },
            Slot { x: 0.70, y: 0.82, scale: 1. },
            Slot { x: 0.91, y: 0.82, scale: 1.2 },
        ], floating: true }
    }
}
impl Layout {
    /// Stable, versioned, dependency-free settings representation.
    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let mut out = format!("STS_CONTROLS_V2\n{}\n", if self.floating { "floating" } else { "fixed" });
        for s in &self.slots {
            let _ = writeln!(out, "{} {} {}", s.x, s.y, s.scale);
        }
        out
    }
    pub fn decode(data: &str) -> Option<Self> {
        if data.len() > 1024 { return None; }
        let mut values = data.split_whitespace();
        let version = values.next()?;
        let mut layout = Self::default();
        match version {
            "STS_CONTROLS_V1" => {}, // Preserve legacy positions; floating is the new default.
            "STS_CONTROLS_V2" => layout.floating = match values.next()? { "floating"=>true, "fixed"=>false, _=>return None },
            _=>return None,
        }
        for s in &mut layout.slots {
            let x: f32 = values.next()?.parse().ok()?;
            let y: f32 = values.next()?.parse().ok()?;
            let scale: f32 = values.next()?.parse().ok()?;
            if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y)
                || !(MIN_SCALE..=MAX_SCALE).contains(&scale) {
                return None;
            }
            *s = Slot { x, y, scale };
        }
        if values.next().is_some() { return None; }
        Some(layout)
    }
    /// Bound reads, reject malformed/unknown versions and keep the previous
    /// file intact if writing or syncing the replacement fails.
    pub fn load_from(path: &std::path::Path) -> std::io::Result<Self> {
        use std::io::Read;
        let mut data = String::new();
        std::fs::File::open(path)?.take(1025).read_to_string(&mut data)?;
        Self::decode(&data).ok_or_else(|| std::io::Error::new(
            std::io::ErrorKind::InvalidData, "invalid STS control settings"))
    }
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        let dir = path.parent().filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing settings directory"))?;
        std::fs::create_dir_all(dir)?;
        let tmp = path.with_extension("tmp");
        let result = (|| {
            let mut file = std::fs::File::create(&tmp)?;
            file.write_all(self.encode().as_bytes())?;
            file.sync_all()?;
            drop(file);
            std::fs::rename(&tmp, path)
        })();
        if result.is_err() { let _ = std::fs::remove_file(&tmp); }
        result
    }
    pub fn floating(&self) -> bool { self.floating }
    pub fn toggle_floating(&mut self) { self.floating = !self.floating; }
    pub fn scale(&self, i: usize) -> f32 { self.slots[i].scale }
    /// Fresh touches outside the HUD and action buttons may claim movement.
    /// The configured joystick half determines the floating activation region.
    pub fn joystick_origin(&self, x:f32, y:f32, w:f32, h:f32) -> Option<(f32,f32)> {
        if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite()
            || w<1. || h<1. || x<0. || x>w || y<h*0.24 || y>h { return None; }
        let c=self.circles(w,h);
        if [DASH,ULT].iter().any(|&i|(x-c[i].x).hypot(y-c[i].y)<=c[i].hit){return None;}
        if self.floating {
            let same_half = if c[JOY].x<w*0.5 { x<w*0.5 } else { x>=w*0.5 };
            same_half.then_some((x,y))
        } else {
            ((x-c[JOY].x).hypot(y-c[JOY].y)<=c[JOY].hit).then_some((c[JOY].x,c[JOY].y))
        }
    }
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
    #[test] fn settings_round_trip_and_invalid_input() {
        let mut l = Layout::default();
        assert!(l.move_to(JOY, 280., 390., 1280., 720.));
        assert!(l.resize(ULT, 1.2, 1280., 720.));
        assert_eq!(Layout::decode(&l.encode()), Some(l));
        let valid = l.encode();
        for bad in [String::new(), valid.replace("V2", "V3"),
            valid.replace("0.9", "NaN"), format!("{valid} extra"),
            format!("STS_CONTROLS_V1\n{}", "0 ".repeat(600))] {
            assert!(Layout::decode(&bad).is_none(), "{bad}");
        }
    }
    #[test] fn floating_origin_and_action_precedence() {
        let mut l=Layout::default(); let (w,h)=(1280.,720.);
        let c=l.circles(w,h);
        assert!(l.floating());
        assert_eq!(l.joystick_origin(300.,400.,w,h),Some((300.,400.)));
        assert_eq!(l.joystick_origin(300.,30.,w,h),None);
        assert_eq!(l.joystick_origin(900.,300.,w,h),None);
        assert_eq!(l.joystick_origin(c[DASH].x,c[DASH].y,w,h),None);
        assert_eq!(l.joystick_origin(c[ULT].x,c[ULT].y,w,h),None);
        assert!(l.move_to(DASH,550.,300.,w,h));
        let c=l.circles(w,h);
        assert_eq!(l.joystick_origin(c[DASH].x,c[DASH].y,w,h),None);
        l.toggle_floating();
        assert_eq!(Layout::decode(&l.encode()),Some(l));
        assert_eq!(l.joystick_origin(300.,400.,w,h),None);
        assert_eq!(l.joystick_origin(c[JOY].x,c[JOY].y,w,h),Some((c[JOY].x,c[JOY].y)));
    }
    #[test] fn legacy_layout_keeps_positions_and_enables_floating() {
        let old="STS_CONTROLS_V1\n0.13 0.79 1\n0.90 0.82 1\n0.72 0.82 1\n";
        let l=Layout::decode(old).unwrap();
        assert!(l.floating());
        assert!((l.circles(1280.,720.)[DASH].x-1152.).abs()<0.01);
    }
    #[test] fn persistent_settings_replace_and_recover() {
        let dir = std::env::temp_dir().join(format!("sts-controls-test-{}-{:?}",
            std::process::id(), std::thread::current().id()));
        let path = dir.join("controls.v1");
        let _ = std::fs::remove_dir_all(&dir);
        let mut l = Layout::default();
        assert!(Layout::load_from(&path).is_err());
        l.save_to(&path).unwrap();
        assert!(l.move_to(JOY, 300., 410., 1280., 720.));
        l.save_to(&path).unwrap();
        assert_eq!(Layout::load_from(&path).unwrap(), l);
        assert!(!path.with_extension("tmp").exists());
        std::fs::write(&path, "truncated").unwrap();
        assert!(Layout::load_from(&path).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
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
