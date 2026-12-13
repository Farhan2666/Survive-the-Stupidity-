//! Deterministic footprint-only collision; no image decoding or renderer dependency.
use crate::{V, WIDTH, HEIGHT, bound};
include!("arena_footprints.rs");

fn limits(b:[f32;4],r:f32)->[f32;4]{[b[0]-r,b[1]-r,b[0]+b[2]+r,b[1]+b[3]+r]}
pub(crate) fn free(p:V,r:f32)->bool{
    p.x>=r && p.y>=r && p.x<=WIDTH-r && p.y<=HEIGHT-r &&
    !FOOTPRINTS.iter().any(|&b|{let q=limits(b,r);p.x>q[0]&&p.x<q[2]&&p.y>q[1]&&p.y<q[3]})
}
// Swept axis clipping permits sliding along bases, including a full dash step.
fn axis(p:V,d:f32,r:f32,x_axis:bool)->V{
    let (a,o,extent)=if x_axis{(p.x,p.y,WIDTH)}else{(p.y,p.x,HEIGHT)};
    let mut end=(a+d).clamp(r,extent-r);
    for &b in &FOOTPRINTS{
        let q=limits(b,r);
        let (lo,hi,other_lo,other_hi)=if x_axis{(q[0],q[2],q[1],q[3])}else{(q[1],q[3],q[0],q[2])};
        if o<=other_lo||o>=other_hi{continue;}
        if d>0.&&a<=lo&&end>lo{end=lo;}
        if d<0.&&a>=hi&&end<hi{end=hi;}
    }
    if x_axis{V::new(end,p.y)}else{V::new(p.x,end)}
}
pub(crate) fn movement(p:V,delta:V,r:f32)->V{axis(axis(p,delta.x,r,true),delta.y,r,false)}

// First solid rectangle intersected by a straight path. A small inner tolerance
// avoids reporting a collision when travelling tangentially along a safe edge.
fn entry(a:V,b:V,rect:[f32;4],r:f32)->Option<f32>{
    let q=limits(rect,(r-0.02).max(0.));
    if a.x.min(b.x)>=q[2]||a.x.max(b.x)<=q[0]||a.y.min(b.y)>=q[3]||a.y.max(b.y)<=q[1]{return None;}
    let mut enter=0.0f32;let mut exit=1.0f32;
    for (p,d,lo,hi) in [(a.x,b.x-a.x,q[0],q[2]),(a.y,b.y-a.y,q[1],q[3])]{
        if d.abs()<0.00001{if p<=lo||p>=hi{return None;}}
        else{let t1=(lo-p)/d;let t2=(hi-p)/d;enter=enter.max(t1.min(t2));exit=exit.min(t1.max(t2));}
        if exit<=enter{return None;}
    }
    Some(enter)
}
fn first(a:V,b:V,r:f32)->Option<[f32;4]>{
    FOOTPRINTS.iter().filter_map(|&q|entry(a,b,q,r).map(|t|(t,q)))
        .min_by(|x,y|x.0.total_cmp(&y.0)).map(|x|x.1)
}
fn approach_goal(p:V,r:f32)->V{
    let p=bound(p,r);
    if free(p,r){return p;}
    let mut best=p;let mut cost=f32::INFINITY;
    for &b in &FOOTPRINTS{
        let q=limits(b,r+2.);
        if p.x<q[0]||p.x>q[2]||p.y<q[1]||p.y>q[3]{continue;}
        for v in [V::new(q[0],p.y),V::new(q[2],p.y),V::new(p.x,q[1]),V::new(p.x,q[3])]{
            let v=bound(v,r);let c=(v-p).length_sq();
            if free(v,r)&&c<cost{best=v;cost=c;}
        }
    }
    best
}
// Local visibility detour around a footprint. No allocations or random draws.
// Sparse, widely separated obstacles keep the candidate set bounded.
pub(crate) fn chase(p:V,target:V,speed:f32,r:f32)->V{
    let goal=approach_goal(target,r);
    let mut waypoint=goal;
    if let Some(b)=first(p,goal,r){
        let q=limits(b,r+3.);
        let mut best=f32::INFINITY;
        for c in [V::new(q[0],q[1]),V::new(q[2],q[1]),V::new(q[0],q[3]),V::new(q[2],q[3])]{
            let c=bound(c,r);let d=(c-p).len();
            if d<0.5||!free(c,r)||first(p,c,r).is_some(){continue;}
            let cost=d+(goal-c).len();
            if cost<best{best=cost;waypoint=c;}
        }
    }
    let d=waypoint-p;movement(p,d.unit()*speed.min(d.len()),r)
}
pub(crate) fn spawn_near(p:V,angle:f32,distance:f32,r:f32)->Option<V>{
    for i in 0..16{
        let a=angle+(i as f32)*std::f32::consts::TAU/16.;
        let q=bound(p+V::new(a.cos(),a.sin())*distance,r);
        if (q-p).len()>=230.&&free(q,r){return Some(q);}
    }
    None
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn xl_open_center_and_eight_directions(){
        assert_eq!((WIDTH,HEIGHT),(5200.,3600.));
        let start=V::new(WIDTH/2.,HEIGHT/2.);
        for i in 0..8{
            let a=(i as f32)*std::f32::consts::FRAC_PI_4;
            let delta=V::new(a.cos(),a.sin())*240.;
            assert!((movement(start,delta,15.)-(start+delta)).len()<0.01);
        }
        assert!(free(start,52.));
    }
    #[test] fn large_step_cannot_tunnel_through_school(){
        let p=V::new(820.,380.);
        let q=movement(p,V::new(0.,200.),15.);
        assert_eq!(q.y,417.);assert!(free(q,15.));
        let slide=movement(q,V::new(100.,30.),15.);
        assert!(slide.x>q.x&&free(slide,15.));
    }
    #[test] fn chase_detours_around_school(){
        for r in [12.,38.,52.]{
            let mut p=V::new(820.,340.);let goal=V::new(820.,650.);
            for _ in 0..1200{p=chase(p,goal,2.,r);assert!(free(p,r));}
            assert!((p-goal).len()<5.,"radius {r} stuck at {p:?}");
        }
    }
    #[test] fn spawns_respect_footprints_and_edges(){
        for p in [V::new(20.,20.),V::new(5180.,3580.),V::new(800.,360.),V::new(2600.,1800.)]{
            for i in 0..32{
                let q=spawn_near(p,i as f32*0.2,440.,52.).unwrap();
                assert!(free(q,52.)&&(q-p).len()>=230.);
            }
        }
    }
}
