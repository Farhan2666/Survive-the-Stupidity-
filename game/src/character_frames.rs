//! Pure sprite mapping validated against the original Batch 03 walk.json metadata.
use crate::{Character, Direction};

pub const CELL: u32 = 128;
pub const ANCHOR: (f32, f32) = (64.0, 120.0);
const FRAME_SECONDS: f32 = 0.080;

pub fn walk_cell(character: Character, facing: Direction, clock: f32, moving: bool)
    -> Option<(u32, u32)>
{
    let count = match character {
        Character::PakGemoy => 14,
        Character::PakLurus => 15,
        Character::MasPisang | Character::BangMigas | Character::SiTraktor => 15,
    };
    let row = match facing {
        Direction::N => 0, Direction::NE => 1, Direction::E => 2, Direction::SE => 3,
        Direction::S => 4, Direction::SW => 5, Direction::W => 6, Direction::NW => 7,
    };
    let col = if moving && clock.is_finite() && clock >= 0.0 {
        (clock / FRAME_SECONDS).floor() as u32 % count
    } else { 0 };
    Some((col, row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_eight_rows_match_original_metadata() {
        let dirs = [Direction::N, Direction::NE, Direction::E, Direction::SE,
                    Direction::S, Direction::SW, Direction::W, Direction::NW];
        for (row, facing) in dirs.into_iter().enumerate() {
            for character in [Character::PakGemoy, Character::PakLurus, Character::MasPisang, Character::BangMigas, Character::SiTraktor] {
                assert_eq!(walk_cell(character, facing, 0.081, true), Some((1, row as u32)));
            }
        }
    }

    #[test]
    fn every_character_has_a_complete_cycle_in_all_eight_directions() {
        let dirs = [Direction::N, Direction::NE, Direction::E, Direction::SE,
                    Direction::S, Direction::SW, Direction::W, Direction::NW];
        for (character, count) in [(Character::PakGemoy, 14u32), (Character::PakLurus, 15),
            (Character::MasPisang, 15), (Character::BangMigas, 15), (Character::SiTraktor, 15)] {
            for (row, facing) in dirs.iter().copied().enumerate() {
                for col in 0..count {
                    assert_eq!(walk_cell(character, facing, (col as f32 + 0.5)*FRAME_SECONDS, true),
                               Some((col, row as u32)));
                }
                assert_eq!(walk_cell(character, facing, (count as f32 + 0.5)*FRAME_SECONDS, true),
                           Some((0, row as u32)));
            }
        }
    }

    #[test]
    fn frame_counts_wrap_without_inventing_frames() {
        assert_eq!(walk_cell(Character::PakGemoy, Direction::S, 1.10, true), Some((13, 4)));
        assert_eq!(walk_cell(Character::PakGemoy, Direction::S, 1.13, true), Some((0, 4)));
        assert_eq!(walk_cell(Character::PakLurus, Direction::S, 1.13, true), Some((14, 4)));
        assert_eq!(walk_cell(Character::PakLurus, Direction::S, 1.21, true), Some((0, 4)));
    }

    #[test]
    fn idle_preserves_direction_and_polished_walks_wrap() {
        assert_eq!(walk_cell(Character::PakGemoy, Direction::NW, 9.0, false), Some((0, 7)));
        assert_eq!(walk_cell(Character::PakLurus, Direction::E, f32::NAN, true), Some((0, 2)));
        for c in [Character::MasPisang, Character::BangMigas, Character::SiTraktor] {
            assert_eq!(walk_cell(c, Direction::S, 1.0, true), Some((12, 4)));
            assert_eq!(walk_cell(c, Direction::NE, 1.15, true), Some((14, 1)));
            assert_eq!(walk_cell(c, Direction::NE, 1.21, true), Some((0, 1)));
            assert_eq!(walk_cell(c, Direction::NE, 1.29, true), Some((1, 1)));
            assert_eq!(walk_cell(c, Direction::NW, 9.0, false), Some((0, 7)));
        }
    }
}
