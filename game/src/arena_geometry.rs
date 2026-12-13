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

// Exact segment/rectangle intersection. A tangent along a footprint edge is legal.
fn entry(a:V,b:V,rect:[f32;4],r:f32)->bool{
    let q=limits(rect,r);
    if a.x.min(b.x)>=q[2]||a.x.max(b.x)<=q[0]||a.y.min(b.y)>=q[3]||a.y.max(b.y)<=q[1]{return false;}
    let mut enter=0.0f32;let mut exit=1.0f32;
    for (p,d,lo,hi) in [(a.x,b.x-a.x,q[0],q[2]),(a.y,b.y-a.y,q[1],q[3])]{
        if d.abs()<0.00001{if p<=lo||p>=hi{return false;}}
        else{let t1=(lo-p)/d;let t2=(hi-p)/d;enter=enter.max(t1.min(t2));exit=exit.min(t1.max(t2));}
        if exit<=enter{return false;}
    }
    true
}
pub(crate) fn clear(a:V,b:V,r:f32)->bool{
    !FOOTPRINTS.iter().any(|&q|entry(a,b,q,r))
}
fn approach_goal(p:V,r:f32)->V{
    let p=bound(p,r);
    if free(p,r){return p;}
    let mut best=p;let mut cost=f32::INFINITY;
    // Large bosses cannot occupy the player's narrow clearance near walls.
    // Aim for a legal approach position, rather than an unreachable center.
    for &b in &FOOTPRINTS{
        let q=limits(b,r+2.);
        if p.x<q[0]||p.x>q[2]||p.y<q[1]||p.y>q[3]{continue;}
        for v in [V::new(q[0],p.y),V::new(q[2],p.y),V::new(p.x,q[1]),V::new(p.x,q[3]),
                  V::new(q[0],q[1]),V::new(q[2],q[1]),V::new(q[0],q[3]),V::new(q[2],q[3])]{
            let v=bound(v,r);let c=(v-p).length_sq();
            if free(v,r)&&c<cost{best=v;cost=c;}
        }
    }
    if cost.is_finite(){return best;}
    // Overlapping expanded footprints can hide the nearest rectangle edge.
    for ring in 1..=16{
        for i in 0..32{
            let a=i as f32*std::f32::consts::TAU/32.;
            let v=bound(p+V::new(a.cos(),a.sin())*(ring as f32*8.),r);
            if free(v,r){return v;}
        }
    }
    best
}

const RADII:[f32;5]=[9.,12.,20.,38.,52.];
const REPATH_TICKS:u32=12; // 200 ms at fixed 60 Hz
const CLEARANCE:f32=3.;
fn radius_index(r:f32)->usize{
    RADII.iter().position(|&x|x==r).expect("enemy collision radius must have a navigation class")
}

// Immutable visibility graph of legal corners, shared across runs. Edges
// are exact collision-free segments, including between different buildings.
// Unlike a coarse tile grid this preserves narrow but genuinely open paths.
#[derive(Debug)]
struct Graph{points:Vec<V>,edges:Vec<Vec<(usize,f32)>>}
impl Graph{
    fn build(r:f32)->Self{
        let mut points=Vec::with_capacity(FOOTPRINTS.len()*4);
        for &b in &FOOTPRINTS{
            let q=limits(b,r+CLEARANCE);
            for p in [V::new(q[0],q[1]),V::new(q[2],q[1]),V::new(q[0],q[3]),V::new(q[2],q[3])]{
                let p=bound(p,r);
                if free(p,r)&&!points.contains(&p){points.push(p);}
            }
        }
        let mut edges=vec![Vec::new();points.len()];
        for i in 0..points.len(){
            for j in i+1..points.len(){
                if clear(points[i],points[j],r){
                    let d=(points[i]-points[j]).len();
                    edges[i].push((j,d));edges[j].push((i,d));
                }
            }
        }
        Self{points,edges}
    }
}
fn graph(i:usize)->&'static Graph{
    use std::sync::OnceLock;
    static GRAPHS:[OnceLock<Graph>;5]=[const {OnceLock::new()};5];
    GRAPHS[i].get_or_init(||Graph::build(RADII[i]))
}

// Reverse Dijkstra distance field, one per active radius class and target.
// Enemies share this work instead of performing 180 independent A* searches.
#[derive(Clone,Debug)]
struct Field{goal:V,stamp:u32,dist:Vec<f32>}
impl Field{
    fn build(g:&Graph,goal:V,r:f32,stamp:u32)->Self{
        let n=g.points.len();
        let mut dist:Vec<f32>=g.points.iter().map(|&p|{
            if clear(p,goal,r){(p-goal).len()}else{f32::INFINITY}
        }).collect();
        let mut visited=vec![false;n];
        for _ in 0..n{
            let mut best=None;
            let mut cost=f32::INFINITY;
            for i in 0..n{
                if !visited[i]&&dist[i]<cost{best=Some(i);cost=dist[i];}
            }
            let Some(i)=best else{break;};
            visited[i]=true;
            for &(j,d) in &g.edges[i]{
                if !visited[j]&&cost+d<dist[j]{dist[j]=cost+d;}
            }
        }
        Self{goal,stamp,dist}
    }
    fn waypoint(&self,g:&Graph,p:V,r:f32)->Option<V>{
        let mut best=None;let mut cost=f32::INFINITY;
        for (i,&q) in g.points.iter().enumerate(){
            let d=(q-p).len();
            if d<=0.01{continue;}
            let total=d+self.dist[i];
            if total<cost&&clear(p,q,r){best=Some(q);cost=total;}
        }
        best
    }
}

#[derive(Clone,Debug,Default)]
pub(crate) struct Route{waypoint:Option<V>,stamp:u32,stalled:u8}
#[derive(Clone,Debug,Default)]
pub(crate) struct Navigation{fields:[Option<Field>;5]}

// Move along the visible segment, not X then Y. The old axis order could
// clip a perfectly valid diagonal at a corner and leave an enemy stuck.
fn advance(p:V,goal:V,speed:f32,r:f32)->V{
    let d=goal-p;let len=d.len();
    let next=if len<=speed{goal}else{p+d.unit()*speed};
    if free(next,r)&&clear(p,next,r){next}else{p}
}
impl Navigation{
    pub(crate) fn chase(&mut self,p:V,target:V,speed:f32,r:f32,tick:u32,route:&mut Route)->V{
        if speed<=0.{return p;}
        let goal=approach_goal(target,r);
        if !free(goal,r){return p;}
        if clear(p,goal,r){
            *route=Route::default();
            return advance(p,goal,speed,r);
        }
        let i=radius_index(r);let g=graph(i);
        let refresh=self.fields[i].as_ref().is_none_or(|f|
            tick.saturating_sub(f.stamp)>=REPATH_TICKS&&(f.goal-goal).length_sq()>0.25);
        if refresh{self.fields[i]=Some(Field::build(g,goal,r,tick));}
        let field=self.fields[i].as_ref().unwrap();
        let valid=route.stamp==field.stamp&&route.waypoint.is_some_and(|q|
            (q-p).len()>0.01&&clear(p,q,r));
        if !valid||route.stalled>=30{
            route.waypoint=field.waypoint(g,p,r);
            route.stamp=field.stamp;route.stalled=0;
        }
        let Some(q)=route.waypoint else{return p;};
        let next=advance(p,q,speed,r);
        if (next-p).length_sq()<0.000001{route.stalled=route.stalled.saturating_add(1);}
        else{route.stalled=0;}
        next
    }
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
        for r in RADII{
            let mut nav=Navigation::default();let mut route=Route::default();
            let mut p=V::new(820.,340.);let goal=V::new(820.,650.);
            for tick in 0..1200{p=nav.chase(p,goal,2.,r,tick,&mut route);assert!(free(p,r));}
            assert!((p-goal).len()<5.,"radius {r} stuck at {p:?}");
        }
    }
    fn follow(start:V,goal:V,r:f32,steps:u32){
        assert!(free(start,r)&&free(goal,r));
        let mut nav=Navigation::default();let mut route=Route::default();let mut p=start;
        for tick in 0..steps{
            let prev=p;p=nav.chase(p,goal,5.,r,tick,&mut route);
            assert!(free(p,r)&&clear(prev,p,r),"illegal move {prev:?} -> {p:?}, r={r}");
            assert!((p-prev).len()<=5.01);
            if (p-goal).len()<0.01{return;}
        }
        panic!("radius {r}: {start:?} -> {goal:?}, stuck at {p:?}");
    }
    #[test] fn every_large_building_both_sides_all_enemy_sizes(){
        for &b in &FOOTPRINTS{
            if b[2]<100.{continue;}
            let x=b[0]+b[2]*0.5;
            let a=V::new(x,b[1]-100.);let z=V::new(x,b[1]+b[3]+100.);
            for r in RADII{follow(a,z,r,500);follow(z,a,r,500);}
        }
    }
    #[test] fn route_around_several_footprints(){
        let a=V::new(820.,340.);let b=V::new(820.,3000.);
        for r in RADII{follow(a,b,r,1000);follow(b,a,r,1000);}
    }
    #[test] fn boss_approaches_player_hugging_school_wall(){
        let goal=V::new(820.,417.);assert!(free(goal,15.)&&!free(goal,52.));
        let mut nav=Navigation::default();let mut route=Route::default();let mut p=V::new(820.,650.);
        for tick in 0..1000{p=nav.chase(p,goal,4.,52.,tick,&mut route);assert!(free(p,52.));}
        assert!((p-goal).len()<=67.&&clear(p,goal,0.),"boss stuck at {p:?}");
    }
    #[test] fn field_reused_by_multiple_enemies_and_refreshes_for_moving_target(){
        let mut nav=Navigation::default();let mut a=Route::default();let mut b=Route::default();
        let p=V::new(820.,340.);let goal=V::new(820.,650.);
        nav.chase(p,goal,2.,12.,1,&mut a);nav.chase(p,goal,2.,12.,2,&mut b);
        assert_eq!(nav.fields[1].as_ref().unwrap().stamp,1);
        nav.chase(p,V::new(850.,650.),2.,12.,5,&mut a);
        assert_eq!(nav.fields[1].as_ref().unwrap().stamp,1);
        nav.chase(p,V::new(850.,650.),2.,12.,13,&mut a);
        assert_eq!(nav.fields[1].as_ref().unwrap().stamp,13);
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
