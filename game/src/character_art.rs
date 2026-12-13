//! Original portraits and verified walk sheets, embedded once and loaded once.
use macroquad::prelude::*;
use survive_the_stupidity::{Character, Player};
use survive_the_stupidity::character_frames::{walk_cell, ANCHOR, CELL};

macro_rules! original {
    ($name:literal) => { include_bytes!(concat!(env!("OUT_DIR"), "/", $name)) };
}

fn texture(bytes: &[u8]) -> Texture2D {
    let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
    tex.set_filter(FilterMode::Nearest);
    tex
}

fn index(character: Character) -> usize {
    match character {
        Character::PakGemoy => 0, Character::PakLurus => 1, Character::MasPisang => 2,
        Character::BangMigas => 3, Character::SiTraktor => 4,
    }
}

pub struct CharacterArt {
    portraits: [Texture2D; 5],
    walks: [Texture2D; 5],
}

impl CharacterArt {
    pub fn load() -> Self {
        Self {
            portraits: [
                texture(original!("pak_gemoy_avatar.png")),
                texture(original!("pak_lurus_avatar.png")),
                texture(original!("mas_pisang_avatar.png")),
                texture(original!("bang_migas_avatar.png")),
                texture(original!("si_traktor_avatar.png")),
            ],
            walks: [
                texture(original!("pak_gemoy_walk.png")),
                texture(original!("pak_lurus_walk.png")),
                texture(original!("mas_pisang_walk.png")),
                texture(original!("bang_migas_walk.png")),
                texture(original!("si_traktor_walk.png")),
            ],
        }
    }

    pub fn portrait(&self, character: Character, center: Vec2, size: f32) {
        draw_texture_ex(&self.portraits[index(character)],
            center.x - size * 0.5, center.y - size * 0.5, WHITE,
            DrawTextureParams { dest_size: Some(vec2(size, size)), ..Default::default() });
    }

    /// Five walk sheets: two unchanged originals and three polished directional atlases.
    pub fn draw_player(&self, player: &Player) -> bool {
        let Some((col, row)) = walk_cell(player.character, player.facing,
                                         player.animation_clock, player.moving) else {
            let tex=&self.portraits[index(player.character)];
            let size=64.;
            let feet=vec2(player.pos.x,player.pos.y+12.);
            draw_texture_ex(tex,feet.x-size*0.5,feet.y-size*0.9375,WHITE,
                DrawTextureParams{dest_size:Some(vec2(size,size)),..Default::default()});
            return true;
        };
        let Some(tex) = self.walks.get(index(player.character)) else { return false; };
        let cell = CELL as f32;
        let size = 64.0;
        let scale = size / cell;
        let feet = vec2(player.pos.x, player.pos.y + 12.0);
        // Keep the source anchor on the shadow and collision position, not on the sprite center.
        let tint = if player.invul > 0.0 && (player.invul * 24.0) as u32 % 2 == 0 {
            Color::from_rgba(255, 255, 255, 150)
        } else { WHITE };
        draw_texture_ex(tex, feet.x - ANCHOR.0 * scale, feet.y - ANCHOR.1 * scale, tint,
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(Rect::new(col as f32 * cell, row as f32 * cell, cell, cell)),
                ..Default::default()
            });
        true
    }
}
