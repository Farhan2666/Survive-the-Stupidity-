//! Camera for a world in which +Y means down, like the input and sprite atlas.
use macroquad::prelude::*;
use crate::{WIDTH, HEIGHT};

fn axis(center: f32, span: f32, extent: f32) -> f32 {
    if span >= extent { extent * 0.5 }
    else { center.clamp(span * 0.5, extent - span * 0.5) }
}

pub fn world_view(player: Vec2, screen: Vec2) -> (Camera2D, Rect) {
    let screen = vec2(screen.x.max(1.), screen.y.max(1.));
    let scale = (screen.x / 960.).min(screen.y / 540.).max(0.2);
    let size = screen / scale;
    let center = vec2(axis(player.x, size.x, WIDTH), axis(player.y, size.y, HEIGHT));
    // Macroquad 0.4.16 negates zoom.y for a direct screen render.
    // from_display_rect supplies a negative zoom.y, causing a double inversion.
    let camera = Camera2D {
        target: center,
        zoom: vec2(2. / size.x, 2. / size.y),
        ..Default::default()
    };
    let top = center - size * 0.5;
    (camera, Rect::new(top.x, top.y, size.x, size.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::camera::Camera;
    #[test]
    fn real_camera_matrix_keeps_east_right_and_south_down() {
        let p = vec2(WIDTH / 2., HEIGHT / 2.);
        let (camera, _) = world_view(p, vec2(1920., 1080.));
        let m = camera.matrix();
        let at = m.transform_point3(vec3(p.x, p.y, 0.));
        let east = m.transform_point3(vec3(p.x + 10., p.y, 0.));
        let south = m.transform_point3(vec3(p.x, p.y + 10., 0.));
        assert!(east.x > at.x);
        // Clip-space +Y is up, therefore south must be smaller.
        assert!(south.y < at.y);
        assert!(at.x.abs() < 0.0001 && at.y.abs() < 0.0001);
    }
    #[test]
    fn camera_stays_inside_arena_at_four_edges() {
        for screen in [vec2(1280., 720.), vec2(2400., 1080.), vec2(800., 600.)] {
            for p in [vec2(15.,15.),vec2(WIDTH-15.,15.),
                      vec2(15.,HEIGHT-15.),vec2(WIDTH-15.,HEIGHT-15.)] {
                let (_, v) = world_view(p, screen);
                assert!(v.x >= -0.001 && v.y >= -0.001);
                assert!(v.x + v.w <= WIDTH + 0.001 && v.y + v.h <= HEIGHT + 0.001);
                assert!(p.x >= v.x && p.x <= v.x+v.w && p.y >= v.y && p.y <= v.y+v.h);
                assert!((v.w / v.h - screen.x / screen.y).abs() < 0.001);
            }
        }
    }
}
